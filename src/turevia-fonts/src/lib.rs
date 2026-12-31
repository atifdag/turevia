//! Hazır temaların yazı tipleri. Açık lisanslı kaynaklardan üretilir; hepsinde Latin ve Arapça
//! harfler, eşit genişlikte rakamlar ve ₺ bulunur.
//! The fonts of the ready themes. They are built from openly licensed sources; all of them have
//! Latin and Arabic letters, digits of equal width and ₺.
//!
//! Uygulamaya yalnız kullanılan ailelerin dosyaları girer.
//! Only the files of the families in use end up in the app.

/// Normal ve yarı kalın hâliyle bir yazı tipi ailesi.
/// A font family in regular and semibold.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct Family {
    /// Ailenin adı; temada bu ad yazar.
    /// The name of the family; the theme carries this name.
    pub name: &'static str,
    /// Olağan yazı, TTF.
    /// Regular text, TTF.
    pub regular: &'static [u8],
    /// Yarı kalın yazı, TTF.
    /// Semibold text, TTF.
    pub semibold: &'static [u8],
    /// Web için dosyalar, WOFF2: dosya adı ve içeriği. Önce olağan, sonra yarı kalın yazı.
    /// Files for the web, WOFF2: file name and content. Regular first, then semibold.
    pub web: [(&'static str, &'static [u8]); 2],
    /// Lisans metni. Yazı tipini dağıtan uygulama bu metni de gösterir.
    /// The license text. An app that distributes the font shows this text too.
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
/// The font of the Turevia, Spring and Winter themes; similar to Helvetica.
pub const TUREVIA_SANS: Family = family!("Turevia Sans", "TureviaSans");
/// Yaz ve Güz temalarının tırnaklı yazı tipi.
/// The serif font of the Summer and Autumn themes.
pub const TUREVIA_SERIF: Family = family!("Turevia Serif", "TureviaSerif");

/// Bütün aileler.
/// All families.
pub const ALL: [Family; 2] = [TUREVIA_SANS, TUREVIA_SERIF];

/// Yazı tiplerini web sayfasına tanıtan stil. `folder`, [`Family::web`] dosyalarının sunulduğu
/// adrestir. Tarayıcı yalnız seçili temanın dosyalarını indirir.
/// The style that introduces the fonts to the web page. `folder` is the address where the
/// [`Family::web`] files are served. The browser downloads only the files of the chosen theme.
///
/// ```
/// let css = turevia_fonts::css(&[turevia_fonts::TUREVIA_SANS], "/fonts");
/// assert!(css.contains("url(\"/fonts/TureviaSans-Regular.woff2\")"));
/// ```
///
/// # Panics
///
/// Adreste tırnak, ters bölü, `<` veya satır sonu varsa durur.
/// Stops if the address has a quotation mark, a backslash, `<` or a line break.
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

    /// Yazı tipi adı olan ama pakette bulunmayan tema sistem yazısıyla görünür. Hazır temaların yazı tipi adları
    /// paketteki adlarla eşlenir.
    /// A theme whose font has a name but is not in the package is shown in the system font. The font names of the
    /// ready themes are matched with those in the package.
    #[test]
    fn every_ready_theme_has_its_font() {
        for theme in Theme::ALL {
            let Some(font) = theme.font else { continue };
            let found = super::ALL.iter().any(|family| family.name == font);
            assert!(found, "{}", theme.id);
        }
    }
}
