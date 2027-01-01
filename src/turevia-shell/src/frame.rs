use turevia_messages::Words;

use crate::{Command, Panel, Region};

/// Pencerenin eninin çerçeveye bıraktığı yer.\
/// The room the width of the window leaves to the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Room {
    /// Bütün paneller yan yana sığar.\
    /// All panes fit side by side.
    #[default]
    Wide,
    /// Ayrıntı paneli açıkken gezinme paneli ince durur.\
    /// The navigation pane stays thin while the details pane is open.
    Medium,
    /// Yan paneller çalışma alanının üstünde, birer birer açılır.\
    /// The side panes open over the workspace, one at a time.
    Narrow,
}

impl Room {
    /// Bu enden darsa dardır; 56 rem.\
    /// It is narrow below this width; 56 rem.
    pub const NARROW: f32 = 896.0;

    /// Bu enden darsa ortadır; 70 rem.\
    /// It is medium below this width; 70 rem.
    pub const MEDIUM: f32 = 1120.0;

    /// Pencerenin eninden bulur.\
    /// Finds it from the width of the window.
    #[must_use]
    pub fn of(width: f32) -> Self {
        if width < Self::NARROW {
            Self::Narrow
        } else if width < Self::MEDIUM {
            Self::Medium
        } else {
            Self::Wide
        }
    }
}

/// Bir panelin o andaki görünüşü.\
/// How a pane looks at the moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneLook {
    /// Görünmez.\
    /// Not seen.
    Hidden,
    /// İnce şerit.\
    /// A thin strip.
    Strip,
    /// Kendi boyutunda, çalışma alanının yanında.\
    /// In its own size, beside the workspace.
    Open,
    /// Çalışma alanının üstünde.\
    /// Over the workspace.
    Over,
}

/// Çerçevenin panellerinin ortak kuralları: hangisi görünür, düğmeye ve kısayola basınca ne olur.\
/// The common rules of the panes of the frame: which one is seen, and what a button and a shortcut
/// do.
///
/// Kullanıcının seçimi [`Panel`] içinde kalır; pencere daralınca değişmez, genişleyince geri
/// gelir.\
/// The user's choice stays in the [`Panel`]; it does not change when the window gets narrow and it
/// comes back when the window grows.
///
/// ```
/// use turevia_shell::{FrameLayout, PaneLook, Panel, Region, Room};
///
/// let mut frame = FrameLayout::new(Panel::NAVIGATION, Some(Panel::DETAILS), None);
/// frame.toggle(Region::Details);
/// assert_eq!(frame.look(Region::Details), PaneLook::Hidden);
/// frame.fit(Room::Narrow);
/// frame.toggle(Region::Details);
/// assert_eq!(frame.look(Region::Details), PaneLook::Over);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameLayout {
    room: Room,
    over: Option<Region>,
    navigation: Panel,
    details: Option<Panel>,
    bottom: Option<Panel>,
}

impl FrameLayout {
    /// Geniş penceredeki çerçeve; olmayan panel için `None` verilir.\
    /// The frame in a wide window; `None` is given for a pane that does not exist.
    #[must_use]
    pub const fn new(navigation: Panel, details: Option<Panel>, bottom: Option<Panel>) -> Self {
        Self {
            room: Room::Wide,
            over: None,
            navigation,
            details,
            bottom,
        }
    }

    /// Çalışma alanının üstünde açık duran bölgeyle başlatır.\
    /// Begins with the region that is open over the workspace.
    #[must_use]
    pub const fn with(mut self, room: Room, over: Option<Region>) -> Self {
        self.room = room;
        self.over = over;
        self
    }

    /// Pencerenin eni değişti; üstte açık duran panel kapanır.\
    /// The width of the window changed; the pane open over the workspace closes.
    pub fn fit(&mut self, room: Room) {
        if room != self.room {
            self.room = room;
            self.over = None;
        }
    }

    /// Pencerenin bıraktığı yer.\
    /// The room left by the window.
    #[must_use]
    pub const fn room(&self) -> Room {
        self.room
    }

    /// Çalışma alanının üstünde açık duran panel.\
    /// The pane open over the workspace.
    #[must_use]
    pub const fn over(&self) -> Option<Region> {
        self.over
    }

    /// Bölgenin paneli.\
    /// The panel of the region.
    #[must_use]
    pub const fn panel(&self, region: Region) -> Option<Panel> {
        match region {
            Region::Navigation => Some(self.navigation),
            Region::Details => self.details,
            Region::Bottom => self.bottom,
            _ => None,
        }
    }

    const fn panel_mut(&mut self, region: Region) -> Option<&mut Panel> {
        match region {
            Region::Navigation => Some(&mut self.navigation),
            Region::Details => self.details.as_mut(),
            Region::Bottom => self.bottom.as_mut(),
            _ => None,
        }
    }

    /// Yer yetmediği için ince mi durur?\
    /// Does it stay thin because there is not enough room?
    fn is_squeezed(&self, region: Region) -> bool {
        let details = self.details.is_some_and(|panel| panel.is_open());
        region == Region::Navigation && self.room == Room::Medium && details
    }

    /// Panelin o andaki görünüşü.\
    /// How the pane looks at the moment.
    #[must_use]
    pub fn look(&self, region: Region) -> PaneLook {
        let Some(panel) = self.panel(region) else {
            return PaneLook::Hidden;
        };
        if self.over == Some(region) {
            return PaneLook::Over;
        }
        let aside = region != Region::Bottom;
        if !panel.is_open() || aside && self.room == Room::Narrow {
            PaneLook::Hidden
        } else if panel.is_thin() || self.is_squeezed(region) {
            PaneLook::Strip
        } else {
            PaneLook::Open
        }
    }

    /// Panelin çalışma alanının yanında kapladığı boyut. Gizliyken sıfırdır; yer yetmediği için
    /// üstte genişleyen panelin şeridi yerinde kalır.\
    /// The size the pane takes beside the workspace. It is zero while hidden; the strip of a pane
    /// that widens over the workspace for lack of room stays in place.
    #[must_use]
    pub fn beside(&self, region: Region) -> u32 {
        let panel = self.panel(region);
        panel.map_or(0, |panel| match self.look(region) {
            PaneLook::Open => panel.size(),
            PaneLook::Strip => panel.strip(),
            PaneLook::Over if self.room == Room::Medium => panel.strip(),
            PaneLook::Over | PaneLook::Hidden => 0,
        })
    }

    /// Kenarından tutulur mu?\
    /// Can it be held by its edge?
    #[must_use]
    pub fn is_held(&self, region: Region) -> bool {
        match self.look(region) {
            PaneLook::Open => true,
            PaneLook::Strip => !self.is_squeezed(region),
            PaneLook::Hidden | PaneLook::Over => false,
        }
    }

    /// Paneli gösterir veya gizler. Dar pencerede yan panel çalışma alanının üstünde açılır.\
    /// Shows or hides the pane. In a narrow window a side pane opens over the workspace.
    pub fn toggle(&mut self, region: Region) {
        if self.panel(region).is_none() {
            return;
        }
        if self.over == Some(region) {
            self.over = None;
        } else if self.room == Room::Narrow && region != Region::Bottom {
            self.over = Some(region);
        } else if let Some(panel) = self.panel_mut(region) {
            panel.toggle();
        }
    }

    /// Paneli inceltir veya eski boyutuna genişletir. Yer yetmediği için ince duran panel çalışma
    /// alanının üstünde genişler; üstte duran panel kapanır.\
    /// Shrinks the pane or widens it to its old size. A pane that is thin because there is not
    /// enough room widens over the workspace; a pane that is over it closes.
    pub fn shrink(&mut self, region: Region) {
        if self.over == Some(region) {
            self.over = None;
        } else if self.look(region) == PaneLook::Strip && self.is_squeezed(region) {
            self.over = Some(region);
        } else if let Some(panel) = self.panel_mut(region) {
            panel.set_thin(!panel.is_thin());
        }
    }

    /// Çalışma alanının üstünde duran paneli kapatır.\
    /// Closes the pane that is over the workspace.
    pub const fn uncover(&mut self) {
        self.over = None;
    }

    /// Panelleri gösterip gizleyen, komut aramasında çıkan işler. Olmayan panelin işi yoktur.\
    /// The actions of the command search that show and hide the panes. A pane that does not exist
    /// has none.
    #[must_use]
    pub fn commands(&self, words: &Words) -> Vec<Command> {
        let there = Region::PANES
            .into_iter()
            .filter(|&region| self.panel(region).is_some());
        let command = |region: Region| {
            let shown = self.look(region) != PaneLook::Hidden;
            let command = Command::new(command_id(region), region.toggle_name(words, shown));
            match region.shortcut() {
                Some(shortcut) => command.shortcut(shortcut),
                None => command,
            }
        };
        there.map(command).collect()
    }

    /// Komut aramasında seçilen iş bir panelinse o panelin bölgesi.\
    /// The region of the pane if the action chosen in the command search belongs to one.
    #[must_use]
    pub fn region_of(command: &str) -> Option<Region> {
        let mut panes = Region::PANES.into_iter();
        panes.find(|&region| command_id(region) == command)
    }
}

/// Paneli gösterip gizleyen işin adı; uygulamanın adlarıyla karışmaz.\
/// The name of the action that shows and hides the pane; it does not mix with the names of the app.
fn command_id(region: Region) -> String {
    format!("turevia-pane-{}", region.id())
}

#[cfg(test)]
mod tests {
    use super::*;
    use turevia_locale::Locale;

    fn frame() -> FrameLayout {
        let (details, bottom) = (Some(Panel::DETAILS), Some(Panel::BOTTOM));
        FrameLayout::new(Panel::NAVIGATION, details, bottom)
    }

    /// Üç panel aynı hareketleri tanımalı; biri başka davranırsa kullanıcı her birini ayrı öğrenir.
    /// Her panel inceltilir, genişletilir, gizlenir ve eski hâliyle geri getirilir.
    /// The three panes must know the same moves; if one behaves differently the user has to learn
    /// each of them. Every pane is shrunk, widened, hidden and brought back as it was.
    #[test]
    fn every_pane_follows_the_same_moves() {
        for region in Region::PANES {
            let mut frame = frame();
            assert_eq!(frame.look(region), PaneLook::Open);
            frame.shrink(region);
            assert_eq!(frame.look(region), PaneLook::Strip);
            frame.toggle(region);
            assert_eq!(frame.look(region), PaneLook::Hidden);
            frame.toggle(region);
            assert_eq!(frame.look(region), PaneLook::Strip);
            assert!(frame.is_held(region));
            frame.shrink(region);
            assert_eq!(frame, self::frame());
        }
    }

    /// Pencere daralınca kullanıcının seçimi bozulmamalı. Orta ende gezinme paneli kendiliğinden
    /// incelir ve üstte genişler, dar ende yan paneller birer birer üstte açılır, pencere büyüyünce
    /// ilk hâl geri gelir.
    /// The user's choice must not be spoiled when the window gets narrow. At medium width the
    /// navigation pane gets thin by itself and widens over the workspace, at narrow width the side
    /// panes open over it one at a time, and the first state comes back when the window grows.
    #[test]
    fn a_narrow_window_keeps_the_choice() {
        let mut frame = frame();
        frame.fit(Room::of(1000.0));
        assert_eq!(frame.look(Region::Navigation), PaneLook::Strip);
        assert!(!frame.is_held(Region::Navigation));
        frame.shrink(Region::Navigation);
        assert_eq!(frame.look(Region::Navigation), PaneLook::Over);

        frame.fit(Room::of(800.0));
        assert_eq!(frame.over(), None);
        frame.toggle(Region::Navigation);
        frame.toggle(Region::Details);
        assert_eq!(frame.look(Region::Navigation), PaneLook::Hidden);
        assert_eq!(frame.look(Region::Details), PaneLook::Over);
        assert_eq!(frame.look(Region::Bottom), PaneLook::Open);
        frame.uncover();
        frame.fit(Room::of(1300.0));
        assert_eq!(frame, self::frame());
    }

    /// Komut araması olmayan paneli önermemeli ve seçilen işi doğru panele götürmeli. Ayrıntı
    /// paneli olmayan çerçevenin işleri okunur, adları ve bölgeleri karşılaştırılır.
    /// The command search must not offer a pane that does not exist and must take the chosen action
    /// to the right pane. The actions of a frame without a details pane are read, and their names
    /// and regions are compared.
    #[test]
    fn the_search_offers_only_the_panes_there_are() {
        let hidden = Panel::BOTTOM.closed();
        let frame = FrameLayout::new(Panel::NAVIGATION, None, Some(hidden));
        let words = Words::of(&Locale::ENGLISH);
        let commands = frame.commands(words);
        let labels: Vec<_> = commands.iter().map(|one| one.label.as_str()).collect();
        assert_eq!(labels, ["Hide navigation pane", "Show bottom pane"]);
        let regions = commands.iter().map(|one| FrameLayout::region_of(&one.id));
        let there = [Some(Region::Navigation), Some(Region::Bottom)];
        assert!(regions.eq(there));
        assert_eq!(FrameLayout::region_of("bottom"), None);
    }
}
