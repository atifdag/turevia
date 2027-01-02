/// İstek anahtarını taşıyan başlığın adı.\
/// The name of the header that carries the request key.
pub const REQUEST_KEY: &str = "idempotency-key";

/// Okunup söylenebilen yeni numara: 12 işaret; kolay karışan I, L, O ve U harfleri yoktur. İstek
/// numarası ve hata kodu bununla üretilir; gizli değildir, yetki vermez.\
/// A new number that can be read out loud: 12 signs, without the letters I, L, O and U, which are
/// easily mixed up. Request numbers and error codes are made with it; it is not secret and gives no
/// rights.
///
/// ```
/// assert_eq!(turevia_api::new_code().len(), 12);
/// ```
#[must_use]
pub fn new_code() -> String {
    signs(random(), 12)
}

/// Kayıt ekleyen isteğin anahtarı. Aynı istek yeniden denenirken aynı anahtarla gider; sunucu işi
/// ikinci kez yapmaz, ilk yanıtı döndürür.\
/// The key of a request that adds a record. When the same request is tried again it goes with the
/// same key; the server does not do the work a second time but returns the first response.
#[must_use]
pub fn new_request_key() -> String {
    signs(random(), 12) + &signs(random(), 12)
}

fn signs(random: u64, count: u32) -> String {
    const SIGNS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let sign = |at: u32| char::from(SIGNS[(random >> (at * 5)) as usize & 31]);
    (0..count).map(sign).collect()
}

fn random() -> u64 {
    // Rastgele sayı alınamıyorsa zaman kullanılır; numara yalnız ayırt eder.
    // The time is used if there is no random number; the number only tells requests apart.
    getrandom::u64().unwrap_or_else(|_| now().wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

/// 1970'ten bu yana geçen milisaniye.\
/// The milliseconds since 1970.
pub(crate) fn now() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        js_sys::Date::now() as u64
    }
    #[cfg(not(target_family = "wasm"))]
    {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        now.map_or(0, |now| u64::try_from(now.as_millis()).unwrap_or(0))
    }
}
