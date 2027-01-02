use std::fmt;
use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::sync::Arc;

use aws_lc_rs::aead::{AES_256_GCM, Aad, NONCE_LEN, Nonce, RandomizedNonceKey};
use aws_lc_rs::{hkdf, hmac};
use turevia_validation::Kind;

use crate::{Error, Id, Result, Stamp, Value};

/// Şifreli sütunların anahtarları. Değerler listedeki ilk anahtarla şifrelenir; ötekiler yalnız eski
/// değerleri okumak içindir.\
/// The keys of the sealed columns. Values are encrypted with the first key of the list; the others are only
/// for reading old values.
///
/// Anahtar üç yerden gelebilir: sunucudaki bir dosya ([`file`](Self::file)), bir ortam değişkeninin yazısı
/// ([`read`](Self::read)) veya uygulamanın kendi anahtar hizmetinden aldığı baytlar ([`new`](Self::new)).\
/// A key can come from three places: a file on the server ([`file`](Self::file)), the text of an environment
/// variable ([`read`](Self::read)) or the bytes the app takes from a key service of its own
/// ([`new`](Self::new)).
///
/// Anahtar kaybolursa şifreli değerler bir daha okunamaz. Anahtar, veritabanının yedeğinden ayrı bir yerde
/// yedeklenir.\
/// If the key is lost the sealed values can never be read again. Back the key up in a place apart from the
/// backup of the database.
///
/// ```
/// use turevia_db::{Column, Id, Keyring, Table};
///
/// const ID: Column<Id> = Column::new("id");
/// const IDENTITY: Column<String> = Column::text("identity", 11).sealed();
/// const PEOPLE: Table = Table::new("people", &[&ID, &IDENTITY]);
///
/// # fn main() -> turevia_db::Result<()> {
/// let keys = Keyring::read(&Keyring::fresh()?)?;
/// let db = turevia_sqlite::memory().with_keys(keys);
/// # let _ = (db, PEOPLE);
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct Keyring(Arc<[Key]>);

struct Key {
    /// Anahtarın kendisinden çıkan numara. Her değerin başında yazar; başka anahtarla yazılan değer böyle
    /// tanınır.\
    /// A number that comes from the key itself. It is written at the start of every value; this is how a
    /// value written with another key is known.
    number: [u8; NUMBER],
    main: hkdf::Prk,
}

/// Değerin durduğu yer: tablo, sütun, kurum ve kaydın anahtarı. Değer bunlara bağlı şifrelenir; başka yere
/// taşınırsa açılmaz.\
/// Where a value stands: the table, the column, the tenant and the key of the record. The value is encrypted
/// bound to these; it does not open if it is moved elsewhere.
pub(crate) struct Place<'a> {
    pub table: &'a str,
    pub column: &'a str,
    pub owner: Option<Id>,
    pub record: &'a [Value],
}

const NUMBER: usize = 4;
/// Yazım biçiminin sürümü.\
/// The version of the way it is written.
const FORM: u8 = 1;
const HEAD: usize = 1 + NUMBER + NONCE_LEN;

impl fmt::Debug for Keyring {
    /// Yalnız anahtarların numaraları görünür.\
    /// Only the numbers of the keys are shown.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Keyring({})", self.numbers().join(", "))
    }
}

impl Keyring {
    /// Uygulamanın kendi anahtar hizmetinden aldığı anahtarlar. Yeni değerler `current` ile şifrelenir,
    /// `older` yalnız eski değerleri okur.\
    /// The keys the app takes from a key service of its own. New values are encrypted with `current`; `older`
    /// only reads old values.
    ///
    /// # Panics
    ///
    /// Aynı anahtar iki kez verilirse durur.\
    /// Stops if the same key is given twice.
    #[must_use]
    pub fn new(current: [u8; 32], older: &[[u8; 32]]) -> Self {
        let all = std::iter::once(&current).chain(older);
        Self::of(all.map(Key::new).collect()).expect("aynı anahtar iki kez verildi")
    }

    fn of(all: Vec<Key>) -> Option<Self> {
        for (at, key) in all.iter().enumerate() {
            if all[..at].iter().any(|one| one.number == key.number) {
                return None;
            }
        }
        (!all.is_empty()).then(|| Self(all.into()))
    }

    /// Yazıdan okur; ortam değişkeni ve dosya aynı biçimdedir. Her anahtar 64 onaltılık rakamdır; boşluk,
    /// virgül veya satır sonuyla ayrılır ve ilki geçerli olandır. `#` ile başlayan satır okunmaz.\
    /// Reads from text; the environment variable and the file look the same. Every key is 64 hexadecimal
    /// digits; they are separated by a space, a comma or a line end and the first one is the current one. A
    /// line that starts with `#` is not read.
    ///
    /// # Errors
    ///
    /// Yazıda anahtar yoksa, biri bozuksa veya aynısı iki kez yazıldıysa. Hata, anahtarı yazmaz.\
    /// If there is no key in the text, one is broken or the same one is written twice. The error does not
    /// write the key.
    pub fn read(text: &str) -> Result<Self> {
        let lines = text.lines().filter(|line| !line.trim().starts_with('#'));
        let words = lines.flat_map(|line| line.split([' ', '\t', ',']));
        let words = words.map(str::trim).filter(|word| !word.is_empty());
        let mut all = Vec::new();
        for (at, word) in words.enumerate() {
            let bytes = bytes(word).ok_or_else(|| {
                let text = format!("key {} is not 64 hexadecimal digits", at + 1);
                Error::wrong(text)
            })?;
            all.push(Key::new(&bytes));
        }
        if all.is_empty() {
            return Err(Error::wrong("no key was given"));
        }
        Self::of(all).ok_or_else(|| Error::wrong("the same key is given twice"))
    }

    /// Yeni bir anahtarın yazısı; ortam değişkenine ve anahtar hizmetine konur.\
    /// The text of a new key; it is put into an environment variable or a key service.
    ///
    /// # Errors
    ///
    /// Bilgisayar rastgele sayı veremezse.\
    /// If the computer cannot give random numbers.
    pub fn fresh() -> Result<String> {
        let mut all = [0; 32];
        random(&mut all)?;
        Ok(hex(&all))
    }

    /// Sunucudaki dosyadan okur.\
    /// Reads from a file on the server.
    ///
    /// # Errors
    ///
    /// Dosya yoksa, okunamıyorsa veya içindeki anahtar bozuksa.\
    /// If there is no file, it cannot be read or the key in it is broken.
    pub fn file(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let text = fs::read_to_string(path).map_err(|error| unread(path, &error))?;
        Self::read(&text)
    }

    /// Dosyadan okur; dosya yoksa yeni anahtarla kurar. Tek sunuculu kurulum içindir. Birden çok sunucuda
    /// dosya bir kez kurulur, ötekilere taşınır ve [`file`](Self::file) ile okunur; yoksa her sunucu ayrı
    /// anahtarla yazar.\
    /// Reads from the file and makes it with a new key if there is none. It is for an installation with one
    /// server. With several servers the file is made once, carried to the others and read with
    /// [`file`](Self::file); otherwise every server would write with a key of its own.
    ///
    /// # Errors
    ///
    /// Dosya okunamıyorsa veya yazılamıyorsa.\
    /// If the file cannot be read or written.
    pub fn file_or_new(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if !path.exists() {
            let text = format!("{}\n", Self::fresh()?);
            // Aynı anda açılan ikinci uygulama dosyayı kurmuşsa onunki okunur.
            // If a second app that started at the same time made the file, that one is read.
            match write_new(path, &text) {
                Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => {
                    return Err(unread(path, &error));
                }
                _ => {}
            }
        }
        Self::file(path)
    }

    /// Dosyanın başına yeni bir anahtar koyar; eskiler yerinde kalır. Ardından
    /// [`Schema::reseal`](crate::Schema::reseal) eski değerleri yeni anahtara geçirir.\
    /// Puts a new key at the start of the file; the old ones stay. [`Schema::reseal`](crate::Schema::reseal)
    /// then moves the old values to the new key.
    ///
    /// # Errors
    ///
    /// Dosya okunamıyorsa veya yazılamıyorsa; eski dosya o zaman olduğu gibi kalır.\
    /// If the file cannot be read or written; the old file stays as it is then.
    pub fn change_file(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let text = fs::read_to_string(path).map_err(|error| unread(path, &error))?;
        Self::read(&text)?;
        let text = format!("{}\n{text}", Self::fresh()?);
        let keys = Self::read(&text)?;
        // Yarım yazılan dosya bütün değerleri okunmaz kılardı; yanına yazılır, sonra yerine konur.
        // A half written file would make all values unreadable; it is written next to it and then put in
        // its place.
        let mut beside = path.as_os_str().to_owned();
        beside.push(".new");
        let beside = Path::new(&beside);
        let _ = fs::remove_file(beside);
        let done = write_new(beside, &text).and_then(|()| fs::rename(beside, path));
        done.map_err(|error| unread(path, &error))?;
        Ok(keys)
    }

    /// Anahtarların numaraları; ilki geçerli olandır. Günlüğe yazılabilir, anahtar bundan bulunamaz.\
    /// The numbers of the keys; the first one is the current one. They can be written to the log; the key
    /// cannot be found from them.
    #[must_use]
    pub fn numbers(&self) -> Vec<String> {
        self.0.iter().map(|key| hex(&key.number)).collect()
    }

    /// Eski anahtarlar da duruyor mu?\
    /// Are there old keys too?
    pub(crate) fn has_older(&self) -> bool {
        self.0.len() > 1
    }

    pub(crate) fn seal(&self, place: &Place<'_>, value: &Value) -> Result<Vec<u8>> {
        let key = &self.0[0];
        let mut text = encoded(value);
        let nonce = key
            .sealing(place)?
            .seal_in_place_append_tag(Aad::from(place.bytes()), &mut text)
            .map_err(|_| Error::wrong("the value could not be encrypted"))?;
        let mut all = Vec::with_capacity(HEAD + text.len());
        all.push(FORM);
        all.extend(key.number);
        all.extend(nonce.as_ref());
        all.append(&mut text);
        Ok(all)
    }

    pub(crate) fn open(&self, place: &Place<'_>, sealed: &[u8]) -> Result<Value> {
        let name = || format!("{}.{}", place.table, place.column);
        let broken = || Error::wrong(format!("a value of {} does not open", name()));
        let (head, text) = sealed.split_at_checked(HEAD).ok_or_else(broken)?;
        if head[0] != FORM {
            return Err(broken());
        }
        let (number, nonce) = head[1..].split_at(NUMBER);
        let Some(key) = self.0.iter().find(|key| key.number == number) else {
            let text = format!(
                "a value of {} was encrypted with key {}, which was not given",
                name(),
                hex(number)
            );
            return Err(Error::wrong(text));
        };
        let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| broken())?;
        let mut text = text.to_vec();
        let text = key
            .sealing(place)?
            .open_in_place(nonce, Aad::from(place.bytes()), &mut text)
            .map_err(|_| broken())?;
        decoded(text).ok_or_else(broken)
    }

    /// Değer geçerli anahtarla mı şifrelenmiş?\
    /// Is the value encrypted with the current key?
    pub(crate) fn is_current(&self, sealed: &[u8]) -> bool {
        sealed.get(1..=NUMBER) == Some(&self.0[0].number)
    }

    /// Değerin her anahtarla çıkan özeti; ilki geçerli anahtarınkidir.\
    /// The digest of a value with every key; the first one is that of the current key.
    pub(crate) fn digests(
        &self,
        table: &str,
        column: &str,
        owner: Option<Id>,
        value: &Value,
    ) -> Result<Vec<String>> {
        let mut text = owned(owner);
        text.extend(encoded(value));
        let digest = |key: &Key| {
            let key = hmac::Key::new(hmac::HMAC_SHA256, &key.part("match", table, column)?);
            Ok(hex(hmac::sign(&key, &text).as_ref()))
        };
        self.0.iter().map(digest).collect()
    }
}

impl Key {
    fn new(bytes: &[u8; 32]) -> Self {
        let main = hkdf::Salt::new(hkdf::HKDF_SHA256, b"turevia-db").extract(bytes);
        let mut number = [0; NUMBER];
        let name = [b"number".as_slice()];
        let full = main.expand(&name, hkdf::HKDF_SHA256);
        let mut whole = [0; 32];
        full.and_then(|full| full.fill(&mut whole))
            .expect("anahtarın numarası hesaplanır");
        number.copy_from_slice(&whole[..NUMBER]);
        Self { number, main }
    }

    /// Ana anahtardan çıkan ve yalnız bir sütunun bir işinde kullanılan anahtar.\
    /// A key that comes from the main one and is used only for one task of one column.
    fn part(&self, task: &str, table: &str, column: &str) -> Result<[u8; 32]> {
        // Adlar harf, rakam ve `_` taşır; `/` ile ayrılınca iki ayrı sütun aynı yazıyı vermez.
        // Names hold letters, digits and `_`; separated by `/`, two different columns never give the same
        // text.
        let parts = [task, "/", table, "/", column].map(str::as_bytes);
        let mut all = [0; 32];
        let done = self.main.expand(&parts, hkdf::HKDF_SHA256);
        done.and_then(|done| done.fill(&mut all))
            .map_err(|_| Error::wrong("the key of the column could not be made"))?;
        Ok(all)
    }

    fn sealing(&self, place: &Place<'_>) -> Result<RandomizedNonceKey> {
        let key = self.part("seal", place.table, place.column)?;
        RandomizedNonceKey::new(&AES_256_GCM, &key)
            .map_err(|_| Error::wrong("the key of the column could not be made"))
    }
}

impl Place<'_> {
    /// Tablo ve sütun anahtarın içindedir; burada kurum ve kayıt yazılır.\
    /// The table and the column are in the key; the tenant and the record are written here.
    fn bytes(&self) -> Vec<u8> {
        let mut all = owned(self.owner);
        for value in self.record {
            let value = encoded(value);
            all.extend((value.len() as u64).to_be_bytes());
            all.extend(value);
        }
        all
    }
}

fn owned(owner: Option<Id>) -> Vec<u8> {
    match owner {
        Some(owner) => std::iter::once(1).chain(owner.bytes()).collect(),
        None => vec![0],
    }
}

/// Değerin baytları; ilk bayt türüdür.\
/// The bytes of a value; the first byte is its type.
fn encoded(value: &Value) -> Vec<u8> {
    let (kind, bytes) = match value {
        Value::Empty => (0, Vec::new()),
        Value::Flag(flag) => (1, vec![u8::from(*flag)]),
        Value::Number(number) => (2, number.to_be_bytes().to_vec()),
        Value::Text(text) => (3, text.clone().into_bytes()),
        Value::Date(date) => (4, date.to_string().into_bytes()),
        Value::Time(time) => (5, time.to_string().into_bytes()),
        Value::DateTime(moment) => (6, moment.to_string().into_bytes()),
        Value::Stamp(stamp) => (7, stamp.0.to_be_bytes().to_vec()),
        Value::Id(id) => (8, id.bytes().to_vec()),
        Value::Bytes(bytes) => (9, bytes.clone()),
    };
    std::iter::once(kind).chain(bytes).collect()
}

fn decoded(bytes: &[u8]) -> Option<Value> {
    let (kind, bytes) = bytes.split_first()?;
    let text = || std::str::from_utf8(bytes).ok();
    Some(match kind {
        0 => Value::Empty,
        1 => Value::Flag(bytes == [1]),
        2 => Value::Number(i64::from_be_bytes(bytes.try_into().ok()?)),
        3 => Value::Text(text()?.to_owned()),
        4 => Value::Date(text()?.parse().ok()?),
        5 => Value::Time(text()?.parse().ok()?),
        6 => Value::DateTime(text()?.parse().ok()?),
        7 => Value::Stamp(Stamp(i64::from_be_bytes(bytes.try_into().ok()?))),
        8 => Value::Id(Id::from_bytes(bytes.try_into().ok()?)),
        9 => Value::Bytes(bytes.to_vec()),
        _ => return None,
    })
}

fn random(bytes: &mut [u8]) -> Result<()> {
    aws_lc_rs::rand::fill(bytes).map_err(|_| Error::wrong("no random numbers could be made"))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn bytes(word: &str) -> Option<[u8; 32]> {
    let signs = word.as_bytes();
    if signs.len() != 64 || !signs.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let mut all = [0; 32];
    for (at, byte) in all.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&word[2 * at..2 * at + 2], 16).ok()?;
    }
    Some(all)
}

fn unread(path: &Path, error: &std::io::Error) -> Error {
    let text = format!("the key file {}: {error}", path.display());
    Error::new(Kind::Unexpected, text)
}

/// Dosyayı yalnız uygulamanın kullanıcısı okuyacak biçimde kurar.\
/// Makes the file so that only the user of the app can read it.
fn write_new(path: &Path, text: &str) -> std::io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neden: bir sütunun değeri başka kayda, başka kuruma veya başka sütuna taşınınca açılırsa veritabanına
    /// yazabilen biri bir kişinin bilgisini başkasınınkiyle değiştirebilir. Nasıl: bir değer şifrelenir,
    /// yerinin her parçası tek tek değiştirilip açılması istenir.\
    /// Why: if a value opens after it is moved to another record, tenant or column, someone who can write to
    /// the database could swap one person's data with another's. How: a value is encrypted and opening it is
    /// tried with every part of its place changed one by one.
    #[test]
    fn a_value_opens_only_in_its_own_place() {
        let keys = Keyring::new([7; 32], &[]);
        let (record, other) = ([Value::Id(Id::new())], [Value::Id(Id::new())]);
        let own = || Place {
            table: "people",
            column: "identity",
            owner: Some(Id::from_bytes([1; 16])),
            record: &record,
        };
        let value = Value::Text("12345678901".to_owned());
        let sealed = keys.seal(&own(), &value).expect("şifrelenir");
        assert_eq!(keys.open(&own(), &sealed).expect("açılır"), value);
        // Aynı değer iki kez aynı baytları vermez.
        // The same value does not give the same bytes twice.
        assert_ne!(keys.seal(&own(), &value).expect("şifrelenir"), sealed);
        let moved = [
            Place {
                table: "staff",
                ..own()
            },
            Place {
                column: "phone",
                ..own()
            },
            Place {
                owner: None,
                ..own()
            },
            Place {
                record: &other,
                ..own()
            },
        ];
        for place in moved {
            assert!(keys.open(&place, &sealed).is_err());
        }
        let mut broken = sealed.clone();
        *broken.last_mut().expect("bayt var") ^= 1;
        assert!(keys.open(&own(), &broken).is_err());
        assert!(keys.open(&own(), &sealed[..HEAD - 1]).is_err());
        let other = Keyring::new([8; 32], &[]);
        let error = other.open(&own(), &sealed).expect_err("anahtar yok");
        assert!(error.to_string().contains(&keys.numbers()[0]), "{error}");
        let both = Keyring::new([8; 32], &[[7; 32]]);
        assert_eq!(both.open(&own(), &sealed).expect("açılır"), value);
        assert!(!both.is_current(&sealed));
    }

    /// Neden: bozuk yazılan anahtar fark edilmezse uygulama yanlış anahtarla yazar; anahtar hata yazısında
    /// görünürse günlüğe sızar. Nasıl: doğru ve bozuk yazılar okunur, hata ve görünüm yazılarında anahtar
    /// aranır.\
    /// Why: if a wrongly written key goes unnoticed the app writes with the wrong key; if the key shows in an
    /// error text it leaks to the log. How: right and broken texts are read and the key is looked for in the
    /// errors and in the way the keys are shown.
    #[test]
    fn keys_are_read_and_never_shown() {
        let (one, two) = ("0a".repeat(32), "0B".repeat(32));
        let text = format!("# en üstteki geçerli\n{one}\n\n{two}\n");
        let keys = Keyring::read(&text).expect("okunur");
        assert_eq!(
            keys.numbers(),
            Keyring::new([10; 32], &[[11; 32]]).numbers()
        );
        assert_eq!(
            keys.numbers(),
            Keyring::read(&format!("{one},{two}"))
                .expect("okunur")
                .numbers()
        );
        assert!(!format!("{keys:?}").contains(&one));
        for wrong in [
            "",
            "# yok",
            &one[1..],
            &format!("{one} {one}"),
            &"zz".repeat(32),
        ] {
            let error = Keyring::read(wrong).expect_err("bozuk").to_string();
            assert!(wrong.is_empty() || !error.contains(wrong), "{error}");
        }
        assert!(Keyring::read(&Keyring::fresh().expect("üretilir")).is_ok());
    }

    /// Neden: anahtar dosyası yarım kalırsa veya eski anahtar kaybolursa veriler okunmaz. Nasıl: dosya
    /// kurulur, yeniden okunur, anahtarı değiştirilir; eski anahtarın durduğuna ve dosyayı başkasının
    /// okuyamadığına bakılır.\
    /// Why: if the key file is left half written or the old key is lost, the data cannot be read. How: the
    /// file is made, read again and its key is changed; the old key must stay and others must not be able to
    /// read the file.
    #[test]
    fn the_key_file_keeps_the_old_keys() {
        let path = std::env::temp_dir().join(format!("turevia-keys-{}", Id::new()));
        assert!(Keyring::file(&path).is_err());
        let first = Keyring::file_or_new(&path).expect("kurulur").numbers();
        assert_eq!(
            Keyring::file_or_new(&path).expect("okunur").numbers(),
            first
        );
        let changed = Keyring::change_file(&path).expect("değişir").numbers();
        assert_eq!((changed.len(), &changed[1]), (2, &first[0]));
        assert_eq!(Keyring::file(&path).expect("okunur").numbers(), changed);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).expect("dosya var").permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        fs::remove_file(&path).expect("silinir");
    }

    /// Neden: bir tür geri okunurken bozulursa şifreli alan yanlış değer verir. Nasıl: her türden bir değer
    /// bayta çevrilip geri okunur.\
    /// Why: if a type is spoiled while it is read back, a sealed field gives a wrong value. How: a value of
    /// every type is turned into bytes and read back.
    #[test]
    fn every_type_is_read_back() {
        let day = "2026-02-28".parse().expect("gün");
        for value in [
            Value::Empty,
            Value::Flag(true),
            Value::Flag(false),
            Value::Number(i64::MIN),
            Value::Text("İğdır".to_owned()),
            Value::Date(day),
            Value::Time("23:59".parse().expect("saat")),
            Value::DateTime("2026-02-28T14:30".parse().expect("an")),
            Value::Stamp(Stamp(-1)),
            Value::Id(Id::new()),
            Value::Bytes(vec![0, 255]),
        ] {
            assert_eq!(decoded(&encoded(&value)), Some(value));
        }
    }
}
