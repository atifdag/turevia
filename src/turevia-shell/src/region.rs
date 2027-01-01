use turevia_messages::Words;

use crate::Shortcut;

/// Uygulama çerçevesinin bölgeleri. Kimlikleri bütün platformlarda aynıdır ve değişmez.\
/// The regions of the app frame. Their identities are the same on every platform and never change.
///
/// ```
/// use turevia_shell::Region;
///
/// assert_eq!(Region::Details.id(), "details");
/// assert_eq!(Region::from_id("details"), Some(Region::Details));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Region {
    /// Üst çubuk: ad, komut araması ve düğmeler.\
    /// The title bar: the name, the command search and the buttons.
    TitleBar,
    /// Gezinme paneli: gidilecek yerler, başta.\
    /// The navigation pane: the places to go to, at the start.
    Navigation,
    /// Çalışma alanı: sayfa.\
    /// The workspace: the page.
    Workspace,
    /// Ayrıntı paneli: seçili kaydın bilgileri, sonda.\
    /// The details pane: the information of the chosen record, at the end.
    Details,
    /// Alt panel: yapılan işin sonucu, çalışma alanının altında.\
    /// The bottom pane: the result of the work done, below the workspace.
    Bottom,
    /// Durum çubuğu: kısa bilgiler, en altta.\
    /// The status bar: short information, at the very bottom.
    StatusBar,
}

impl Region {
    /// Bütün bölgeler, okunma sırasıyla.\
    /// All regions, in reading order.
    pub const ALL: [Self; 6] = [
        Self::TitleBar,
        Self::Navigation,
        Self::Workspace,
        Self::Bottom,
        Self::Details,
        Self::StatusBar,
    ];

    /// Gösterilip gizlenen, inceltilen ve boyutlanan bölgeler.\
    /// The regions that are shown, hidden, shrunk and resized.
    pub const PANES: [Self; 3] = [Self::Navigation, Self::Details, Self::Bottom];

    /// Değişmeyen kimliği.\
    /// Its identity, which never changes.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::TitleBar => "title-bar",
            Self::Navigation => "navigation",
            Self::Workspace => "workspace",
            Self::Details => "details",
            Self::Bottom => "bottom",
            Self::StatusBar => "status-bar",
        }
    }

    /// Kimliğinden bulur.\
    /// Finds it from its identity.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|region| region.id() == id)
    }

    /// Paneli gösterip gizleyen kısayol; öteki bölgelerin kısayolu yoktur.\
    /// The shortcut that shows and hides the pane; the other regions have none.
    #[must_use]
    pub const fn shortcut(self) -> Option<Shortcut> {
        match self {
            Self::Navigation => Some(Shortcut::command("b")),
            Self::Details => Some(Shortcut::command("b").alt()),
            Self::Bottom => Some(Shortcut::command("j")),
            _ => None,
        }
    }

    /// Ekranda ve ekran okuyucuda geçen adı.\
    /// Its name on the screen and for the screen reader.
    #[must_use]
    pub const fn name(self, words: &Words) -> &'static str {
        match self {
            Self::TitleBar => words.title_bar,
            Self::Navigation => words.navigation_pane,
            Self::Workspace => words.workspace,
            Self::Details => words.details_pane,
            Self::Bottom => words.bottom_pane,
            Self::StatusBar => words.status_bar,
        }
    }

    /// Paneli gösteren veya gizleyen düğmenin adı; `shown` panelin göründüğünü söyler.\
    /// The name of the button that shows or hides the pane; `shown` tells that the pane is seen.
    #[must_use]
    pub const fn toggle_name(self, words: &Words, shown: bool) -> &'static str {
        match (self, shown) {
            (Self::Navigation, false) => words.show_navigation,
            (Self::Navigation, true) => words.hide_navigation,
            (Self::Details, false) => words.show_details,
            (Self::Details, true) => words.hide_details,
            (Self::Bottom, false) => words.show_bottom,
            (Self::Bottom, true) => words.hide_bottom,
            _ => self.name(words),
        }
    }

    /// Paneli inceltip genişleten düğmenin adı; `thin` panelin ince olduğunu söyler.\
    /// The name of the button that shrinks and widens the pane; `thin` tells that it is thin.
    #[must_use]
    pub const fn shrink_name(self, words: &Words, thin: bool) -> &'static str {
        match (self, thin) {
            (Self::Navigation, false) => words.shrink_navigation,
            (Self::Navigation, true) => words.widen_navigation,
            (Self::Details, false) => words.shrink_details,
            (Self::Details, true) => words.widen_details,
            (Self::Bottom, false) => words.shrink_bottom,
            (Self::Bottom, true) => words.widen_bottom,
            _ => self.name(words),
        }
    }
}
