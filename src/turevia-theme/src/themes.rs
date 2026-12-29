//! Hazır temaların renk değerleri.
//! The color values of the ready themes.

use crate::{Color, Colors, Theme};

impl Theme {
    /// Hazır temalar, seçim listesindeki sırayla.
    /// The ready themes, in their order in the selection list.
    pub const ALL: [Self; 5] = [
        Self::TUREVIA,
        Self::SPRING,
        Self::SUMMER,
        Self::AUTUMN,
        Self::WINTER,
    ];

    /// Çivit mavisi; seçilmemişse kullanılan tema.
    /// Indigo blue; the theme used when none was chosen.
    pub const TUREVIA: Self = Self {
        id: "turevia",
        font: Some("Turevia Sans"),
        light: Colors {
            background: Color::hex("#EDF0F8"),
            surface: Color::hex("#FFFFFF"),
            field: Color::hex("#F2F4FA"),
            selected: Color::hex("#E0E7FF"),
            line: Color::hex("#DEE1EA"),
            text: Color::hex("#23262F"),
            muted: Color::hex("#636672"),
            control: Color::hex("#828692"),
            accent: Color::hex("#495CC9"),
            on_accent: Color::hex("#FFFFFF"),
            success: Color::hex("#027634"),
            warning: Color::hex("#915B02"),
            info: Color::hex("#0269B5"),
            danger: Color::hex("#C22827"),
            on_danger: Color::hex("#FFFFFF"),
        },
        dark: Colors {
            background: Color::hex("#0D1019"),
            surface: Color::hex("#181B26"),
            field: Color::hex("#242732"),
            selected: Color::hex("#2B355C"),
            line: Color::hex("#30343F"),
            text: Color::hex("#EDF1FE"),
            muted: Color::hex("#9DA1AE"),
            control: Color::hex("#6F727E"),
            accent: Color::hex("#859CFF"),
            on_accent: Color::hex("#101117"),
            success: Color::hex("#54B66E"),
            warning: Color::hex("#D7943C"),
            info: Color::hex("#4EA6FB"),
            danger: Color::hex("#FF796D"),
            on_danger: Color::hex("#1A0505"),
        },
    };

    /// Bahar: yaprak yeşili.
    /// Spring: leaf green.
    pub const SPRING: Self = Self {
        id: "spring",
        font: Some("Turevia Sans"),
        light: Colors {
            background: Color::hex("#ECF2EC"),
            surface: Color::hex("#FFFFFF"),
            field: Color::hex("#F2F6F2"),
            selected: Color::hex("#D9EFD8"),
            line: Color::hex("#DDE3DD"),
            text: Color::hex("#222822"),
            muted: Color::hex("#626A62"),
            control: Color::hex("#808980"),
            accent: Color::hex("#27762F"),
            on_accent: Color::hex("#FFFFFF"),
            success: Color::hex("#057836"),
            warning: Color::hex("#915B02"),
            info: Color::hex("#006AB7"),
            danger: Color::hex("#C42A28"),
            on_danger: Color::hex("#FFFFFF"),
        },
        dark: Colors {
            background: Color::hex("#0C120C"),
            surface: Color::hex("#171E17"),
            field: Color::hex("#222A22"),
            selected: Color::hex("#234024"),
            line: Color::hex("#2F372E"),
            text: Color::hex("#ECF5EC"),
            muted: Color::hex("#9EA79E"),
            control: Color::hex("#6D756D"),
            accent: Color::hex("#6AB76D"),
            on_accent: Color::hex("#0F130F"),
            success: Color::hex("#56B870"),
            warning: Color::hex("#DA973F"),
            info: Color::hex("#51A9FD"),
            danger: Color::hex("#FE7E72"),
            on_danger: Color::hex("#1A0505"),
        },
    };

    /// Yaz: deniz mavisi.
    /// Summer: sea blue.
    pub const SUMMER: Self = Self {
        id: "summer",
        font: Some("Turevia Serif"),
        light: Colors {
            background: Color::hex("#E9F2F6"),
            surface: Color::hex("#FFFFFF"),
            field: Color::hex("#F0F5F9"),
            selected: Color::hex("#CEEDFE"),
            line: Color::hex("#DAE3E7"),
            text: Color::hex("#1E282D"),
            muted: Color::hex("#5D696F"),
            control: Color::hex("#7C888F"),
            accent: Color::hex("#066F95"),
            on_accent: Color::hex("#FFFFFF"),
            success: Color::hex("#027634"),
            warning: Color::hex("#915B02"),
            info: Color::hex("#0269B5"),
            danger: Color::hex("#C42A28"),
            on_danger: Color::hex("#FFFFFF"),
        },
        dark: Colors {
            background: Color::hex("#081217"),
            surface: Color::hex("#121D23"),
            field: Color::hex("#1E2A30"),
            selected: Color::hex("#0B3D53"),
            line: Color::hex("#2A363D"),
            text: Color::hex("#E7F4FB"),
            muted: Color::hex("#98A5AC"),
            control: Color::hex("#69757B"),
            accent: Color::hex("#1AAFE9"),
            on_accent: Color::hex("#0D1316"),
            success: Color::hex("#55B76F"),
            warning: Color::hex("#D9953D"),
            info: Color::hex("#50A8FC"),
            danger: Color::hex("#FF7B70"),
            on_danger: Color::hex("#1A0505"),
        },
    };

    /// Güz: toprak kahvesi.
    /// Autumn: earth brown.
    pub const AUTUMN: Self = Self {
        id: "autumn",
        font: Some("Turevia Serif"),
        light: Colors {
            background: Color::hex("#F6EEE9"),
            surface: Color::hex("#FFFFFF"),
            field: Color::hex("#F9F3F0"),
            selected: Color::hex("#F6E4D8"),
            line: Color::hex("#E7E0DA"),
            text: Color::hex("#2D241F"),
            muted: Color::hex("#6F645D"),
            control: Color::hex("#8F847C"),
            accent: Color::hex("#8D5A35"),
            on_accent: Color::hex("#FFFFFF"),
            success: Color::hex("#027634"),
            warning: Color::hex("#8F5B05"),
            info: Color::hex("#0269B5"),
            danger: Color::hex("#C22827"),
            on_danger: Color::hex("#FFFFFF"),
        },
        dark: Colors {
            background: Color::hex("#170E09"),
            surface: Color::hex("#231913"),
            field: Color::hex("#30251E"),
            selected: Color::hex("#483325"),
            line: Color::hex("#3C322B"),
            text: Color::hex("#FBEFE8"),
            muted: Color::hex("#ACA099"),
            control: Color::hex("#7C716A"),
            accent: Color::hex("#CE9670"),
            on_accent: Color::hex("#16100D"),
            success: Color::hex("#54B66E"),
            warning: Color::hex("#D7943C"),
            info: Color::hex("#4EA6FB"),
            danger: Color::hex("#FF796D"),
            on_danger: Color::hex("#1A0505"),
        },
    };

    /// Kış: buz grisi.
    /// Winter: ice gray.
    pub const WINTER: Self = Self {
        id: "winter",
        font: Some("Turevia Sans"),
        light: Colors {
            background: Color::hex("#ECF1F5"),
            surface: Color::hex("#FFFFFF"),
            field: Color::hex("#F1F5F8"),
            selected: Color::hex("#E1E9EF"),
            line: Color::hex("#DDE2E6"),
            text: Color::hex("#21272C"),
            muted: Color::hex("#60686D"),
            control: Color::hex("#80878D"),
            accent: Color::hex("#526A7C"),
            on_accent: Color::hex("#FFFFFF"),
            success: Color::hex("#027634"),
            warning: Color::hex("#915B02"),
            info: Color::hex("#0269B5"),
            danger: Color::hex("#C42A28"),
            on_danger: Color::hex("#FFFFFF"),
        },
        dark: Colors {
            background: Color::hex("#0B1116"),
            surface: Color::hex("#161D22"),
            field: Color::hex("#21292E"),
            selected: Color::hex("#303940"),
            line: Color::hex("#2E353B"),
            text: Color::hex("#EBF3F9"),
            muted: Color::hex("#9CA4AA"),
            control: Color::hex("#6C747A"),
            accent: Color::hex("#8DA7BA"),
            on_accent: Color::hex("#0E1215"),
            success: Color::hex("#54B66E"),
            warning: Color::hex("#D9953D"),
            info: Color::hex("#50A8FC"),
            danger: Color::hex("#FF7B70"),
            on_danger: Color::hex("#1A0505"),
        },
    };
}
