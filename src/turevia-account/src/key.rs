//! Rastgele anahtarlar ve özetleri.\
//! Random keys and their digests.

use std::fmt::Write as _;

#[cfg(feature = "codes")]
use aws_lc_rs::constant_time;
use aws_lc_rs::{digest, rand};
use turevia_config::Secret;
use turevia_db::{Error, Result};
use turevia_validation::Kind;

pub(crate) fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    rand::fill(&mut bytes)
        .map_err(|_| Error::new(Kind::Unexpected, "no random numbers from the computer"))?;
    Ok(bytes)
}

/// Tahmin edilemeyen yeni anahtar. Veritabanında yalnız özeti durur; veritabanını okuyan kişi anahtarı
/// kullanamaz.\
/// A new key that cannot be guessed. Only its digest stands in the database; someone who reads the database
/// cannot use the key.
pub(crate) fn fresh() -> Result<Secret> {
    Ok(Secret::new(written(&random::<32>()?)))
}

/// Yazıların özeti. Her birinin uzunluğu da katılır; `ab` ile `c`, `a` ile `bc` gibi görünmez.\
/// The digest of the texts. The length of each is included too; `ab` with `c` does not look like `a` with
/// `bc`.
pub(crate) fn digest(parts: &[&str]) -> String {
    let mut all = digest::Context::new(&digest::SHA256);
    for part in parts {
        all.update(&(part.len() as u64).to_be_bytes());
        all.update(part.as_bytes());
    }
    written(all.finish().as_ref())
}

/// Altı haneli kod. Her sayı eşit olasılıkla gelir.\
/// A code of six digits. Every number is equally likely.
#[cfg(feature = "codes")]
pub(crate) fn code() -> Result<Secret> {
    const MOST: u32 = u32::MAX - u32::MAX % 1_000_000;
    loop {
        let number = u32::from_be_bytes(random::<4>()?);
        if number < MOST {
            return Ok(Secret::new(format!("{:06}", number % 1_000_000)));
        }
    }
}

/// İki özet aynı mı? Süre, ne kadarının tuttuğunu belli etmez.\
/// Are the two digests the same? The time taken does not tell how much of them matched.
#[cfg(feature = "codes")]
pub(crate) fn same(one: &str, two: &str) -> bool {
    constant_time::verify_slices_are_equal(one.as_bytes(), two.as_bytes()).is_ok()
}

pub(crate) fn written(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(text, "{byte:02x}");
    }
    text
}
