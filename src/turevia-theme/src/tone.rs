use crate::{Color, Colors, Icon};

/// Bildirimin, uyarının ve rozetin türü.\
/// The kind of a notice, an alert and a badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tone {
    /// Özel anlamı olmayan; taslak ve kullanılmayan gibi.\
    /// Without a special meaning, such as a draft or something not in use.
    #[default]
    Plain,
    /// Bilgi.\
    /// Information.
    Info,
    /// Başarı.\
    /// Success.
    Success,
    /// Uyarı.\
    /// Warning.
    Warning,
    /// Hata.\
    /// Error.
    Danger,
}

impl Tone {
    /// Bütün türler.\
    /// All kinds.
    pub const ALL: [Self; 5] = [
        Self::Plain,
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Danger,
    ];

    /// Değişmeyen kısa adı.\
    /// Its short name, which never changes.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }

    /// Türü renkten başka belli eden simge.\
    /// The icon that tells the kind apart by more than color.
    #[must_use]
    pub const fn icon(self) -> Option<Icon> {
        match self {
            Self::Plain => None,
            Self::Info => Some(Icon::Info),
            Self::Success => Some(Icon::Success),
            Self::Warning => Some(Icon::Warning),
            Self::Danger => Some(Icon::Error),
        }
    }

    /// Simgenin ve dolu zeminin rengi. Dolu zeminin üstündeki yazı `surface` rengindedir.\
    /// The color of the icon and of a filled ground. The text on a filled ground has the color
    /// `surface`.
    #[must_use]
    pub const fn color(self, colors: &Colors) -> Color {
        match self {
            Self::Plain => colors.muted,
            Self::Info => colors.info,
            Self::Success => colors.success,
            Self::Warning => colors.warning,
            Self::Danger => colors.danger,
        }
    }
}
