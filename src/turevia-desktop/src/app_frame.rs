//! Uygulamanın çerçevesi: üst çubuk, gezinme paneli, çalışma alanı, ayrıntı paneli, alt panel ve
//! durum çubuğu.\
//! The frame of the app: the title bar, the navigation pane, the workspace, the details pane, the
//! bottom pane and the status bar.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::widget::container;
use iced::{Border, Element, Length, Padding};
use turevia_messages::Words;
use turevia_shell::{
    Command, FrameLayout, NavItem, Navigation, PaneLook, Panel, Region, Room, Shortcut, places,
};
use turevia_theme::{Icon, size};

use crate::app_layout::Areas;
use crate::app_panes::{OnPanel, Pane, pane, shrink_button};
use crate::bar::{Bar, ROUND, Tool, Workspace, ink, nothing, tint};
use crate::button::Button;
use crate::dialog::{Dialog, front};
use crate::edge::{Side, edge};
use crate::local::{Local, Once, Wish};
use crate::menu::MenuButton;
use crate::nav::{Nav, Step, neighbor, reveal, row_id};
use crate::palette::{Finder, Seek};
use crate::part::Part;
use crate::shade::shade;
use crate::short::Short;
use crate::ui::{Ui, paint};
use crate::watch::Watch;
use crate::window::{Grips, OnWork, SYSTEM_FRAME, WindowWork};
use turevia_validation::Input;

type OnGo<'a, Message> = Box<dyn Fn(String) -> Message + 'a>;

/// Sayfanın kimliği; “İçeriğe geç” buraya gider.\
/// The identity of the page; “Skip to content” goes here.
const PAGE: &str = "turevia-page";

/// Uygulamanın çerçevesi: üstte çubuk, başta gezinme paneli, ortada çalışma alanı, altta durum
/// çubuğu.\
/// The frame of the app: a bar on top, the navigation pane at the start, the workspace in the middle
/// and the status bar at the bottom.
///
/// Ayrıntı paneli ve alt panel isteğe bağlıdır. Üç panel aynı kurala uyar: üst çubuktaki düğmesi
/// gösterir ve gizler, kendi düğmesi ince şeride indirir ve genişletir, kenarı boyutunu değiştirir.
/// Dar pencerede yan paneller çalışma alanının üstünde açılır. Kısayollar gezinme panelinde Ctrl+B,
/// ayrıntı panelinde Ctrl+Alt+B, alt panelde Ctrl+J, komut aramasında Ctrl+K'dir; macOS'te Ctrl
/// yerine Cmd basılır.\
/// The details pane and the bottom pane are optional. The three panes follow the same rule: the
/// button in the title bar shows and hides the pane, its own button takes it down to a thin strip
/// and widens it, and its edge changes its size. In a narrow window the side panes open over the
/// workspace. The shortcuts are Ctrl+B for the navigation pane, Ctrl+Alt+B for the details pane,
/// Ctrl+J for the bottom pane and Ctrl+K for the command search; on macOS Cmd is pressed instead of
/// Ctrl.
///
/// ```
/// use turevia_desktop::{AppFrame, Ui};
/// use turevia_messages::Words;
/// use turevia_shell::NavItem;
/// use turevia_theme::Icon;
///
/// #[derive(Clone)]
/// enum Message {
///     Go(String),
/// }
///
/// fn view<'a>(ui: &Ui, current: &str) -> iced::Element<'a, Message> {
///     let words = Words::of(&ui.locale);
///     let items = vec![NavItem::new("notes", words.notes), NavItem::new("settings", words.settings)];
///     let icon = |id: &str| if id == "settings" { Icon::Settings } else { Icon::File };
///     let page = ui.text(words.no_notes);
///     AppFrame::new(ui, words.workspace, items, current, icon, Message::Go, page).into()
/// }
/// ```
pub struct AppFrame<'a, Message> {
    ui: Ui,
    name: String,
    logo: Once<Option<Element<'a, Message>>>,
    items: Vec<NavItem>,
    pinned: Vec<NavItem>,
    current: String,
    icon: Box<dyn Fn(&str) -> Icon + 'a>,
    on_go: OnGo<'a, Message>,
    commands: Vec<Command>,
    on_command: Option<OnGo<'a, Message>>,
    switcher: Once<Option<MenuButton<Message>>>,
    tools: Once<Vec<Tool<'a, Message>>>,
    status: Once<Vec<Element<'a, Message>>>,
    navigation: Panel,
    on_navigation: Option<OnPanel<'a, Message>>,
    window: Option<(bool, OnWork<'a, Message>)>,
    dialogs: Once<Vec<Option<Dialog<'a, Message>>>>,
    glass: bool,
    fixed: bool,
    page: Once<Element<'a, Message>>,
    details: Option<Pane<'a, Message>>,
    bottom: Option<Pane<'a, Message>>,
}

impl<'a, Message: Clone + 'a> AppFrame<'a, Message> {
    /// Menüsü, bulunulan yeri ve sayfasıyla çerçeve. `icon` üst düzeydeki satırın simgesini verir,
    /// `on_go` gidilen yerin kısa adını alır.\
    /// A frame with its menu, current place and page. `icon` gives the icon of a top level row and
    /// `on_go` takes the short name of the place gone to.
    pub fn new(
        ui: &Ui,
        name: impl Into<String>,
        items: Vec<NavItem>,
        current: impl Into<String>,
        icon: impl Fn(&str) -> Icon + 'a,
        on_go: impl Fn(String) -> Message + 'a,
        page: impl Into<Element<'a, Message>>,
    ) -> Self {
        Self {
            ui: *ui,
            name: name.into(),
            logo: Once::new(None),
            items,
            pinned: Vec::new(),
            current: current.into(),
            icon: Box::new(icon),
            on_go: Box::new(on_go),
            commands: Vec::new(),
            on_command: None,
            switcher: Once::new(None),
            tools: Once::new(Vec::new()),
            status: Once::new(Vec::new()),
            navigation: Panel::NAVIGATION,
            on_navigation: None,
            window: None,
            dialogs: Once::new(Vec::new()),
            glass: false,
            fixed: false,
            page: Once::new(page.into()),
            details: None,
            bottom: None,
        }
    }

    /// Adın önünde duran logo; 32 birim yüksek olmalıdır, eni daha geniş olabilir.\
    /// The logo in front of the name; it must be 32 units high and can be wider.
    #[must_use]
    pub fn logo(mut self, logo: impl Into<Element<'a, Message>>) -> Self {
        self.logo = Once::new(Some(logo.into()));
        self
    }

    /// Menünün en altında duran yerler, örneğin Ayarlar.\
    /// The places at the very bottom of the menu, for example Settings.
    #[must_use]
    pub fn pinned(mut self, pinned: Vec<NavItem>) -> Self {
        self.pinned = pinned;
        self
    }

    /// Aramada çıkan başka işler; `on_command` seçilenin kısa adını alır. Menüdeki yerler
    /// kendiliğinden bulunur.\
    /// Other actions found by the search; `on_command` takes the short name of the chosen one. The
    /// places in the menu are found by themselves.
    #[must_use]
    pub fn commands(
        mut self,
        commands: Vec<Command>,
        on_command: impl Fn(String) -> Message + 'a,
    ) -> Self {
        self.commands = commands;
        self.on_command = Some(Box::new(on_command));
        self
    }

    /// Üst çubuğun sonuna bir düğme veya menü ekler.\
    /// Adds a button or a menu to the end of the top bar.
    #[must_use]
    pub fn tool(self, tool: impl Into<Tool<'a, Message>>) -> Self {
        let mut tools = self.tools.take();
        tools.push(tool.into());
        Self {
            tools: Once::new(tools),
            ..self
        }
    }

    /// Adın yanında, aramanın önünde duran seçim menüsü: kurum, şube veya çalışma alanı gibi,
    /// uygulamanın hangi kayıtlarla çalıştığını seçtirir. Yeri yetmezse menünün yalnız simgesi
    /// kalır; adı ipucunda ve ekran okuyucuda okunur. Simgesi olmayan menü daralmaz.\
    /// The choice menu beside the name, before the search: it lets the user choose which records
    /// the app works with, such as an organization, a branch or a workspace. If its room is too
    /// small only the icon of the menu is left; its name is read in the tooltip and by the screen
    /// reader. A menu without an icon does not shrink.
    #[must_use]
    pub fn switcher(mut self, menu: MenuButton<Message>) -> Self {
        self.switcher = Once::new(Some(menu));
        self
    }

    /// Durum çubuğunun içi; son öğe çubuğun sonunda durur.\
    /// The inside of the status bar; the last item stands at the end of the bar.
    #[must_use]
    pub fn status(mut self, status: Vec<Element<'a, Message>>) -> Self {
        self.status = Once::new(status);
        self
    }

    /// Gezinme panelinin saklanan boyutu ve hâli; değişince `on_change` yenisini verir.
    /// Kullanılmazsa çerçeve kendi tutar. İlk değer olarak [`Panel::NAVIGATION`] verilir.\
    /// The kept size and state of the navigation pane; `on_change` gives the new one when it
    /// changes. If this is not used the frame keeps it by itself. [`Panel::NAVIGATION`] is given as
    /// the first value.
    #[must_use]
    pub fn navigation(mut self, panel: Panel, on_change: impl Fn(Panel) -> Message + 'a) -> Self {
        self.navigation = panel;
        self.on_navigation = Some(Box::new(on_change));
        self
    }

    /// Pencerenin başlığını çerçeve çizer: üst çubuktan taşınır, kenarından boyutlanır.
    /// `maximized`, pencere ekranı kaplıyorsa doğrudur. Pencere [`window_settings`] ile açılır.\
    /// The frame draws the title bar of the window: it is moved by the top bar and resized by its
    /// edges. `maximized` is true if the window covers the screen. The window is opened with
    /// [`window_settings`].
    ///
    /// [`window_settings`]: crate::window_settings
    #[must_use]
    pub fn window(
        mut self,
        maximized: bool,
        on_window: impl Fn(WindowWork) -> Message + 'a,
    ) -> Self {
        self.window = Some((maximized, Rc::new(on_window)));
        self
    }

    /// Varsa sayfanın üstünde açılan pencere. Açıkken menü ve kısayollar kullanılamaz. Bir kez
    /// daha verilen pencere öncekinin üstünde açılır; kapalı pencere için de `None` verilir.\
    /// The window that opens over the page if there is one. The menu and the shortcuts cannot be
    /// used while it is open. One that is given after another opens over it; `None` is given for a
    /// closed window too.
    #[must_use]
    pub fn dialog(self, dialog: Option<Dialog<'a, Message>>) -> Self {
        let mut dialogs = self.dialogs.take();
        dialogs.push(dialog);
        Self {
            dialogs: Once::new(dialogs),
            ..self
        }
    }

    /// Pencerenin arkası bulanık görünür; değeri [`glass`](crate::glass) verir.\
    /// What is behind the window looks blurred; [`glass`](crate::glass) gives the value.
    #[must_use]
    pub fn glass(mut self, glass: bool) -> Self {
        self.glass = glass;
        self
    }

    /// Sayfa bütün alanı kaplar ve kaydırılmaz; kendi içinde kayan içerik içindir.\
    /// The page fills the whole area and does not scroll; it is for content that scrolls inside
    /// itself.
    #[must_use]
    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    /// Çalışma alanının sonundaki ayrıntı paneli: seçili kaydın bilgileri. Boyutunu ve hâlini
    /// uygulama `on_change` ile tutar; ilk değer olarak [`Panel::DETAILS`] verilir. Düğmesini,
    /// kısayolunu ve adını çerçeve koyar.\
    /// The details pane at the end of the workspace: the information of the chosen record. The app
    /// keeps its size and state through `on_change`; [`Panel::DETAILS`] is given as the first
    /// value. The frame adds its button, its shortcut and its name.
    #[must_use]
    pub fn details(
        mut self,
        panel: Panel,
        on_change: impl Fn(Panel) -> Message + 'a,
        content: impl Into<Element<'a, Message>>,
    ) -> Self {
        self.details = Some(Pane {
            panel,
            on_change: Box::new(on_change),
            content: Once::new(Some(content.into())),
        });
        self
    }

    /// Çalışma alanının altındaki alt panel: yapılan işin sonucu. İlk değer olarak
    /// [`Panel::BOTTOM`] verilir; kullanıcının başlattığı iş bitince paneli uygulama açar.\
    /// The bottom pane below the workspace: the result of the work done. [`Panel::BOTTOM`] is given
    /// as the first value; when work started by the user ends, the app opens the pane.
    #[must_use]
    pub fn bottom(
        mut self,
        panel: Panel,
        on_change: impl Fn(Panel) -> Message + 'a,
        content: impl Into<Element<'a, Message>>,
    ) -> Self {
        self.bottom = Some(Pane {
            panel,
            on_change: Box::new(on_change),
            content: Once::new(Some(content.into())),
        });
        self
    }

    fn all_commands(&self) -> Vec<Command> {
        let mut all = places(&self.items);
        all.extend(places(&self.pinned));
        all.extend(self.commands.iter().cloned());
        all
    }

    /// Aramada çıkan işler: yerler, uygulamanın işleri ve panelleri gösterip gizleyenler.\
    /// The actions found by the search: the places, the actions of the app and those that show and
    /// hide the panes.
    fn found_commands(&self, state: &State) -> Vec<Command> {
        let mut all = self.all_commands();
        all.extend(self.frame(state).commands(Words::of(&self.ui.locale)));
        all
    }

    /// Panellerin o andaki hâli.\
    /// The state of the panes at the moment.
    fn frame(&self, state: &State) -> FrameLayout {
        let navigation = if self.on_navigation.is_some() {
            self.navigation
        } else {
            state.navigation_panel
        };
        let details = self.details.as_ref().map(|pane| pane.panel);
        let bottom = self.bottom.as_ref().map(|pane| pane.panel);
        FrameLayout::new(navigation, details, bottom).with(state.room, state.over)
    }

    /// Paneli değişen bölgeyi uygulamaya bildirir.\
    /// Tells the app the region whose panel has changed.
    fn set_panel(&self, state: &mut State, region: Region, panel: Panel, out: &mut Vec<Message>) {
        let on_change = match region {
            Region::Navigation => {
                state.navigation_panel = panel;
                self.on_navigation.as_ref()
            }
            Region::Details => self.details.as_ref().map(|pane| &pane.on_change),
            Region::Bottom => self.bottom.as_ref().map(|pane| &pane.on_change),
            _ => None,
        };
        out.extend(on_change.map(|on_change| on_change(panel)));
    }

    /// Panellerin yeni hâlini alır.\
    /// Takes the new state of the panes.
    fn settle(&self, state: &mut State, frame: &FrameLayout, out: &mut Vec<Message>) {
        let before = self.frame(state);
        (state.room, state.over) = (frame.room(), frame.over());
        for region in Region::PANES {
            if let Some(panel) = frame.panel(region)
                && before.panel(region) != Some(panel)
            {
                self.set_panel(state, region, panel, out);
            }
        }
    }

    fn toggle(&self, state: &mut State, region: Region, out: &mut Vec<Message>) -> Wish {
        let mut frame = self.frame(state);
        let before = frame.over();
        frame.toggle(region);
        self.settle(state, &frame, out);
        match (before, frame.over()) {
            (_, Some(Region::Navigation)) => Wish::focus(state.search_id.clone()),
            (_, Some(region)) => Wish::focus(state.shrinks[order(region)].clone()),
            (Some(region), None) => Wish::focus(state.toggles[order(region)].clone()),
            (None, None) => Wish::NONE,
        }
    }

    fn shrink(&self, state: &mut State, region: Region, out: &mut Vec<Message>) -> Wish {
        let mut frame = self.frame(state);
        frame.shrink(region);
        self.settle(state, &frame, out);
        let ids = if frame.look(region) == PaneLook::Hidden {
            &state.toggles
        } else {
            &state.shrinks
        };
        Wish::focus(ids[order(region)].clone())
    }

    fn view(&self, state: &State) -> Element<'a, Event<Message>> {
        let ui = &self.ui;
        let shown = self.areas(state);
        let mut page = ui.ground(self.glass, shown);
        for dialog in self.dialogs.take() {
            let open = dialog.map(|dialog| dialog.opened().map(Event::Own));
            page = front(page, open);
        }
        let found = state.seeking.then(|| {
            let all = self.found_commands(state);
            state
                .finder
                .view(ui, &all, Event::Seek, Event::Finder(false))
        });
        let frame = self.frame(state);
        let panes = Region::PANES.into_iter();
        let panes = panes.filter(|&region| frame.panel(region).is_some());
        let mut shortcuts: Vec<_> = panes
            .filter_map(|region| Some((region.shortcut()?, Event::Toggle(region))))
            .collect();
        shortcuts.push((Shortcut::command("k"), Event::Finder(true)));
        let page = ui.with_shortcuts(front(page, found), shortcuts);
        match &self.window {
            Some((maximized, _)) => Element::new(Grips {
                content: page,
                edges: !maximized && !SYSTEM_FRAME,
                on_work: Box::new(Event::Work),
            }),
            None => page,
        }
    }

    fn areas(&self, state: &State) -> Element<'a, Event<Message>> {
        let (ui, words) = (&self.ui, Words::of(&self.ui.locale));
        let frame = self.frame(state);
        let narrow = frame.room() == Room::Narrow;
        let skip = Button::new(ui, words.skip_to_page).on_press(Event::Skip);
        let skip = Watch::new(state.skip.clone(), skip, Event::Skipping);

        let tools = self.tools.take().into_iter();
        let shown = [Region::Bottom, Region::Details].into_iter();
        let shown = shown.filter(|&region| frame.panel(region).is_some());
        let workspace = Workspace::default();
        let bar = Bar {
            workspace: Rc::clone(&workspace),
            name: self.name.clone(),
            logo: self.logo.take().map(|logo| logo.map(Event::Own)),
            narrow,
            lead: Some(self.switch(state, &frame, Region::Navigation)),
            switcher: self.switcher.take().map(|menu| menu.map(Event::Own)),
            middle: Some(self.finder()),
            panes: shown.map(|one| self.switch(state, &frame, one)).collect(),
            tools: tools.map(|tool| tool.map(Event::Own)).collect(),
            window: self.window.as_ref().map(|(covers, _)| *covers),
        };
        let bar = Part::new(Role::Banner, words.title_bar, bar.draw(ui, Event::Work));

        let navigation = self.synced(state);
        let look = frame.look(Region::Navigation);
        let clear = self.glass && look != PaneLook::Over;
        let nav = Nav {
            ui: ui.on_glass(clear),
            items: &self.items,
            pinned: &self.pinned,
            current: &self.current,
            icon: &*self.icon,
            navigation: &navigation,
            search: &state.search,
            search_id: state.search_id.clone(),
            list: state.list.clone(),
            look,
            shrink_id: state.shrinks[order(Region::Navigation)].clone(),
        };
        let nav = self.side(nav.draw().map(Event::Nav), look == PaneLook::Over);
        let edge = |region: Region, side: Side| match frame.panel(region) {
            Some(panel) => edge(ui, side, region.name(words), panel, move |panel| {
                Event::Panel(region, panel)
            }),
            None => nothing(),
        };
        let own = |region: Region, own: &Option<Pane<'a, Message>>| {
            let Some(own) = own else { return nothing() };
            let look = frame.look(region);
            let id = state.shrinks[order(region)].clone();
            let shrink = shrink_button(ui, region, look, id, Event::Shrink(region));
            let content = own
                .content
                .take()
                .map_or_else(nothing, |own| own.map(Event::Own));
            pane(ui, region, look, shrink, content)
        };
        let areas = Areas {
            parts: [
                skip.into(),
                bar.mark(Region::TitleBar.id()).into(),
                nav,
                edge(Region::Navigation, Side::Start),
                self.page(narrow),
                edge(Region::Bottom, Side::Below),
                own(Region::Bottom, &self.bottom),
                edge(Region::Details, Side::End),
                own(Region::Details, &self.details),
                self.foot(),
            ],
            frame,
            workspace,
            gap: size::GAP,
            still: ui.still,
            skipping: state.skipping,
            rtl: ui.rtl(),
            mark: paint(ui.colors().accent),
            on_room: Event::Room,
            on_panel: Event::Panel,
            on_lost: Event::Lost,
            moved: (state.shown != self.current).then_some(Event::Nothing),
            on_close: Event::Shade,
        };
        Element::new(areas)
    }

    /// Üst çubukta paneli gösteren ve gizleyen düğme.\
    /// The button in the title bar that shows and hides the pane.
    fn switch(
        &self,
        state: &State,
        frame: &FrameLayout,
        region: Region,
    ) -> Element<'a, Event<Message>> {
        let (ui, words) = (&self.ui, Words::of(&self.ui.locale));
        let shown = frame.look(region) != PaneLook::Hidden;
        let icon = match region {
            Region::Bottom => Icon::PanelBottom,
            Region::Details => Icon::PanelEnd,
            _ => Icon::PanelStart,
        };
        let name = region.toggle_name(words, shown);
        let button = Button::only_icon(ui, icon, name)
            .ink(ink(ui))
            .corners(ROUND);
        let button = match region.shortcut() {
            Some(key) => button.tip(format!("{name} ({})", key.label(cfg!(target_os = "macos")))),
            None => button,
        };
        let button = button
            .expanded(shown)
            .held(shown && region != Region::Navigation);
        let button = button.id(state.toggles[order(region)].clone());
        button.on_press(Event::Toggle(region)).into()
    }

    /// Bulunulan yer uygulamada değiştiyse onun bölümlerini açar, ötekileri kapatır.\
    /// Opens the sections of the current place and closes the others if it changed in the app.
    fn synced(&self, state: &State) -> Navigation {
        let mut navigation = state.navigation.clone();
        if state.shown != self.current {
            navigation.show(&self.items, &self.current);
        }
        navigation
    }

    /// Komut aramasını açan düğme; geniş hâli ve yalnız simgesi.\
    /// The button that opens the command search; its wide form and only its icon.
    fn finder(&self) -> [Element<'a, Event<Message>>; 2] {
        let (ui, words) = (&self.ui, Words::of(&self.ui.locale));
        let label = words.search_commands;
        let short = Button::only_icon(ui, Icon::Search, label).ink(ink(ui));
        let short = short.corners(ROUND).on_press(Event::Finder(true));
        let (white, back, line) = (paint(ink(ui)), tint(ui), tint(ui).scale_alpha(2.0));
        let key = Shortcut::command("k").label(cfg!(target_os = "macos"));
        let key = ui.text(key).size(size::SMALL_TEXT).color(white);
        let key = container(key).padding([2.0, size::GAP]).style(move |_| {
            container::background(back).border(Border {
                color: line,
                width: 1.0,
                radius: size::CONTROL_RADIUS.into(),
            })
        });
        let words = ui.row(vec![
            ui.painted_icon(Icon::Search, white),
            ui.filling(Short::new(ui, label.to_owned()).ink(white)),
            key.into(),
        ]);
        let face = container(words).padding([0.0, size::GAP * 1.5]);
        let face = face.center_y(size::BUTTON).style(move |_| {
            container::background(back).border(Border {
                color: line,
                width: 1.0,
                radius: ROUND.into(),
            })
        });
        let button = Button::new(ui, label).face(face.into()).wide();
        let button = button.ink(ink(ui)).corners(ROUND);
        [button.on_press(Event::Finder(true)).into(), short.into()]
    }

    /// Gezinme paneli.\
    /// The navigation pane.
    fn side(&self, nav: Element<'a, Event<Message>>, drawer: bool) -> Element<'a, Event<Message>> {
        let colors = *self.ui.colors();
        let cover = if self.glass && !drawer { 0.82 } else { 1.0 };
        let ground = paint(self.ui.theme.navigation(self.ui.dark)).scale_alpha(cover);
        let alpha = if self.ui.dark { 0.22 } else { 0.08 };
        let nav = container(nav)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(size::GAP / 2.0 + 1.0)
            .clip(true)
            .style(move |_| {
                container::background(ground)
                    .border(Border {
                        color: paint(colors.line),
                        width: 1.0,
                        radius: size::PANEL_RADIUS.into(),
                    })
                    .shadow(shade(alpha, iced::Vector::new(0.0, 2.0), size::GAP))
            });
        let name = Region::Navigation.name(Words::of(&self.ui.locale));
        let nav = Part::new(Role::Navigation, name, nav);
        nav.mark(Region::Navigation.id()).into()
    }

    fn page(&self, narrow: bool) -> Element<'a, Event<Message>> {
        let ui = &self.ui;
        let mut all = self.all_commands().into_iter();
        let here = all.find(|place| place.id == self.current);
        let name = here.map_or_else(|| self.name.clone(), |place| place.label);
        let page = self.page.take().map(Event::Own);
        let page: Element<'a, Event<Message>> = if self.fixed {
            let page = container(page);
            page.width(Length::Fill).height(Length::Fill).into()
        } else {
            let edge = size::GAP * if narrow { 2.0 } else { 3.0 };
            // Kaydırma çubuğu yuvarlak köşelere taşmasın diye alan üstten ve alttan içeride durur.
            // The area is set in at the top and the bottom so that the scroll bar does not run over
            // the round corners.
            let page = container(page).width(Length::Fill);
            let page = page.padding([edge - size::GAP, edge]);
            let area = ui.bare_scroll(page).width(Length::Fill);
            let area = Part::new(Role::ScrollView, name.clone(), area.height(Length::Fill));
            let area = area.scrolls(ui).ring_within(ui.colors().accent);
            container(area).padding([size::GAP, 0.0]).into()
        };
        // Başka sayfaya geçince kaydırma ve sayfanın kendi tuttuğu durum baştan başlar.
        // On going to another page the scrolling and the state kept by the page begin anew.
        let own = Id::from(format!("page-{}", self.current));
        let page: Element<'a, Event<Message>> = Watch::new(own, page, |_| Event::Nothing).into();
        let colors = *ui.colors();
        let page = container(page)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(1)
            .clip(true)
            .style(move |_| {
                container::background(paint(colors.surface)).border(Border {
                    color: paint(colors.line),
                    width: 1.0,
                    radius: size::PANEL_RADIUS.into(),
                })
            });
        let main = Part::new(Role::Main, name, page).id(PAGE);
        main.mark(Region::Workspace.id()).into()
    }

    fn foot(&self) -> Element<'a, Event<Message>> {
        let (ui, items) = (&self.ui, self.status.take());
        if items.is_empty() {
            return nothing();
        }
        // Cam üstünde durum çubuğu da pencerenin camında durur.
        // On glass the status bar stands on the glass of the window too.
        let cover = if self.glass { 0.0 } else { 1.0 };
        let ground = paint(ui.colors().background).scale_alpha(cover);
        let items = items.into_iter().map(|item| item.map(Event::Own));
        let row = ui.row(items.collect()).apart().spacing(size::GAP * 2.0);
        let row = container(row).width(Length::Fill).center_y(Length::Shrink);
        let row = row.padding(Padding::from([size::GAP, size::GAP * 2.0]));
        let row = row.style(move |_| container::background(ground));
        let foot = ui.column(vec![ui.separator(), row.into()]).spacing(0);
        let name = Words::of(&ui.locale).status_bar;
        let foot = Part::new(Role::ContentInfo, name, foot);
        foot.mark(Region::StatusBar.id()).into()
    }

    fn update(&self, state: &mut State, event: Event<Message>, out: &mut Vec<Message>) -> Wish {
        let moved = state.shown != self.current;
        state.navigation = self.synced(state);
        state.shown.clone_from(&self.current);
        let mut wish = self.work(state, event, out);
        if moved && wish.show.is_none() {
            wish.show = reveal(&state.navigation, &self.items, &self.current, &state.list).show;
        }
        wish
    }

    fn work(&self, state: &mut State, event: Event<Message>, out: &mut Vec<Message>) -> Wish {
        match event {
            Event::Nothing => {}
            Event::Own(message) => out.push(message),
            Event::Room(room) => {
                let mut frame = self.frame(state);
                frame.fit(room);
                self.settle(state, &frame, out);
            }
            Event::Panel(region, panel) => self.set_panel(state, region, panel, out),
            Event::Toggle(region) => return self.toggle(state, region, out),
            Event::Shrink(region) => return self.shrink(state, region, out),
            Event::Lost(region) => return Wish::focus(state.toggles[order(region)].clone()),
            Event::Skipping(on) => state.skipping = on,
            Event::Skip => return Wish::enter(Id::new(PAGE)),
            Event::Shade => {
                if let Some(region) = state.over {
                    return self.toggle(state, region, out);
                }
            }
            Event::Finder(open) => {
                state.finder.clear();
                state.seeking = open;
            }
            Event::Seek(seek) => {
                let (chosen, wish) = state.finder.step(seek, &self.found_commands(state));
                if let Some(id) = chosen {
                    state.seeking = false;
                    if let Some(region) = FrameLayout::region_of(&id) {
                        return self.toggle(state, region, out);
                    }
                    state.over = None;
                    let own = self.commands.iter().any(|command| command.id == id);
                    let run = self.on_command.as_ref().filter(|_| own);
                    out.push(run.unwrap_or(&self.on_go)(id));
                }
                return wish;
            }
            Event::Work(work) => {
                if let Some((_, on_work)) = &self.window {
                    out.push(on_work(work));
                }
            }
            Event::Nav(step) => return self.navigate(state, step, out),
        }
        Wish::NONE
    }

    fn navigate(&self, state: &mut State, step: Step, out: &mut Vec<Message>) -> Wish {
        match step {
            Step::Go(id) => {
                out.push((self.on_go)(id));
                if state.over.take().is_some() {
                    return Wish::enter(Id::new(PAGE));
                }
            }
            // Arama sürerken bütün bölümler açıktır.
            // All sections are open while searching.
            Step::Turn(id) => state.navigation.toggle(&id),
            Step::Search(input) => {
                state.navigation.search(input.text.clone());
                state.search = input;
            }
            Step::Widen => {
                let _ = self.shrink(state, Region::Navigation, out);
                return Wish::focus(state.search_id.clone());
            }
            Step::Shrink => return self.shrink(state, Region::Navigation, out),
            Step::Walk(from, key) => {
                let (items, pinned) = (&self.items, &self.pinned);
                let to = neighbor(&state.navigation, items, pinned, from.as_deref(), key);
                return Wish::seen(match to {
                    Some(id) => row_id(&id),
                    None => state.search_id.clone(),
                });
            }
        }
        Wish::NONE
    }
}

/// Panelin `Region::PANES` içindeki sırası.\
/// The order of the pane in `Region::PANES`.
fn order(region: Region) -> usize {
    let at = Region::PANES.iter().position(|&one| one == region);
    at.unwrap_or_default()
}

struct State {
    /// Panelleri gösterip gizleyen ve inceltip genişleten düğmeler.\
    /// The buttons that show and hide the panes and that shrink and widen them.
    toggles: [Id; 3],
    shrinks: [Id; 3],
    skip: Id,
    search_id: Id,
    list: Id,
    navigation: Navigation,
    /// Bölümleri açılmış olan yer.\
    /// The place whose sections have been opened.
    shown: String,
    search: Input,
    navigation_panel: Panel,
    room: Room,
    /// Çalışma alanının üstünde açık duran panel.\
    /// The pane open over the workspace.
    over: Option<Region>,
    skipping: bool,
    seeking: bool,
    finder: Finder,
}

#[derive(Debug, Clone)]
enum Event<Message> {
    Nothing,
    Own(Message),
    Room(Room),
    Panel(Region, Panel),
    Toggle(Region),
    Shrink(Region),
    /// Bölge, içinde odak varken gizlendi.\
    /// The region was hidden while the focus was in it.
    Lost(Region),
    /// “İçeriğe geç” düğmesi odağı aldı veya bıraktı.\
    /// The “Skip to content” button got or lost the focus.
    Skipping(bool),
    Skip,
    /// Sayfanın üstündeki panel kapandı.\
    /// The pane over the page closed.
    Shade,
    Nav(Step),
    Finder(bool),
    Seek(Seek),
    Work(WindowWork),
}

impl<'a, Message: Clone + 'a> From<AppFrame<'a, Message>> for Element<'a, Message> {
    fn from(own: AppFrame<'a, Message>) -> Self {
        let own = Rc::new(own);
        let first = Rc::clone(&own);
        let start = move || State {
            toggles: std::array::from_fn(|_| Id::unique()),
            shrinks: std::array::from_fn(|_| Id::unique()),
            skip: Id::unique(),
            search_id: Id::unique(),
            list: Id::unique(),
            navigation: Navigation::at(&first.items, &first.current),
            shown: first.current.clone(),
            search: Input::default(),
            navigation_panel: first.navigation,
            room: Room::Wide,
            over: None,
            skipping: false,
            seeking: false,
            finder: Finder::new(),
        };
        let shown = Rc::clone(&own);
        let view = move |state: &State| shown.view(state);
        let update =
            move |state: &mut State, event, out: &mut Vec<Message>| own.update(state, event, out);
        Local::new(None, start, view, update).into()
    }
}
