//! Arayüzün yazı tipi. Dosyalar özgün hâliyledir ve [`LICENSE`] ile dağıtılır.

/// Yazı tipinin adı.
pub const FAMILY: &str = "Vazirmatn";

/// Olağan yazı, TTF.
pub const REGULAR: &[u8] = include_bytes!("../fonts/Vazirmatn-Regular.ttf");
/// Yarı kalın yazı, TTF.
pub const SEMIBOLD: &[u8] = include_bytes!("../fonts/Vazirmatn-SemiBold.ttf");

/// Web için olağan yazı, WOFF2.
pub const WEB_REGULAR: &[u8] = include_bytes!("../fonts/Vazirmatn-Regular.woff2");
/// Web için yarı kalın yazı, WOFF2.
pub const WEB_SEMIBOLD: &[u8] = include_bytes!("../fonts/Vazirmatn-SemiBold.woff2");

/// Yazı tipinin lisansı. Uygulama, lisans listesinde bu metni gösterir.
pub const LICENSE: &str = include_str!("../OFL.txt");
