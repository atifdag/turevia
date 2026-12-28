//! Düğme türleri ve renkleri.

use crate::{Color, Colors};

/// Fare üstündeyken zeminin yazı rengine yaklaşma oranı.
pub const HOVER: f32 = 0.08;
/// Basılıyken zeminin yazı rengine yaklaşma oranı.
pub const PRESS: f32 = 0.16;

/// Düğmenin türü.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonKind {
    /// Ekrandaki asıl iş; bir ekranda bir tane bulunur.
    Primary,
    /// Çerçeveli ikinci iş.
    #[default]
    Secondary,
    /// Çerçevesiz, “Vazgeç” gibi.
    Quiet,
    /// Silme gibi geri dönüşü zor iş.
    Danger,
}

/// Düğmenin renkleri.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonColors {
    /// Yazı ve simge.
    pub text: Color,
    /// Zemin; yoksa arkası görünür.
    pub ground: Option<Color>,
    /// Çerçeve.
    pub border: Option<Color>,
}

impl ButtonKind {
    /// Bütün türler.
    pub const ALL: [Self; 4] = [Self::Primary, Self::Secondary, Self::Quiet, Self::Danger];

    /// Değişmeyen kısa adı.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Quiet => "quiet",
            Self::Danger => "danger",
        }
    }

    /// Olağan hâlindeki renkleri.
    #[must_use]
    pub const fn colors(self, colors: &Colors) -> ButtonColors {
        let (text, ground, border) = match self {
            Self::Primary => (colors.on_accent, Some(colors.accent), None),
            Self::Secondary => (colors.text, Some(colors.surface), Some(colors.control)),
            Self::Quiet => (colors.text, None, None),
            Self::Danger => (colors.on_danger, Some(colors.danger), None),
        };
        ButtonColors {
            text,
            ground,
            border,
        }
    }
}
