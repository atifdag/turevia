//! Düğme türleri ve renkleri.\
//! The kinds of buttons and their colors.

use crate::{Color, Colors};

/// Fare üstündeyken zeminin yazı rengine yaklaşma oranı.\
/// How far the ground moves towards the text color while the mouse is over it.
pub const HOVER: f32 = 0.08;
/// Basılıyken zeminin yazı rengine yaklaşma oranı.\
/// How far the ground moves towards the text color while pressed.
pub const PRESS: f32 = 0.16;

/// Düğmenin türü.\
/// The kind of the button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonKind {
    /// Ekrandaki asıl iş; bir ekranda bir tane bulunur.\
    /// The main action on the screen; a screen has one of these.
    Primary,
    /// Çerçeveli ikinci iş.\
    /// A secondary action with a border.
    #[default]
    Secondary,
    /// Çerçevesiz, “Vazgeç” gibi.\
    /// Without a border, such as “Cancel”.
    Quiet,
    /// Silme gibi geri dönüşü zor iş.\
    /// An action that is hard to undo, such as deleting.
    Danger,
}

/// Düğmenin renkleri.\
/// The colors of a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonColors {
    /// Yazı ve simge.\
    /// Text and icon.
    pub text: Color,
    /// Zemin; yoksa arkası görünür.\
    /// Ground; if there is none, what is behind shows through.
    pub ground: Option<Color>,
    /// Çerçeve.\
    /// Border.
    pub border: Option<Color>,
}

impl ButtonKind {
    /// Bütün türler.\
    /// All kinds.
    pub const ALL: [Self; 4] = [Self::Primary, Self::Secondary, Self::Quiet, Self::Danger];

    /// Değişmeyen kısa adı.\
    /// Its short name, which never changes.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Quiet => "quiet",
            Self::Danger => "danger",
        }
    }

    /// Olağan hâlindeki renkleri.\
    /// Its colors in the normal state.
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
