//! Uygulamanın çerçevesi: üst çubuk, gezinme menüsü, sayfa ve durum çubuğu.
//! The frame of the app: the top bar, the navigation menu, the page and the status bar.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::widget::{container, space};
use iced::{Border, Element, Length, Padding};
use turevia_messages::Words;
use turevia_shell::{Command, NavItem, NavWidth, Navigation, Shortcut, places};
use turevia_theme::{BAR_TINT, Color, Icon, size};

use crate::app_layout::{Areas, NAV};
use crate::bar::{Bar, ROUND, Tool, nothing};
use crate::button::Button;
use crate::dialog::{Dialog, front};
use crate::local::{Local, Once, Wish};
use crate::menu::MenuButton;
use crate::nav::{Nav, Step, neighbor, reveal, row_id};
use crate::palette::{Finder, Seek};
use crate::part::Part;
use crate::ui::{Ui, paint};
use crate::watch::Watch;
use crate::window::{Grips, OnWork, SYSTEM_FRAME, WindowWork};
use turevia_validation::Input;

type OnGo<'a, Message> = Box<dyn Fn(String) -> Message + 'a>;

/// Sayfanın kimliği; “İçeriğe geç” buraya gider.
/// The identity of the page; “Skip to content” goes here.
const PAGE: &str = "turevia-page";

/// Uygulamanın çerçevesi: üstte çubuk, başta gezinme menüsü, ortada sayfa, altta durum çubuğu.
/// The frame of the app: a bar on top, the navigation menu at the start, the page in the middle
/// and the status bar at the bottom.
///
/// Dar pencerede menü, çubuktaki düğmeyle sayfanın üstünde açılır. Ctrl+B menüyü değiştirir, Ctrl+K
/// komut aramasını açar; macOS'te Ctrl yerine Cmd basılır.
/// In a narrow window the menu opens over the page with the button in the bar. Ctrl+B changes the
/// menu and Ctrl+K opens the command search; on macOS Cmd is pressed instead of Ctrl.
///
/// ```
/// use turevia_desktop::{AppFrame, Ui};
/// use turevia_shell::NavItem;
/// use turevia_theme::Icon;
///
/// #[derive(Clone)]
/// enum Message {
///     Go(String),
/// }
///
/// fn view<'a>(ui: &Ui, current: &str) -> iced::Element<'a, Message> {
///     let items = vec![NavItem::new("home", "Pano"), NavItem::new("orders", "Siparişler")];
///     let icon = |id: &str| if id == "home" { Icon::Home } else { Icon::File };
///     AppFrame::new(ui, "Uygulama", items, current, icon, Message::Go, ui.text("Sayfa")).into()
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
    width: NavWidth,
    on_width: Option<Box<dyn Fn(NavWidth) -> Message + 'a>>,
    window: Option<(bool, OnWork<'a, Message>)>,
    dialogs: Once<Vec<Option<Dialog<'a, Message>>>>,
    glass: bool,
    fixed: bool,
    page: Once<Element<'a, Message>>,
}

impl<'a, Message: Clone + 'a> AppFrame<'a, Message> {
    /// Menüsü, bulunulan yeri ve sayfasıyla çerçeve. `icon` üst düzeydeki satırın simgesini verir,
    /// `on_go` gidilen yerin kısa adını alır.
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
            width: NavWidth::Wide,
            on_width: None,
            window: None,
            dialogs: Once::new(Vec::new()),
            glass: false,
            fixed: false,
            page: Once::new(page.into()),
        }
    }

    /// Adın önünde duran 32 birimlik logo.
    /// The logo of 32 units in front of the name.
    #[must_use]
    pub fn logo(mut self, logo: impl Into<Element<'a, Message>>) -> Self {
        self.logo = Once::new(Some(logo.into()));
        self
    }

    /// Menünün en altında duran yerler, örneğin Ayarlar.
    /// The places at the very bottom of the menu, for example Settings.
    #[must_use]
    pub fn pinned(mut self, pinned: Vec<NavItem>) -> Self {
        self.pinned = pinned;
        self
    }

    /// Aramada çıkan başka işler; `on_command` seçilenin kısa adını alır. Menüdeki yerler
    /// kendiliğinden bulunur.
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

    /// Üst çubuğun sonuna bir düğme veya menü ekler.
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
    /// uygulamanın hangi kayıtlarla çalıştığını seçtirir. Yeri yetmezse menünün yalnız simgesi kalır;
    /// adı ipucunda ve ekran okuyucuda okunur. Simgesi olmayan menü daralmaz.
    /// The choice menu beside the name, before the search: it lets the user choose which records
    /// the app works with, such as an organization, a branch or a workspace. If its room is too
    /// small only the icon of the menu is left; its name is read in the tooltip and by the screen
    /// reader. A menu without an icon does not shrink.
    #[must_use]
    pub fn switcher(mut self, menu: MenuButton<Message>) -> Self {
        self.switcher = Once::new(Some(menu));
        self
    }

    /// Durum çubuğunun içi; son öğe çubuğun sonunda durur.
    /// The inside of the status bar; the last item stands at the end of the bar.
    #[must_use]
    pub fn status(mut self, status: Vec<Element<'a, Message>>) -> Self {
        self.status = Once::new(status);
        self
    }

    /// Menünün saklanan hâli; değişince `on_width` yenisini verir. Kullanılmazsa çerçeve hâlini
    /// kendi tutar.
    /// The kept state of the menu; `on_width` gives the new one when it changes. If this is not
    /// used the frame keeps the state by itself.
    #[must_use]
    pub fn nav_width(
        mut self,
        width: NavWidth,
        on_width: impl Fn(NavWidth) -> Message + 'a,
    ) -> Self {
        self.width = width;
        self.on_width = Some(Box::new(on_width));
        self
    }

    /// Pencerenin başlığını çerçeve çizer: üst çubuktan taşınır, kenarından boyutlanır.
    /// `maximized`, pencere ekranı kaplıyorsa doğrudur. Pencere [`window_settings`] ile açılır.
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
    /// daha verilen pencere öncekinin üstünde açılır; kapalı pencere için de `None` verilir.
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

    /// Pencerenin arkası bulanık görünür; değeri [`glass`](crate::glass) verir.
    /// What is behind the window looks blurred; [`glass`](crate::glass) gives the value.
    #[must_use]
    pub fn glass(mut self, glass: bool) -> Self {
        self.glass = glass;
        self
    }

    /// Sayfa bütün alanı kaplar ve kaydırılmaz; kendi içinde kayan içerik içindir.
    /// The page fills the whole area and does not scroll; it is for content that scrolls inside
    /// itself.
    #[must_use]
    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    fn all_commands(&self) -> Vec<Command> {
        let mut all = places(&self.items);
        all.extend(places(&self.pinned));
        all.extend(self.commands.iter().cloned());
        all
    }

    fn width(&self, state: &State) -> NavWidth {
        if self.on_width.is_some() {
            self.width
        } else {
            state.width
        }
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
            let all = self.all_commands();
            state
                .finder
                .view(ui, &all, Event::Seek, Event::Finder(false))
        });
        let page = ui.with_shortcuts(
            front(page, found),
            [
                (Shortcut::command("b"), Event::Menu),
                (Shortcut::command("k"), Event::Finder(true)),
            ],
        );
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
        let width = self.width(state);
        let drawer = state.narrow && state.drawer;
        let slim = width == NavWidth::Slim && !state.narrow;
        let skip = Button::new(ui, words.skip_to_page).on_press(Event::Skip);
        let skip = Watch::new(state.skip.clone(), skip, Event::Skipping);

        let shown = if state.narrow {
            drawer
        } else {
            width != NavWidth::Hidden
        };
        let menu = Button::only_icon(ui, Icon::Menu, words.menu).ink(Color::WHITE);
        let menu = menu.corners(ROUND).expanded(shown).on_press(Event::Menu);
        let tools = self.tools.take().into_iter();
        let bar = Bar {
            name: self.name.clone(),
            logo: self.logo.take().map(|logo| logo.map(Event::Own)),
            narrow: state.narrow,
            lead: Some(menu.id(state.menu.clone()).into()),
            switcher: self.switcher.take().map(|menu| menu.map(Event::Own)),
            middle: Some(self.finder(state.narrow)),
            tools: tools.map(|tool| tool.map(Event::Own)).collect(),
            window: self.window.as_ref().map(|(covers, _)| *covers),
        };

        let navigation = self.synced(state);
        let clear = self.glass && !drawer;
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
            slim,
        };
        let nav = self.side(nav.draw().map(Event::Nav), drawer);
        let areas = Areas {
            parts: [
                skip.into(),
                bar.draw(ui, Event::Work),
                nav,
                self.page(state.narrow),
                self.foot(),
            ],
            nav: match width {
                NavWidth::Wide => NAV[0],
                NavWidth::Slim => NAV[1],
                NavWidth::Hidden => 0.0,
            },
            drawer: state.drawer,
            narrow: state.narrow,
            skipping: state.skipping,
            rtl: ui.rtl(),
            on_narrow: Event::Narrow,
            moved: (state.shown != self.current).then_some(Event::Nothing),
            on_close: Event::Shade,
        };
        Element::new(areas)
    }

    /// Bulunulan yer uygulamada değiştiyse onun bölümlerini açar, ötekileri kapatır.
    /// Opens the sections of the current place and closes the others if it changed in the app.
    fn synced(&self, state: &State) -> Navigation {
        let mut navigation = state.navigation.clone();
        if state.shown != self.current {
            navigation.show(&self.items, &self.current);
        }
        navigation
    }

    /// Komut aramasını açan düğme.
    /// The button that opens the command search.
    fn finder(&self, narrow: bool) -> Element<'a, Event<Message>> {
        let (ui, words) = (&self.ui, Words::of(&self.ui.locale));
        let label = words.search_commands;
        if narrow {
            let button = Button::only_icon(ui, Icon::Search, label).ink(Color::WHITE);
            let button = button.corners(ROUND).on_press(Event::Finder(true));
            return button.into();
        }
        let white = iced::Color::WHITE;
        let key = Shortcut::command("k").label(cfg!(target_os = "macos"));
        let key = ui.text(key).size(size::SMALL_TEXT).color(white);
        let key = container(key).padding([2.0, size::GAP]).style(move |_| {
            container::background(iced::Color::BLACK.scale_alpha(0.15)).border(Border {
                color: white.scale_alpha(0.2),
                width: 1.0,
                radius: size::CONTROL_RADIUS.into(),
            })
        });
        let words = ui.row(vec![
            ui.painted_icon(Icon::Search, white),
            ui.filling(ui.text(label).color(white)),
            key.into(),
        ]);
        let face = container(words).padding([0.0, size::GAP * 1.5]);
        let face = face.center_y(size::BUTTON).style(move |_| {
            container::background(white.scale_alpha(BAR_TINT)).border(Border {
                color: white.scale_alpha(0.2),
                width: 1.0,
                radius: ROUND.into(),
            })
        });
        let button = Button::new(ui, label).face(face.into()).wide();
        let button = button.ink(Color::WHITE).corners(ROUND);
        let button = container(button.on_press(Event::Finder(true))).max_width(512);
        container(button).center_x(Length::Fill).into()
    }

    /// Menünün zemini ve sayfaya bakan kenarı.
    /// The ground of the menu and its edge toward the page.
    fn side(&self, nav: Element<'a, Event<Message>>, drawer: bool) -> Element<'a, Event<Message>> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        // Cam üstünde menünün kendi zemini yoktur, pencerenin camı görünür. Sayfanın üstünde açılan
        // menü opaktır.
        // On glass the menu has no ground of its own and the glass of the window is seen. The menu
        // that opens over the page is opaque.
        let cover = if self.glass && !drawer { 0.0 } else { 1.0 };
        let ground = colors.surface.mix(colors.accent, 0.04);
        let ground = paint(ground).scale_alpha(cover);
        let shade = if ui.dark { 0.3 } else { 0.12 };
        let side = if ui.rtl() { -4.0 } else { 4.0 };
        let edge = container(space().width(1).height(Length::Fill));
        let edge = edge.style(move |_| container::background(paint(colors.line)));
        let nav = container(nav).width(Length::Fill).height(Length::Fill);
        let row = ui.row(vec![nav.into(), edge.into()]).spacing(0).tall();
        container(row)
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .style(move |_| {
                container::background(ground).shadow(iced::Shadow {
                    color: iced::Color::BLACK.scale_alpha(shade),
                    offset: iced::Vector::new(side, 0.0),
                    blur_radius: 10.0,
                })
            })
            .into()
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
            let page = container(page).width(Length::Fill).padding(edge);
            let area = ui.bare_scroll(page).width(Length::Fill);
            let area = Part::new(Role::ScrollView, name.clone(), area.height(Length::Fill));
            area.scrolls(ui).ring_within(ui.colors().accent).into()
        };
        // Başka sayfaya geçince kaydırma ve sayfanın kendi tuttuğu durum baştan başlar.
        // On going to another page the scrolling and the state kept by the page begin anew.
        let own = Id::from(format!("page-{}", self.current));
        let page: Element<'a, Event<Message>> = Watch::new(own, page, |_| Event::Nothing).into();
        Part::new(Role::Main, name, page).id(PAGE).into()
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
        Part::new(Role::ContentInfo, String::new(), foot).into()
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
            Event::Narrow(narrow) => {
                state.narrow = narrow;
                state.drawer = false;
            }
            Event::Skipping(on) => state.skipping = on,
            Event::Skip => return Wish::enter(Id::new(PAGE)),
            Event::Menu if state.narrow => {
                state.drawer = !state.drawer;
                return Wish::focus(if state.drawer {
                    state.search_id.clone()
                } else {
                    state.menu.clone()
                });
            }
            Event::Menu => self.widen(state, self.width(state).next(), out),
            Event::Shade => {
                state.drawer = false;
                return Wish::focus(state.menu.clone());
            }
            Event::Finder(open) => {
                state.finder.clear();
                state.seeking = open;
            }
            Event::Seek(seek) => {
                let (chosen, wish) = state.finder.step(seek, &self.all_commands());
                if let Some(id) = chosen {
                    state.seeking = false;
                    state.drawer = false;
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

    fn widen(&self, state: &mut State, width: NavWidth, out: &mut Vec<Message>) {
        state.width = width;
        out.extend(self.on_width.as_ref().map(|on_width| on_width(width)));
    }

    fn navigate(&self, state: &mut State, step: Step, out: &mut Vec<Message>) -> Wish {
        match step {
            Step::Go(id) => {
                out.push((self.on_go)(id));
                if std::mem::take(&mut state.drawer) {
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
                self.widen(state, NavWidth::Wide, out);
                return Wish::focus(state.search_id.clone());
            }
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

struct State {
    menu: Id,
    skip: Id,
    search_id: Id,
    list: Id,
    navigation: Navigation,
    /// Bölümleri açılmış olan yer.
    /// The place whose sections have been opened.
    shown: String,
    search: Input,
    width: NavWidth,
    narrow: bool,
    drawer: bool,
    skipping: bool,
    seeking: bool,
    finder: Finder,
}

#[derive(Debug, Clone)]
enum Event<Message> {
    Nothing,
    Own(Message),
    Narrow(bool),
    /// “İçeriğe geç” düğmesi odağı aldı veya bıraktı.
    /// The “Skip to content” button got or lost the focus.
    Skipping(bool),
    Skip,
    Menu,
    /// Sayfanın üstündeki menü kapandı.
    /// The menu over the page closed.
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
            menu: Id::unique(),
            skip: Id::unique(),
            search_id: Id::unique(),
            list: Id::unique(),
            navigation: Navigation::at(&first.items, &first.current),
            shown: first.current.clone(),
            search: Input::default(),
            width: first.width,
            narrow: false,
            drawer: false,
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
