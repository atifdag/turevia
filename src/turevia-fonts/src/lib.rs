//! Hazır temaların yazı tipleri. Açık lisanslı kaynaklardan üretilir; hepsinde Latin ve Arapça
//! harfler, eşit genişlikte rakamlar ve ₺ bulunur.
//!
//! Uygulamaya yalnız kullanılan ailelerin dosyaları girer.

/// Normal ve yarı kalın hâliyle bir yazı tipi ailesi.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct Family {
    /// Ailenin adı; temada bu ad yazar.
    pub name: &'static str,
    /// Olağan yazı, TTF.
    pub regular: &'static [u8],
    /// Yarı kalın yazı, TTF.
    pub semibold: &'static [u8],
    /// Web için dosyalar, WOFF2: dosya adı ve içeriği. Önce olağan, sonra yarı kalın yazı.
    pub web: [(&'static str, &'static [u8]); 2],
    /// Lisans metni. Yazı tipini dağıtan uygulama bu metni de gösterir.
    pub license: &'static str,
}

macro_rules! family {
    ($name:literal, $file:literal) => {
        Family {
            name: $name,
            regular: include_bytes!(concat!("../fonts/", $file, "-Regular.ttf")),
            semibold: include_bytes!(concat!("../fonts/", $file, "-SemiBold.ttf")),
            web: [
                (
                    concat!($file, "-Regular.woff2"),
                    include_bytes!(concat!("../fonts/", $file, "-Regular.woff2")),
                ),
                (
                    concat!($file, "-SemiBold.woff2"),
                    include_bytes!(concat!("../fonts/", $file, "-SemiBold.woff2")),
                ),
            ],
            license: include_str!(concat!("../fonts/", $file, "-LICENSE.txt")),
        }
    };
}

/// Turevia, Bahar ve Kış temalarının yazı tipi; Helvetica'ya benzer.
pub const TUREVIA_SANS: Family = family!("Turevia Sans", "TureviaSans");
/// Yaz ve Güz temalarının tırnaklı yazı tipi.
pub const TUREVIA_SERIF: Family = family!("Turevia Serif", "TureviaSerif");

/// Bütün aileler.
pub const ALL: [Family; 2] = [TUREVIA_SANS, TUREVIA_SERIF];

/// Yazı tiplerini web sayfasına tanıtan stil. `folder`, [`Family::web`] dosyalarının sunulduğu
/// adrestir. Tarayıcı yalnız seçili temanın dosyalarını indirir.
///
/// ```
/// let css = turevia_fonts::css(&[turevia_fonts::TUREVIA_SANS], "/fonts");
/// assert!(css.contains("url(\"/fonts/TureviaSans-Regular.woff2\")"));
/// ```
///
/// # Panics
///
/// Adreste tırnak, ters bölü, `<` veya satır sonu varsa durur.
#[must_use]
pub fn css(families: &[Family], folder: &str) -> String {
    assert!(
        !folder.contains(['"', '\\', '<', '\n', '\r']),
        "yazı tipi klasörünün adresi tırnak, ters bölü, < veya satır sonu içeremez"
    );
    let face = |family: &Family, (file, _): (&str, &[u8]), weight: u16| {
        format!(
            "@font-face{{font-family:\"{}\";font-weight:{weight};font-display:swap;src:url(\"{folder}/{file}\") format(\"woff2\")}}\n",
            family.name
        )
    };
    families
        .iter()
        .flat_map(|family| {
            [
                face(family, family.web[0], 400),
                face(family, family.web[1], 600),
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use turevia_theme::Theme;

    #[test]
    fn every_ready_theme_has_its_font() {
        for theme in Theme::ALL {
            let found = super::ALL
                .iter()
                .any(|family| Some(family.name) == theme.font);
            assert!(found, "{}", theme.id);
        }
    }
}
