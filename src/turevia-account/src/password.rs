//! Parolanın kuralı ve özeti.\
//! The rule and the digest of a password.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use argon2::password_hash::phc::PasswordHash;
use argon2::{Algorithm, Argon2, Params, PasswordHasher, PasswordVerifier, Version};
use aws_lc_rs::digest;
use tokio::sync::Semaphore;
use turevia_db::{Error, Result};
use turevia_validation::{Code, Kind, Limit};

use crate::Account;
use crate::key::{random, written};

const COMMON: &str = include_str!("common.txt");
/// Daha uzun yazı özetlenmez; sunucuyu boşuna çalıştırırdı.\
/// A longer text is not digested; it would make the server work for nothing.
const MOST: usize = 200;

/// Parolanın kuralı ve nasıl saklandığı. Parolanın kendisi saklanmaz; yavaş hesaplanan özeti (Argon2id)
/// saklanır.\
/// The rule of a password and how it is kept. The password itself is not kept; a digest that is slow to
/// calculate (Argon2id) is.
///
/// ```
/// use turevia_account::Passwords;
///
/// // En az 15 harf; 64 MiB bellekle üç tur özetlenir.
/// // At least 15 letters; it is digested in three rounds with 64 MiB of memory.
/// let passwords = Passwords::new().least(15).cost(64 * 1024, 3);
/// # let _ = passwords;
/// ```
#[derive(Debug, Clone)]
#[must_use]
pub struct Passwords {
    least: usize,
    leaked: Option<Arc<PathBuf>>,
    cost: Params,
    /// Aynı anda hesaplanan özet sayısı; her biri belleği ve bir çekirdeği doldurur.\
    /// How many digests are calculated at the same time; each fills the memory and one core.
    turns: Arc<Semaphore>,
    /// Hesabı olmayan kişinin parolası da bununla karşılaştırılır; yanıt aynı sürede döner.\
    /// The password of someone without an account is compared with this; the answer takes the same time.
    nobody: Arc<OnceLock<String>>,
}

impl Default for Passwords {
    fn default() -> Self {
        Self::new()
    }
}

impl Passwords {
    /// En az 12 harf, çok kullanılan parolaların kısa listesi ve 19 MiB bellekle iki tur.\
    /// At least 12 letters, a short list of common passwords and two rounds with 19 MiB of memory.
    pub fn new() -> Self {
        let turns = std::thread::available_parallelism().map_or(2, usize::from);
        Self {
            least: 12,
            leaked: None,
            cost: Params::DEFAULT,
            turns: Arc::new(Semaphore::new(turns)),
            nobody: Arc::default(),
        }
    }

    /// En kısa uzunluk, harf olarak.\
    /// The shortest length, in letters.
    ///
    /// # Panics
    ///
    /// 8'den kısa olamaz.\
    /// It cannot be shorter than 8.
    pub const fn least(mut self, letters: usize) -> Self {
        assert!(letters >= 8, "parola en az 8 harf olmalı");
        self.least = letters;
        self
    }

    /// Sızmış parolaların listesi. Dosyada her satır bir parolanın SHA-1 özetiyle başlar ve satırlar özete
    /// göre sıralıdır; “Have I Been Pwned” hizmetinin indirilen listesi bu biçimdedir. Dosya belleğe
    /// alınmaz.\
    /// The list of leaked passwords. Every line of the file starts with the SHA-1 digest of a password and
    /// the lines are in the order of the digests; the list downloaded from the “Have I Been Pwned” service
    /// is in this form. The file is not taken into memory.
    pub fn leaked(mut self, file: impl AsRef<Path>) -> Self {
        self.leaked = Some(Arc::new(file.as_ref().to_owned()));
        self
    }

    /// Özetin kullandığı bellek (KiB) ve tur sayısı. Artırılınca eski özetler, kişi bir sonraki girişinde
    /// kendiliğinden yenilenir.\
    /// The memory (KiB) the digest uses and the number of rounds. When they are raised the old digests are
    /// renewed by themselves with the next sign-in of the person.
    ///
    /// # Panics
    ///
    /// Bellek 19456 KiB'den azsa veya tur sayısı ikiden azsa durur.\
    /// Stops if the memory is less than 19456 KiB or there are fewer than two rounds.
    pub fn cost(mut self, memory: u32, rounds: u32) -> Self {
        let enough = memory >= Params::DEFAULT_M_COST && rounds >= Params::DEFAULT_T_COST;
        assert!(enough, "özet en az 19456 KiB bellek ve 2 tur kullanmalı");
        let cost = Params::new(memory, rounds, 1, None);
        self.cost = cost.expect("özetin sınırları tutmuyor");
        self
    }

    fn hasher(&self) -> Argon2<'static> {
        Argon2::new(Algorithm::Argon2id, Version::V0x13, self.cost.clone())
    }

    /// Yeni parolayı denetler. `own`, kişinin adı ve e-postası gibi kolay bulunacak yazılardır.\
    /// Checks a new password. `own` holds texts that are easy to find, such as the name and the e-mail of
    /// the person.
    async fn check(&self, password: &str, own: &[&str]) -> Result<()> {
        let refused = |error| Err(Error::refused("password", error));
        let letters = password.chars().count();
        if letters < self.least {
            let limit = Limit::Length(self.least);
            return refused(turevia_validation::Error::with_limit(Code::TooShort, limit));
        }
        if password.len() > MOST {
            let limit = Limit::Length(MOST);
            return refused(turevia_validation::Error::with_limit(Code::TooLong, limit));
        }
        let leaked = turevia_validation::Error::new(Code::LeakedPassword);
        if is_common(password, own) {
            return refused(leaked);
        }
        let Some(file) = self.leaked.clone() else {
            return Ok(());
        };
        let password = password.to_owned();
        let found = blocking(move || is_in(&file, &password)).await?;
        let found = found.map_err(|error| Error::new(Kind::Unexpected, error))?;
        if found { refused(leaked) } else { Ok(()) }
    }

    /// Denetlenmiş yeni parolanın özeti.\
    /// The digest of a new password that was checked.
    pub(crate) async fn ready(&self, password: &str, account: &Account) -> Result<String> {
        self.check(password, &[&account.email, &account.name])
            .await?;
        self.digest(password).await
    }

    /// Saklanacak özet.\
    /// The digest to keep.
    pub(crate) async fn digest(&self, password: &str) -> Result<String> {
        let (hasher, password) = (self.hasher(), password.to_owned());
        let salt = random::<16>()?;
        let _turn = self.turns.acquire().await;
        let done = blocking(move || {
            let made: Result<PasswordHash, _> =
                hasher.hash_password_with_salt(password.as_bytes(), &salt);
            made.map(|made| made.to_string())
        });
        let wrong = |error: argon2::password_hash::Error| Error::new(Kind::Unexpected, error);
        done.await?.map_err(wrong)
    }

    /// Parola doğru mu? Hesap yoksa da aynı hesap yapılır ve yanıt hep hayır olur.\
    /// Is the password right? The same calculation is done if there is no account and the answer is always
    /// no.
    pub(crate) async fn is_right(&self, password: &str, kept: Option<&str>) -> Result<bool> {
        let held = match kept {
            Some(kept) => kept.to_owned(),
            None => self.nobody().await?,
        };
        let password = password.to_owned();
        if password.len() > MOST {
            return Ok(false);
        }
        let hasher = self.hasher();
        let _turn = self.turns.acquire().await;
        let right = blocking(move || {
            let read = PasswordHash::new(&held);
            read.is_ok_and(|read| hasher.verify_password(password.as_bytes(), &read).is_ok())
        });
        Ok(right.await? && kept.is_some())
    }

    async fn nobody(&self) -> Result<String> {
        if let Some(made) = self.nobody.get() {
            return Ok(made.clone());
        }
        let made = self.digest(&written(&random::<16>()?)).await?;
        Ok(self.nobody.get_or_init(|| made).clone())
    }

    /// Özet, şimdiki ayarlarla mı hesaplanmış?\
    /// Was the digest calculated with the current settings?
    pub(crate) fn is_current(&self, kept: &str) -> bool {
        let read = PasswordHash::new(kept).ok();
        let cost = read.and_then(|read| Params::try_from(&read).ok());
        cost.is_some_and(|cost| {
            (cost.m_cost(), cost.t_cost()) == (self.cost.m_cost(), self.cost.t_cost())
        })
    }
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T> {
    let done = tokio::task::spawn_blocking(work).await;
    done.map_err(|error| Error::new(Kind::Unexpected, error))
}

/// Çok kullanılan bir parola veya kişinin kendi bilgisi mi? Sondaki rakam ve işaretler parolayı
/// güçlendirmez; `Parola2027!` de yakalanır.\
/// Is it a common password or the person's own information? Digits and marks at the end do not make a
/// password stronger; `Password2027!` is caught too.
fn is_common(password: &str, own: &[&str]) -> bool {
    let lower = password.to_lowercase();
    let base = lower.trim_end_matches(|letter: char| !letter.is_alphabetic());
    let squeezed: String = lower.chars().filter(|one| one.is_alphanumeric()).collect();
    // Yalnız rakam, tek harfin yinelenmesi veya klavyede sıra.
    // Only digits, one letter repeated or a row.
    let few = lower
        .chars()
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        < 5;
    if base.is_empty() || few {
        return true;
    }
    let mut common = COMMON.lines().filter(|line| !line.starts_with('#'));
    if common.any(|one| one == base || one == lower) {
        return true;
    }
    own.iter().any(|own| {
        let own = own.to_lowercase();
        let name = own.split('@').next().unwrap_or_default();
        let plain = |text: &str| {
            let letters = text.chars().filter(|one| one.is_alphanumeric());
            letters.collect::<String>()
        };
        let bases = [plain(&own), plain(name)];
        let base = plain(base);
        bases
            .iter()
            .any(|own| !own.is_empty() && (*own == base || *own == squeezed))
    })
}

/// Özet, sıralı dosyada var mı? Dosya ortadan bölünerek aranır.\
/// Is the digest in the sorted file? The file is searched by halving it.
fn is_in(file: &Path, password: &str) -> std::io::Result<bool> {
    let wanted = digest::digest(&digest::SHA1_FOR_LEGACY_USE_ONLY, password.as_bytes());
    let wanted = written(wanted.as_ref()).to_uppercase().into_bytes();
    let mut file = File::open(file)?;
    let (mut low, mut high) = (0, file.metadata()?.len());
    // `low` her zaman bir satırın başıdır; aranan satır `low` ile `high` arasında başlar.
    // `low` is always the start of a line; the wanted line starts between `low` and `high`.
    while low < high {
        let middle = low + (high - low) / 2;
        let start = if middle == low {
            low
        } else {
            line_after(&mut file, middle - 1)?
        };
        if start >= high {
            // Ortadan sonra satır başlamıyor; yalnız baştaki satırlar kaldı.
            // No line starts after the middle; only the lines at the start are left.
            if middle == low {
                return Ok(false);
            }
            high = middle;
            continue;
        }
        let mut found = [0; 40];
        file.seek(SeekFrom::Start(start))?;
        let length = read_up_to(&mut file, &mut found)?;
        found.make_ascii_uppercase();
        match found[..length].cmp(&wanted) {
            std::cmp::Ordering::Equal => return Ok(true),
            std::cmp::Ordering::Less => low = line_after(&mut file, start)?,
            std::cmp::Ordering::Greater => high = if start == low { low } else { middle },
        }
    }
    Ok(false)
}

/// Verilen yerden sonraki satırın başı; yoksa dosyanın sonu.\
/// The start of the line after the given place; the end of the file if there is none.
fn line_after(file: &mut File, place: u64) -> std::io::Result<u64> {
    let mut at = file.seek(SeekFrom::Start(place))?;
    let mut part = [0; 64];
    loop {
        let length = file.read(&mut part)?;
        if length == 0 {
            return Ok(at);
        }
        if let Some(end) = part[..length].iter().position(|byte| *byte == b'\n') {
            return Ok(at + end as u64 + 1);
        }
        at += length as u64;
    }
}

fn read_up_to(file: &mut File, part: &mut [u8]) -> std::io::Result<usize> {
    let mut all = 0;
    while all < part.len() {
        let length = file.read(&mut part[all..])?;
        if length == 0 {
            break;
        }
        all += length;
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neden: dosya ortadan bölünerek aranır; bir sınır kayarsa sızmış parola kabul edilir. Nasıl: bin
    /// parolanın özeti sıralı yazılır, hepsi aranır; listede olmayanlar bulunmamalıdır.\
    /// Why: the file is searched by halving; if an edge slips a leaked password is accepted. How: the
    /// digests of a thousand passwords are written in order and each is looked for; those that are not in
    /// the list must not be found.
    #[test]
    fn leaked_passwords_are_found_in_the_file() {
        let mut lines: Vec<String> = (0..1000)
            .map(|one| {
                let text = format!("sızmış {one}");
                let made = digest::digest(&digest::SHA1_FOR_LEGACY_USE_ONLY, text.as_bytes());
                format!("{}:{}", written(made.as_ref()).to_uppercase(), one * 7)
            })
            .collect();
        lines.sort();
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/account-leaked");
        std::fs::create_dir_all(&folder).expect("klasör açılır");
        for (name, ending) in [("unix.txt", "\n"), ("windows.txt", "\r\n")] {
            let file = folder.join(name);
            std::fs::write(&file, lines.join(ending)).expect("yazılır");
            for one in 0..1000 {
                assert!(
                    is_in(&file, &format!("sızmış {one}")).expect("okunur"),
                    "{one}"
                );
                assert!(
                    !is_in(&file, &format!("temiz {one}")).expect("okunur"),
                    "{one}"
                );
            }
        }
        std::fs::remove_dir_all(folder).expect("silinir");
    }

    /// Neden: sonuna yıl ve ünlem eklenen çok bilinen parola ile kişinin kendi adı ilk denenenlerdir.
    /// Nasıl: bilinen örnekler ve geçerli bir cümle denenir.\
    /// Why: a well-known password with a year and a mark at the end and the person's own name are tried
    /// first. How: known examples and a valid sentence are tried.
    #[test]
    fn common_passwords_are_refused() {
        let own = ["Ada Brook", "ada.brook@example.com"];
        for one in [
            "Parola2027!!",
            "123456789012",
            "aaaaaaaaaaaa",
            "GALATASARAY1905",
            "Ada.Brook1990",
            "adabrook2027",
        ] {
            assert!(is_common(one, &own), "{one}");
        }
        for one in ["mavi kedi dokuz tepe", "Xk7-qp2-Lm9-vt4"] {
            assert!(!is_common(one, &own), "{one}");
        }
    }
}
