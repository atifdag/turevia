use iced::advanced::graphics::text::cosmic_text::fontdb::{Database, Family, ID, Query, Weight};
use iced::advanced::graphics::text::font_system;

use super::settings::told;

/// Yazı tipi vermeyen temanın yazısını sistemde seçilen yazı tipine bağlar. İlk pencere açılmadan
/// çağrılır; sonra değişirse çizilmiş yazılar eski boylarında kalır.\
/// Ties the text of a theme that gives no font to the font chosen in the system. It is called
/// before the first window opens; if it changed later, the drawn texts would keep their old sizes.
pub(crate) fn use_system_font() {
    let Ok(mut system) = font_system().write() else {
        return;
    };
    let fonts = system.raw().db_mut();
    let chosen = told(
        "gsettings",
        &["get", "org.gnome.desktop.interface", "font-name"],
    );
    // GNOME'un ayarı yoksa veya yazı tipi kurulu değilse dağıtımın seçtiği kullanılır.
    // If there is no GNOME setting or the font is not installed, the one chosen by the
    // distribution is used.
    let family = chosen
        .and_then(|text| family(text.trim_matches('\''), fonts))
        .or_else(|| {
            let usual = told("fc-match", &["-f", "%{family[0]}", "sans-serif"])?;
            family(&usual, fonts)
        });
    if let Some(family) = family {
        give_semibold(fonts, &family);
        fonts.set_sans_serif_family(family);
    }
}

/// Ayardaki yazıdan kurulu yazı tipinin adını bulur; boyu ve biçimi sondan atar.\
/// Finds the name of the installed font in the text of the setting; drops the size and the style
/// from the end.
fn family(text: &str, fonts: &Database) -> Option<String> {
    let mut rest = text;
    loop {
        rest = rest.trim_end_matches([' ', ',']);
        if rest.is_empty() {
            return None;
        }
        if closest(fonts, rest, Weight::NORMAL).is_some() {
            return Some(rest.to_owned());
        }
        rest = &rest[..rest.rfind([' ', ',']).unwrap_or(0)];
    }
}

fn closest(fonts: &Database, family: &str, weight: Weight) -> Option<ID> {
    let families = &[Family::Name(family)];
    fonts.query(&Query {
        families,
        weight,
        ..Query::default()
    })
}

/// Yarı kalın kesimi olmayan yazı tipinin en yakın kesimini yarı kalın diye de tanıtır. Çizici
/// kalınlığı tam uyan kesimi arar, bulamazsa bambaşka bir yazı tipine geçer.\
/// Also introduces the closest face of a font without a semibold one as semibold. The renderer
/// looks for a face of exactly that weight and otherwise turns to a wholly different font.
fn give_semibold(fonts: &mut Database, family: &str) {
    let near = closest(fonts, family, Weight::SEMIBOLD);
    let Some(mut face) = near.and_then(|id| fonts.face(id)).cloned() else {
        return;
    };
    if face.weight != Weight::SEMIBOLD {
        face.weight = Weight::SEMIBOLD;
        fonts.push_face_info(face);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use iced::advanced::graphics::text::cosmic_text::fontdb::{
        FaceInfo, Language, Source, Stretch, Style,
    };

    use super::*;

    /// Yalnız olağan kesimi olan bir yazı tipi.
    /// A font that has only its usual face.
    fn fonts() -> Database {
        let mut fonts = Database::new();
        fonts.push_face_info(FaceInfo {
            id: ID::dummy(),
            source: Source::Binary(Arc::new([])),
            index: 0,
            families: vec![("Deneme Sans".to_owned(), Language::English_UnitedStates)],
            post_script_name: "DenemeSans".to_owned(),
            style: Style::Normal,
            weight: Weight::NORMAL,
            stretch: Stretch::Normal,
            monospaced: false,
        });
        fonts
    }

    /// Neyi: Ayardaki boy ve biçim atılır, kurulu olmayan yazı tipi alınmaz.
    /// Niçin: Yanlış ad verilirse yazılar rastgele bir yazı tipiyle çizilir.
    /// Nasıl: Tek yazı tipi verilir, adı ayarda yazılabilecek biçimlerde aranır.
    /// What: The size and the style in the setting are dropped; a font not installed is not taken.
    /// Why: With a wrong name the texts are drawn with a random font.
    /// How: A single font is given and its name is looked for in the forms a setting may have.
    #[test]
    fn the_name_is_found_in_the_setting() {
        let fonts = fonts();
        for text in [
            "Deneme Sans",
            "Deneme Sans 11",
            "Deneme Sans Bold Italic 10.5",
            "Deneme Sans, 11",
        ] {
            assert_eq!(family(text, &fonts).as_deref(), Some("Deneme Sans"));
        }
        assert_eq!(family("Olmayan Yazı 11", &fonts), None);
        assert_eq!(family("", &fonts), None);
    }

    /// Neyi: Yarı kalın kesimi olmayan yazı tipi yarı kalın yazıda da kendisi kalır.
    /// Niçin: Ubuntu'da başlıklar ve düğmeler tırnaklı, bambaşka bir yazı tipiyle çiziliyordu.
    /// Nasıl: Yalnız olağan kesim verilir; işlevden sonra yarı kalın kesim aranır.
    /// What: A font without a semibold face stays itself in semibold text too.
    /// Why: On Ubuntu titles and buttons were drawn with a wholly different font with serifs.
    /// How: Only the usual face is given; after the function a semibold face is looked for.
    #[test]
    fn a_font_without_semibold_keeps_itself() {
        let mut fonts = fonts();
        give_semibold(&mut fonts, "Deneme Sans");
        give_semibold(&mut fonts, "Deneme Sans");
        let weights: Vec<_> = fonts.faces().map(|face| face.weight).collect();
        assert_eq!(weights.len(), 2);
        assert!(weights.contains(&Weight::SEMIBOLD));
    }
}
