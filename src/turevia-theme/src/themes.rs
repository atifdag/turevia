//! Hazır temaların renk değerleri.
//! The color values of the ready themes.

use crate::{Color, Colors, Theme};

/// Çiçek ve filiz.
/// A flower and a sprout.
const SPRING: [&str; 2] = [
    "M12 10a2 2 0 1 1 0 4 2 2 0 0 1 0-4zM10.3 9.1A3.4 3.4 0 1 1 13.7 9.1M14.2 9.5A3.4 3.4 0 1 1 15.2 12.7M15 13.3A3.4 3.4 0 1 1 12.3 15.3M11.7 15.3A3.4 3.4 0 1 1 9 13.3M8.8 12.7A3.4 3.4 0 1 1 9.8 9.5",
    "M12 21V11M12 15c0-4-3-6-7-6 0 4 3 6 7 6zM12 11c0-4 3-6 7-6 0 4-3 6-7 6z",
];

/// Güneş ve yelkenli.
/// A sun and a sailing boat.
const SUMMER: [&str; 2] = [
    "M12 8a4 4 0 1 1 0 8 4 4 0 0 1 0-8zM12 5.5V2.5M16.6 7.4L18.7 5.3M18.5 12h3M16.6 16.6L18.7 18.7M12 18.5v3M7.4 16.6L5.3 18.7M5.5 12h-3M7.4 7.4L5.3 5.3",
    "M4 17h16l-2.5 3.5h-11zM12 17V3.5l6.5 10.5H12M9.5 8L5 14h4.5z",
];

/// Yaprak ve meşe palamudu.
/// A leaf and an acorn.
const AUTUMN: [&str; 2] = [
    "M5.5 18.5C3.5 9.5 10 3.5 20.5 3.5c0 10.5-6 17-15 15zM3 21L14.5 9.5M9 15v-5M9 15h5M12.5 11.5V8M12.5 11.5H16",
    "M6 10c0-3 3-4.5 6-4.5s6 1.5 6 4.5zM7 10c0 5 2 8.5 5 10.5 3-2 5-5.5 5-10.5M12 5.5V3",
];

/// Kar tanesi ve çam.
/// A snowflake and a pine tree.
const WINTER: [&str; 2] = [
    "M12 2v20M9.3 3.7L12 6l2.7-2.3M3.3 7l17.4 10M17.8 5.5L17.2 9l3.3 1.2M20.5 13.8L17.2 15l.6 3.5M14.7 20.3L12 18l-2.7 2.3M20.7 7L3.3 17M6.2 18.5L6.8 15l-3.3-1.2M3.5 10.2L6.8 9l-.6-3.5",
    "M12 3l4.5 6H14l4.5 6H15l3 4H6l3-4H5.5L10 9H7.5zM12 19v2.5",
];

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
        motifs: &[],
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
        motifs: &SPRING,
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
        motifs: &SUMMER,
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
        motifs: &AUTUMN,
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
        motifs: &WINTER,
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
