//! Doğrulama uygulamasının ürettiği kodun hesabı.\
//! The calculation of the code an authenticator app produces.

use std::fmt;

/// Bir kodun geçerli kaldığı süre, saniye.\
/// How long a code stays valid, in seconds.
const PERIOD: u64 = 30;
/// Hesaptaki özetin bir defada işlediği bayt.\
/// The number of bytes the digest in the calculation takes at a time.
const BLOCK: usize = 64;
const LETTERS: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Kullanıcının telefonundaki doğrulama uygulamasıyla sunucunun paylaştığı gizli anahtar.
/// Uygulama ve sunucu, anahtardan ve saatten 30 saniyede bir aynı altı haneli kodu üretir.\
/// The secret key shared by the authenticator app on the user's phone and the server. From the key
/// and the clock both produce the same six-digit code every 30 seconds.
///
/// Anahtarın baytlarını uygulama, güvenli bir rastgele sayı kaynağından verir; 20 bayt yeterlidir.
/// Anahtarı şifreli saklayın ve günlüğe yazmayın. Art arda yanlış kod denenmesini de uygulama
/// sınırlar.\
/// The app supplies the bytes of the key from a secure random source; 20 bytes are enough. Store
/// the key encrypted and never write it to a log. The app also limits how many wrong codes can be
/// tried in a row.
///
/// ```
/// use turevia_validation::AuthenticatorKey;
///
/// // Örnek anahtar; gerçek uygulamada her kullanıcıya rastgele üretilir.
/// // An example key; a real app makes a random one for every user.
/// let key = AuthenticatorKey::new(b"12345678901234567890").unwrap();
///
/// // Saat, 1970'ten bu yana geçen saniyedir.
/// // The time is the number of seconds since 1970.
/// assert_eq!(key.code_at(59), "287082");
///
/// // Doğru kod bir kez kabul edilir; dönen sıra numarasını saklayın.
/// // A right code is accepted once; store the step number that comes back.
/// let used = key.check("287082", 59, None);
/// assert_eq!(used, Some(1));
/// assert_eq!(key.check("287082", 59, used), None);
///
/// // Bu bağlantı karekoda konur; doğrulama uygulaması okuyunca anahtarı tanır.
/// // This link goes into a QR code; the authenticator app learns the key by reading it.
/// assert!(key.link("Örnek Mağaza", "ada@example.com").starts_with("otpauth://totp/"));
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct AuthenticatorKey(Vec<u8>);

/// Anahtar hata ayıklama çıktısında görünmez.\
/// The key is not shown in debug output.
impl fmt::Debug for AuthenticatorKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticatorKey(..)")
    }
}

impl AuthenticatorKey {
    /// Baytlardan bir anahtar. 16 bayttan kısa anahtar kolay bulunur; o durumda `None` döner.\
    /// A key from bytes. A key shorter than 16 bytes is easy to find; `None` comes back for it.
    #[must_use]
    pub fn new(bytes: &[u8]) -> Option<Self> {
        (bytes.len() >= 16).then(|| Self(bytes.to_vec()))
    }

    /// Yazılı anahtarı okur; boşluklar ve küçük harf kabul edilir. Yazı anahtar değilse veya kısaysa
    /// `None` döner.\
    /// Reads a written key; spaces and small letters are accepted. `None` comes back if the text is
    /// not a key or is too short.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (mut bytes, mut held, mut bits) = (Vec::new(), 0_u32, 0);
        let text = text.trim_end_matches('=');
        for letter in text.bytes().filter(|one| !one.is_ascii_whitespace()) {
            let letter = letter.to_ascii_uppercase();
            let value = LETTERS.iter().position(|one| *one == letter)?;
            held = (held << 5 | u32::try_from(value).ok()?) & 0xfff;
            bits += 5;
            if bits >= 8 {
                bits -= 8;
                bytes.push((held >> bits & 0xff) as u8);
            }
        }
        Self::new(&bytes)
    }

    /// Anahtarın yazılı hali. Karekodu okutamayan kullanıcı bunu elle yazar; veritabanında da bu
    /// haliyle, şifrelenerek saklanabilir.\
    /// The key as text. A user who cannot scan the QR code types this; it can also be stored in the
    /// database in this form, encrypted.
    #[must_use]
    pub fn text(&self) -> String {
        let mut text = String::new();
        for five in self.0.chunks(5) {
            let mut all = [0; 8];
            all[3..3 + five.len()].copy_from_slice(five);
            let held = u64::from_be_bytes(all);
            let count = (five.len() * 8).div_ceil(5);
            for index in 0..count {
                let value = held >> (35 - index * 5) & 31;
                text.push(char::from(LETTERS[value as usize]));
            }
        }
        text
    }

    /// Doğrulama uygulamasına okutulacak karekodun içindeki bağlantı. `issuer` ürünün, `account`
    /// kullanıcının adıdır; ikisi de uygulamada görünür. Bağlantı anahtarı taşır, başka yerde
    /// göstermeyin.\
    /// The link inside the QR code the authenticator app scans. `issuer` is the name of the product
    /// and `account` that of the user; both are seen in the app. The link carries the key, so do
    /// not show it anywhere else.
    #[must_use]
    pub fn link(&self, issuer: &str, account: &str) -> String {
        let (issuer, account) = (escaped(issuer), escaped(account));
        let key = self.text();
        format!("otpauth://totp/{issuer}:{account}?secret={key}&issuer={issuer}")
    }

    /// Verilen saatteki kod. `seconds`, 1970'ten bu yana geçen saniyedir.\
    /// The code at the given time. `seconds` is the number of seconds since 1970.
    #[must_use]
    pub fn code_at(&self, seconds: u64) -> String {
        self.code(seconds / PERIOD)
    }

    /// Yazılan kodu denetler. Telefonun saati biraz ileri veya geri olabileceği için bir önceki ve
    /// bir sonraki kod da kabul edilir. Kod doğruysa sıra numarası döner.\
    /// Checks the code typed. The one before and the one after are accepted too, since the clock of
    /// the phone may be a little off. The step number of the code comes back if it is right.
    ///
    /// Dönen sayıyı kullanıcıyla birlikte saklayın ve bir sonraki denetimde `last` olarak verin;
    /// böylece görülüp çalınan kod ikinci kez kullanılamaz. Kodu [`OneTimeCodeRule`] ile okuyup
    /// verin.\
    /// Store that number with the user and pass it as `last` in the next check; a code someone saw
    /// then cannot be used again. Read the code with [`OneTimeCodeRule`] first.
    ///
    /// [`OneTimeCodeRule`]: crate::OneTimeCodeRule
    #[must_use]
    pub fn check(&self, code: &str, seconds: u64, last: Option<u64>) -> Option<u64> {
        let now = seconds / PERIOD;
        let mut found = None;
        for step in now.saturating_sub(1)..=now.saturating_add(1) {
            // Bütün kodlar hep denenir; süre, kodun ne kadar yakın olduğunu belli etmez.
            // Every code is always tried; the time it takes does not tell how close the code was.
            let same = same(self.code(step).as_bytes(), code.as_bytes());
            if same && last.is_none_or(|last| step > last) {
                found = Some(step);
            }
        }
        found
    }

    fn code(&self, step: u64) -> String {
        let digest = signed(&self.0, &step.to_be_bytes());
        let start = usize::from(digest[19] & 0xf);
        let four = [0, 1, 2, 3].map(|index| digest[start + index]);
        let number = u32::from_be_bytes(four) & 0x7fff_ffff;
        format!("{:06}", number % 1_000_000)
    }
}

/// Bağlantıda özel anlamı olan karakterleri `%` ile yazar.\
/// Writes the characters that mean something in a link with `%`.
fn escaped(text: &str) -> String {
    let mut result = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            result.push(char::from(byte));
        } else {
            result.push_str(&format!("%{byte:02X}"));
        }
    }
    result
}

/// İlk farkta durmadan karşılaştırır.\
/// Compares without stopping at the first difference.
fn same(one: &[u8], two: &[u8]) -> bool {
    let differences = one
        .iter()
        .zip(two)
        .fold(0, |all, (one, two)| all | one ^ two);
    one.len() == two.len() && differences == 0
}

/// Anahtarla imzalanmış özet (HMAC-SHA-1, RFC 2104). Doğrulama uygulamaları bu özeti kullanır.\
/// The digest signed with the key (HMAC-SHA-1, RFC 2104). Authenticator apps use this digest.
fn signed(key: &[u8], text: &[u8]) -> [u8; 20] {
    let mut block = [0; BLOCK];
    if key.len() > BLOCK {
        block[..20].copy_from_slice(&digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let inner = digest(&[&block.map(|byte| byte ^ 0x36), text].concat());
    digest(&[&block.map(|byte| byte ^ 0x5c)[..], &inner].concat())
}

/// SHA-1 özeti (RFC 3174).\
/// The SHA-1 digest (RFC 3174).
fn digest(text: &[u8]) -> [u8; 20] {
    let mut padded = text.to_vec();
    padded.push(0x80);
    while padded.len() % BLOCK != BLOCK - 8 {
        padded.push(0);
    }
    padded.extend((text.len() as u64 * 8).to_be_bytes());

    let mut state = [
        0x6745_2301_u32,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];
    for block in padded.as_chunks::<BLOCK>().0 {
        let mut words = [0_u32; 80];
        for (word, four) in words.iter_mut().zip(block.as_chunks().0) {
            *word = u32::from_be_bytes(*four);
        }
        for index in 16..80 {
            let mixed = [3, 8, 14, 16].map(|back| words[index - back]);
            words[index] = mixed.iter().fold(0, |all, word| all ^ word).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = state;
        for (index, word) in words.iter().enumerate() {
            let (mixed, constant) = match index {
                0..20 => (b & c | !b & d, 0x5a82_7999),
                20..40 => (b ^ c ^ d, 0x6ed9_eba1),
                40..60 => (b & c | b & d | c & d, 0x8f1b_bcdc),
                _ => (b ^ c ^ d, 0xca62_c1d6),
            };
            let next = [mixed, e, constant, *word]
                .iter()
                .fold(a.rotate_left(5), |all, one| all.wrapping_add(*one));
            (a, b, c, d, e) = (next, a, b.rotate_left(30), c, d);
        }
        for (word, more) in state.iter_mut().zip([a, b, c, d, e]) {
            *word = word.wrapping_add(more);
        }
    }
    let mut result = [0; 20];
    for (four, word) in result.as_chunks_mut().0.iter_mut().zip(state) {
        *four = word.to_be_bytes();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> AuthenticatorKey {
        AuthenticatorKey::new(b"12345678901234567890").unwrap()
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    /// Kod, telefondaki uygulamanın ürettiğiyle aynı olmalı. Standardın (RFC 6238, 3174, 2202)
    /// yayımladığı örnekler hesaplanır.
    /// The code must be the same as the one the app on the phone produces. The examples published
    /// by the standards (RFC 6238, 3174, 2202) are calculated.
    #[test]
    fn codes_match_the_published_examples() {
        for (seconds, code) in [
            (59, "287082"),
            (1_111_111_109, "081804"),
            (1_111_111_111, "050471"),
            (1_234_567_890, "005924"),
            (2_000_000_000, "279037"),
            (20_000_000_000, "353130"),
        ] {
            assert_eq!(key().code_at(seconds), code, "{seconds}");
        }
        assert_eq!(
            hex(&digest(b"abc")),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        let long = "a".repeat(1_000_000);
        let long = hex(&digest(long.as_bytes()));
        assert_eq!(long, "34aa973cd4c4daa4f61eeb2bdbad27316534016f");
        let signature = signed(
            &[0xaa; 80],
            b"Test Using Larger Than Block-Size Key - Hash Key First",
        );
        assert_eq!(hex(&signature), "aa4ae5e15272d00e95705637ce8a3b55ed402112");
    }

    /// Çalınan veya eskiyen kod işe yaramamalı, saati az kayan telefon ise giriş yapabilmeli. Aynı
    /// kod ikinci kez, bir adım ve iki adım uzaktan denenir.
    /// A stolen or old code must not work, but a phone whose clock is a little off must. The same
    /// code is tried a second time, from one step away and from two.
    #[test]
    fn a_code_works_once_and_only_near_its_time() {
        let (key, now) = (key(), 1_111_111_111);
        let (step, code) = (now / PERIOD, key.code_at(now));
        for seconds in [now - PERIOD, now, now + PERIOD] {
            assert_eq!(key.check(&code, seconds, None), Some(step));
        }
        for seconds in [now - 2 * PERIOD, now + 2 * PERIOD] {
            assert_eq!(key.check(&code, seconds, None), None);
        }
        assert_eq!(key.check(&code, now, Some(step)), None);
        assert_eq!(key.check(&code, now, Some(step - 1)), Some(step));
        for wrong in ["", "05047", "0504711", "050472"] {
            assert_eq!(key.check(wrong, now, None), None, "{wrong}");
        }
        assert_eq!(key.check(&key.code_at(0), 0, None), Some(0));
    }

    /// Anahtar saklanıp geri okununca değişmemeli, günlükte görünmemeli; bağlantı ürün adındaki
    /// işaretlerle bozulmamalı. Farklı uzunlukta anahtarlar yazılıp okunur.
    /// The key must not change when stored and read back and must not be seen in a log; signs in the
    /// product name must not break the link. Keys of different lengths are written and read.
    #[test]
    fn keys_survive_as_text() {
        assert_eq!(key().text(), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
        for length in 16..=70 {
            let bytes: Vec<u8> = (0..length).map(|one: u8| one.wrapping_mul(37)).collect();
            let key = AuthenticatorKey::new(&bytes).unwrap();
            assert_eq!(AuthenticatorKey::parse(&key.text()), Some(key));
        }
        let spaced = "gezd gnbv gy3t qojq gezd gnbv gy3t qojq";
        assert_eq!(AuthenticatorKey::parse(spaced), Some(key()));
        for wrong in ["", "GEZDGNBV", "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJ1"] {
            assert_eq!(AuthenticatorKey::parse(wrong), None, "{wrong}");
        }
        assert_eq!(AuthenticatorKey::new(&[1; 15]), None);
        assert_eq!(format!("{:?}", key()), "AuthenticatorKey(..)");
        assert_eq!(
            key().link("A&B: Ürün", "ada@example.com"),
            "otpauth://totp/A%26B%3A%20%C3%9Cr%C3%BCn:ada%40example.com\
             ?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=A%26B%3A%20%C3%9Cr%C3%BCn"
        );
    }
}
