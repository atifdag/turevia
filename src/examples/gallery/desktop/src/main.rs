//! Örnek uygulamanın masaüstü sürümü.
//! The desktop version of the example app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod charts;
mod customers;
mod documents;
mod export;
mod feedback;
mod frame;
mod history;
mod large;
mod outside;
mod pages;
mod prices;
mod rules;
mod sample;
mod screens;
mod steps;

use gallery_common::{Choices, GalleryTexts, overview};
use iced::window::{self, Id};
use iced::{Element, Event, Subscription, Task, event, system, theme};
use turevia::data::Board;
use turevia::desktop::{self, FileStore, Reader, Settings, Ui, WindowWork};
use turevia::fonts;
use turevia::shell::{Crash, Panel, Store};
use turevia::validation::{Fault, Kind};
use turevia_api::keep_report;

use crate::customers::Customers;
use crate::documents::Documents;
use crate::feedback::Feedback;
use crate::frame::Frame;
use crate::large::LargeList;
use crate::outside::Outside;
use crate::pages::Page;
use crate::prices::Prices;
use crate::sample::Sample;
use crate::screens::Screens;

fn main() -> iced::Result {
    let mut app = iced::daemon(App::open, App::guarded, App::view)
        .title(|app: &App, _| app.texts().title.to_owned())
        .theme(|app: &App, _| app.ui().iced())
        // Camın görünmesi için zemini ekranın kendisi boyar.
        // The screen paints its own ground so that the glass can be seen.
        .style(|_, theme| theme::Style {
            background_color: iced::Color::TRANSPARENT,
            text_color: theme.palette().text,
        })
        .scale_factor(|app: &App, _| app.scale())
        .subscription(App::listen);
    for family in fonts::ALL {
        app = app.font(family.regular).font(family.semibold);
    }
    app.run()
}

struct App {
    /// Tercihlerin, düzenlerin ve yarım kalan formun saklandığı yer; çizim denemelerinde yoktur.
    /// The place where preferences, layouts and the unfinished form are kept; there is none in the
    /// drawing tests.
    store: Option<FileStore>,
    crashed: Option<Fault>,
    reader: Reader,
    choices: Choices,
    /// Seçili kurumun sırası.
    /// The place of the chosen organization.
    org: usize,
    settings: Option<Settings>,
    system_dark: Option<bool>,
    glass: bool,
    busy: bool,
    count: i64,
    window: Option<Id>,
    maximized: bool,
    navigation: Panel,
    page: Page,
    /// Sayfanın açık sekmesi.
    /// The open tab of the page.
    tab: usize,
    frame: Frame,
    outside: Outside,
    sample: Sample,
    feedback: Feedback,
    documents: Documents,
    customers: Customers,
    prices: Prices,
    large: LargeList,
    changes: history::Changes,
    rules: rules::OrgRules,
    steps: steps::Steps,
    board: Board,
    screens: Screens,
}

#[derive(Debug, Clone)]
enum Message {
    Reopen,
    Opened(Id),
    Returned(Id),
    Left(Id),
    Org(usize),
    Read(Settings),
    Glass(bool),
    System(theme::Mode),
    Reader,
    Tab(bool),
    Choose(Box<Choices>),
    Press,
    Wait,
    Sample(sample::Event),
    Feedback(feedback::Event),
    Documents(documents::Event),
    Customers(customers::Event),
    Prices(prices::Event),
    Large(large::Event),
    Changes(history::Event),
    Rules(rules::Event),
    Steps(steps::Event),
    Board(Board),
    Screens(screens::Event),
    Frame(frame::Event),
    Outside(outside::Event),
    Go(Page),
    Part(usize),
    Navigation(Panel),
    Window(WindowWork),
    Resized(Id),
    Maximized(bool),
    Closed,
}

impl App {
    fn new() -> Self {
        let choices = Choices::read("", desktop::system_locale());
        Self {
            store: None,
            crashed: None,
            reader: Reader::default(),
            window: None,
            maximized: false,
            navigation: Panel::NAVIGATION,
            page: Page::Overview,
            tab: 0,
            frame: Frame::default(),
            outside: Outside::new(choices.locale),
            sample: Sample::new(choices.locale),
            feedback: Feedback::default(),
            documents: Documents::new(&choices.locale),
            customers: Customers::new(&choices.locale),
            prices: Prices::new(&choices.locale),
            large: LargeList::new(),
            changes: history::Changes::new(),
            rules: rules::OrgRules::new(&choices.locale),
            steps: steps::Steps::new(choices.locale),
            board: overview(),
            screens: Screens::new(&choices.locale),
            org: 0,
            choices,
            settings: None,
            system_dark: None,
            glass: false,
            busy: false,
            count: 0,
        }
    }

    /// Pencere gizli açılır; ekran okuyucuya bağlanınca gösterilir.
    /// The window opens hidden; it is shown once connected to the screen reader.
    fn open() -> (Self, Task<Message>) {
        let (_, open) = window::open(desktop::window_settings());
        let system = system::theme().map(Message::System);
        let mut app = Self::new();
        app.restore(FileStore::new("turevia-gallery"));
        let large = app.large.load(&app.choices.locale).map(Message::Large);
        let changes = app.changes.load(&app.choices.locale);
        let changes = changes.map(Message::Changes);
        (
            app,
            Task::batch([open.map(Message::Opened), system, large, changes]),
        )
    }

    /// Önceki açılışta saklananları geri yükler.
    /// Loads back what was kept the last time.
    fn restore(&mut self, store: FileStore) {
        let choices = self.choices.kept(&store);
        let _ = self.update(Message::Choose(Box::new(choices)));
        self.customers.open(&store);
        self.sample.open(&store);
        if let Some(layout) = store.read("navigation") {
            self.navigation.set_layout(&layout);
        }
        if let Some(layout) = store.read("board") {
            self.board.set_layout(&layout);
        }
        self.store = Some(store);
    }

    /// Beklenmeyen hatada uygulama kapanmaz; hata saklanır, sayfada kodu görünür. Gerçek uygulama
    /// bekleyen hataları sunucuya gönderir.
    /// The app does not close on an unexpected error; the error is kept and its code is seen on the
    /// page. A real app sends the waiting errors to the server.
    fn guarded(&mut self, message: Message) -> Task<Message> {
        if matches!(message, Message::Reopen) {
            self.crashed = None;
            return Task::none();
        }
        Crash::catch(|| self.update(message)).unwrap_or_else(|crash| {
            let fault = Fault::new(Kind::Unexpected);
            self.crashed = Some(match &self.store {
                Some(store) => fault.code(keep_report(store, "gallery desktop", &crash)),
                None => fault,
            });
            Task::none()
        })
    }

    /// Cümle varsa bildirimle söyler.
    /// Tells the sentence with a notice if there is one.
    fn say(&mut self, said: Option<&'static str>) -> Task<Message> {
        let Some(text) = said else {
            return Task::none();
        };
        let say = feedback::Event::Say(text.to_owned());
        let work = self.feedback.update(say, &self.choices.locale);
        work.map(Message::Feedback)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Reopen => {}
            Message::Opened(id) => {
                self.window = Some(id);
                return self
                    .reader
                    .attach(id)
                    .chain(ask(id))
                    .chain(window::set_mode(id, window::Mode::Windowed));
            }
            Message::Returned(id) => return ask(id),
            // Arkada kalan pencerenin camı tazelenmezse düz renge döner.
            // If the glass of a window left behind is not refreshed it turns into a flat color.
            Message::Left(id) => return desktop::glass(id).map(Message::Glass),
            Message::Org(at) => self.org = at,
            Message::Read(settings) => self.settings = Some(settings),
            Message::Glass(glass) => self.glass = glass,
            Message::System(mode) => self.system_dark = Some(mode == theme::Mode::Dark),
            Message::Tab(back) => return desktop::tab(back),
            Message::Choose(choices) => {
                if let Some(store) = &self.store {
                    choices.keep(&self.choices, store);
                }
                let moved = self.choices.locale.id != choices.locale.id;
                self.choices = *choices;
                self.sample.change_locale(choices.locale);
                self.customers.change_locale(&choices.locale);
                self.prices.change_locale(&choices.locale);
                self.rules.change_locale(&choices.locale);
                self.steps.change_locale(choices.locale);
                self.outside.change_locale(choices.locale);
                self.screens = Screens::new(&choices.locale);
                if moved {
                    return self.large.load(&choices.locale).map(Message::Large);
                }
            }
            Message::Sample(event) => {
                let work = self.sample.update(event);
                if let Some(store) = &self.store {
                    self.sample.keep(store);
                }
                return work.map(Message::Sample);
            }
            Message::Feedback(event) => {
                let work = self.feedback.update(event, &self.choices.locale);
                return work.map(Message::Feedback);
            }
            Message::Documents(event) => {
                let work = self.documents.update(event, &self.choices.locale);
                return work.map(Message::Documents);
            }
            Message::Customers(event) => {
                let work = self.customers.update(event, &self.choices.locale);
                if let Some(store) = &self.store {
                    self.customers.keep(store);
                }
                return work.map(Message::Customers);
            }
            Message::Prices(event) => self.prices.update(event, &self.choices.locale),
            Message::Large(event) => {
                let work = self.large.update(event, &self.choices.locale);
                return work.map(Message::Large);
            }
            Message::Changes(event) => {
                let work = self.changes.update(event, &self.choices.locale);
                return work.map(Message::Changes);
            }
            Message::Rules(event) => {
                let (work, said) = self.rules.update(event, &self.choices.locale);
                return Task::batch([work.map(Message::Rules), self.say(said)]);
            }
            Message::Steps(event) => {
                let (work, said) = self.steps.update(event, &self.choices.locale);
                return Task::batch([work.map(Message::Steps), self.say(said)]);
            }
            Message::Board(board) => {
                if let Some(store) = &self.store {
                    store.write("board", Some(&board.layout()));
                }
                self.board = board;
            }
            Message::Screens(event) => {
                let (work, said) = self.screens.update(event, &self.choices.locale);
                let said = said.map_or_else(Task::none, |text| {
                    self.feedback
                        .update(feedback::Event::Say(text), &self.choices.locale)
                });
                return Task::batch([work.map(Message::Screens), said.map(Message::Feedback)]);
            }
            Message::Frame(event) => self.frame.update(event),
            Message::Outside(event) => {
                let (entered, work) = self.outside.update(event);
                if entered {
                    self.page = Page::Overview;
                }
                return work.map(Message::Outside);
            }
            Message::Go(page) => {
                (self.page, self.tab) = (page, 0);
                if page == Page::Splash {
                    return self.outside.start().map(Message::Outside);
                }
            }
            Message::Part(tab) => self.tab = tab,
            Message::Navigation(panel) => {
                if let Some(store) = &self.store {
                    store.write("navigation", Some(&panel.layout()));
                }
                self.navigation = panel;
            }
            Message::Window(work) => {
                return self.window.map_or_else(Task::none, |id| work.run(id));
            }
            Message::Resized(id) => return window::is_maximized(id).map(Message::Maximized),
            Message::Maximized(maximized) => self.maximized = maximized,
            Message::Press => self.count += 1,
            Message::Wait => self.busy = !self.busy,
            Message::Closed => return iced::exit(),
            Message::Reader => {}
        }
        Task::none()
    }

    fn listen(&self) -> Subscription<Message> {
        Subscription::batch([
            desktop::tabs().map(Message::Tab),
            self.reader.requests().map(|()| Message::Reader),
            system::theme_changes().map(Message::System),
            window::close_requests().map(|_| Message::Window(WindowWork::Close)),
            window::close_events().map(|_| Message::Closed),
            event::listen_with(|event, _, id| match event {
                Event::Window(window::Event::Focused) => Some(Message::Returned(id)),
                Event::Window(window::Event::Unfocused) => Some(Message::Left(id)),
                Event::Window(window::Event::Resized(_)) => Some(Message::Resized(id)),
                _ => None,
            }),
        ])
    }

    fn texts(&self) -> &'static GalleryTexts {
        GalleryTexts::of(&self.choices.locale)
    }

    fn scale(&self) -> f32 {
        self.settings.map_or(1.0, |settings| settings.text_scale)
    }

    fn ui(&self) -> Ui {
        let accent = self.settings.and_then(|settings| settings.accent);
        Ui {
            locale: self.choices.locale,
            still: self.settings.is_some_and(|settings| settings.still),
            ..Ui::new(
                self.choices.theme.with_accent(accent),
                self.choices.look.is_dark(self.system_dark),
            )
        }
    }

    fn view(&self, _window: Id) -> Element<'_, Message> {
        let ui = self.ui();
        let screen = match &self.crashed {
            Some(fault) => {
                iced::widget::center(ui.fault(fault, None, Some(Message::Reopen))).into()
            }
            None => self.screen(&ui),
        };
        let page = self.feedback.over(&ui, screen, Message::Feedback);
        self.reader.screen(self.texts().title, self.scale(), page)
    }
}

/// Kullanıcının bilgisayardaki seçimlerini okur.
/// Reads the user's choices on the computer.
fn ask(id: Id) -> Task<Message> {
    Task::batch([
        desktop::settings(id).map(Message::Read),
        desktop::glass(id).map(Message::Glass),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feedback::Open;
    use iced::Length;
    use iced::widget::container;
    use iced_test::Simulator;
    use turevia::theme::size;
    use turevia::theme::{Look, Theme};

    /// Neyi: beklenmeyen hatada açık kalan uygulama. Niçin: kapanan pencere yazılanları götürür ve
    /// kullanıcı ne olduğunu anlamaz. Nasıl: sayfa bilerek durdurulur, hata ekranına bakılır, sonra
    /// yeniden açılır.
    /// What: the app that stays open on an unexpected error. Why: a window that closes takes what was
    /// written with it, and the user does not understand what happened. How: the page is stopped on
    /// purpose, the error screen is looked at, then it is reopened.
    #[test]
    fn the_app_stays_open_on_an_unexpected_error() {
        let mut app = App::new();
        let _ = app.guarded(Message::Feedback(feedback::Event::Crash));
        assert!(app.crashed.is_some());
        let _ = app.guarded(Message::Reopen);
        assert!(app.crashed.is_none());
    }

    /// Sayfanın görüntüsünü `SHOTS` klasörüne yazar; önceki görüntünün yerini alır.
    /// Writes the picture of the page into the `SHOTS` folder, in place of the one before.
    fn draw<M>(name: &str, ui: &Ui, size: (f32, f32), page: Element<'_, M>) {
        let folder = std::env::var("SHOTS").expect("SHOTS klasörü");
        let _ = std::fs::remove_file(format!("{folder}/{name}-wgpu.png"));
        let fonts = fonts::ALL.iter();
        let fonts = fonts.flat_map(|one| [one.regular, one.semibold]);
        let settings = iced::Settings {
            fonts: fonts.map(Into::into).collect(),
            ..iced::Settings::default()
        };
        let mut screen = Simulator::with_size(settings, size, page);
        let shot = screen.snapshot(&ui.iced()).expect("görüntü");
        let _ = shot.matches_image(format!("{folder}/{name}"));
    }

    /// Verilen yere bastıktan sonraki görüntüyü yazar; açılan menülere bakmak içindir.
    /// Writes the picture after a press at the given place; it is for looking at the menus that
    /// open.
    fn draw_pressed<'a, M>(
        name: &str,
        ui: &Ui,
        (width, height): (f32, f32),
        page: impl Fn() -> Element<'a, M>,
        place: (f32, f32),
    ) {
        use iced::advanced::{clipboard, renderer};
        use iced::mouse::{Button, Cursor, Event::*};
        use iced_test::runtime::user_interface::{Cache, UserInterface};
        for family in fonts::ALL {
            let system = iced::advanced::graphics::text::font_system();
            let mut system = system.write().expect("yazı tipleri");
            system.load_font(family.regular.into());
            system.load_font(family.semibold.into());
        }
        let own = <iced::Renderer as renderer::Headless>::new(
            iced::Font::DEFAULT,
            iced::Pixels(size::TEXT),
            None,
        );
        let mut renderer = iced::futures::executor::block_on(own).expect("çizici");
        let (window, place) = (iced::Size::new(width, height), iced::Point::from(place));
        let (theme, mut cache) = (ui.iced(), Cache::default());
        let mut shot = Vec::new();
        for event in [
            Event::Window(window::Event::RedrawRequested(std::time::Instant::now())),
            Event::Mouse(CursorMoved { position: place }),
            Event::Mouse(ButtonPressed(Button::Left)),
            Event::Mouse(ButtonReleased(Button::Left)),
            Event::Window(window::Event::RedrawRequested(std::time::Instant::now())),
            Event::Window(window::Event::RedrawRequested(std::time::Instant::now())),
        ] {
            let mut screen = UserInterface::build(page(), window, cache, &mut renderer);
            let cursor = Cursor::Available(place);
            let _ = screen.update(
                &[event],
                cursor,
                &mut renderer,
                &mut clipboard::Null,
                &mut Vec::new(),
            );
            let style = renderer::Style {
                text_color: iced::Color::BLACK,
            };
            screen.draw(&mut renderer, &theme, &style, cursor);
            // Çizici bazı yazılara bakar, onları tutmaz; görüntü ekran bırakılmadan alınır.
            // The renderer looks at some texts without keeping them; the picture is taken before
            // the screen is let go.
            let (pixels, ground) = (
                iced::Size::new(width as u32, height as u32),
                iced::Color::WHITE,
            );
            shot = renderer::Headless::screenshot(&mut renderer, pixels, 1.0, ground);
            cache = screen.into_cache();
        }
        let mut file = format!("P6 {width} {height} 255\n").into_bytes();
        file.extend(shot.as_chunks::<4>().0.iter().flat_map(|pixel| &pixel[..3]));
        let folder = std::env::var("SHOTS").expect("SHOTS klasörü");
        std::fs::write(format!("{folder}/{name}.ppm"), file).expect("görüntü");
    }

    /// `SHOTS` klasörüne grafikleri yazar; gözle bakmak içindir.
    /// Writes the charts into the `SHOTS` folder, for looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_the_charts() {
        for (name, query, size) in [
            ("charts", "lang=tr&look=light", (900.0, 1300.0)),
            ("charts-ar", "lang=ar&look=dark", (900.0, 1300.0)),
            ("charts-narrow", "lang=en&look=light", (400.0, 2700.0)),
        ] {
            let mut app = App::new();
            app.choices = Choices::read(query, app.choices.locale);
            let ui = app.ui();
            let page = container(charts::view::<Message>(&ui)).padding(size::GAP * 2.0);
            draw(name, &ui, size, ui.ground(false, page));
        }
    }

    /// `SHOTS` klasörüne panoyu yazar; gözle bakmak içindir.
    /// Writes the board into the `SHOTS` folder, for looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_the_board() {
        for (name, query, size, press) in [
            ("board", "lang=tr&look=light", (1000.0, 1000.0), None),
            (
                "board-ar",
                "lang=ar&look=dark",
                (1000.0, 1000.0),
                Some((64.0, 104.0)),
            ),
            ("board-narrow", "lang=en&look=light", (420.0, 1300.0), None),
        ] {
            let mut app = App::new();
            app.choices = Choices::read(query, app.choices.locale);
            let ui = app.ui();
            let page = || {
                let page = charts::board(&ui, &app.board);
                ui.ground(false, container(page).padding(size::GAP * 2.0))
            };
            match press {
                Some(place) => draw_pressed(name, &ui, size, page, place),
                None => draw(name, &ui, size, page()),
            }
        }
    }

    /// `SHOTS` klasörüne fiyat listesini yazar; gözle bakmak içindir.
    /// Writes the price list into the `SHOTS` folder, for looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_the_prices() {
        use turevia::data::SheetWork;

        for (name, query, width, open) in [
            ("prices", "lang=tr&look=light", 1000.0, false),
            ("prices-open", "lang=en&look=light", 1000.0, true),
            ("prices-ar", "lang=ar&look=dark", 1000.0, false),
            ("prices-narrow", "lang=tr&look=light", 420.0, false),
        ] {
            let mut app = App::new();
            app.choices = Choices::read(query, app.choices.locale);
            let ui = app.ui();
            let mut sheet = gallery_common::price_sheet(&ui.locale);
            for (place, typed) in [((0, 1), "45"), ((1, 1), "-"), ((2, 2), "20")] {
                sheet.select(place, &ui.locale);
                sheet.start(Some(typed), &ui.locale);
            }
            sheet.remove(2, &ui.locale);
            sheet.select((0, 0), &ui.locale);
            sheet.extend((0, 1), &ui.locale);
            if open {
                sheet.select((1, 4), &ui.locale);
                sheet.work(SheetWork::Start(None), &ui.locale);
            }
            let sheet = prices::Event::Sheet(Box::new(sheet));
            app.prices.update(sheet, &ui.locale);
            let page = app.prices.view(&ui).map(Message::Prices);
            let page = container(page).padding(size::GAP * 2.0);
            draw(name, &ui, (width, 480.0), ui.ground(false, page));
        }
    }

    /// `SHOTS` klasörüne müşteri tablosunu yazar; gözle bakmak içindir.
    /// Writes the table of customers into the `SHOTS` folder, for looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_the_customers() {
        let (tr, ar) = ("lang=tr&look=light", "lang=ar&look=dark");
        for (name, query, width, shown, press) in [
            ("table", tr, 1000.0, Some(false), None),
            ("table-ar", ar, 1000.0, Some(false), None),
            ("table-narrow", "lang=en&look=light", 420.0, None, None),
            ("customer", tr, 1000.0, Some(true), None),
            (
                "table-columns",
                tr,
                1000.0,
                Some(false),
                Some((764.0, 172.0)),
            ),
            (
                "table-sort-ar",
                ar,
                1000.0,
                Some(false),
                Some((194.0, 172.0)),
            ),
            (
                "table-filter",
                tr,
                1000.0,
                Some(false),
                Some((100.0, 105.0)),
            ),
        ] {
            let mut app = App::new();
            app.choices = Choices::read(query, app.choices.locale);
            let locale = app.choices.locale;
            app.customers = match shown {
                Some(editing) => Customers::shown(&locale, editing),
                None => Customers::new(&locale),
            };
            let ui = app.ui();
            let page = || {
                let page = app.customers.view(&ui).map(Message::Customers);
                let page = container(page).padding(size::GAP * 2.0);
                let page = page.height(Length::Fill).into();
                let dialogs = app.customers.dialogs(&ui, Message::Customers);
                let over = |page, dialog| ui.with_dialog(page, dialog);
                ui.ground(false, dialogs.into_iter().fold(page, over))
            };
            match press {
                Some(place) => draw_pressed(name, &ui, (width, 900.0), page, place),
                None => draw(name, &ui, (width, 900.0), page()),
            }
        }
    }

    /// `SHOTS` klasörüne sunucudan gelen listeyi yazar; gözle bakmak içindir.
    /// Writes the list that comes from a server into the `SHOTS` folder, for looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_the_large_list() {
        let fault = Fault::new(Kind::Temporary);
        for (name, query, fault) in [
            ("large", "lang=tr&look=light", None),
            ("large-fault", "lang=ar&look=dark", Some(fault)),
        ] {
            let mut app = App::new();
            app.choices = Choices::read(query, app.choices.locale);
            app.large = LargeList::shown(&app.choices.locale, fault);
            let ui = app.ui();
            let page = app.large.view(&ui).map(Message::Large);
            let page = container(page).padding(size::GAP * 2.0);
            draw(name, &ui, (1000.0, 760.0), ui.ground(false, page));
        }
    }

    /// `SHOTS` klasörüne değişiklik izini ve kurumun ayarlarını yazar; gözle bakmak içindir.
    /// Writes the record of changes and the settings of the organization into the `SHOTS` folder, for
    /// looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_the_changes_and_the_rules() {
        for (name, query, width) in [
            ("tr", "lang=tr&look=light", 1000.0),
            ("ar", "lang=ar&look=dark", 1000.0),
            ("narrow", "lang=en&look=light", 420.0),
        ] {
            let mut app = App::new();
            app.choices = Choices::read(query, app.choices.locale);
            let locale = app.choices.locale;
            app.changes = history::Changes::shown(&locale);
            app.rules = rules::OrgRules::new(&locale);
            let ui = app.ui();
            let page = app.changes.view(&ui).map(Message::Changes);
            let page = container(page).padding(size::GAP * 2.0);
            let history = format!("history-{name}");
            draw(&history, &ui, (width, 800.0), ui.ground(false, page));
            let _ = app
                .rules
                .update(rules::Event::Limit("invoice.due_days"), &locale);
            let page = app.rules.view(&ui).map(Message::Rules);
            let page = container(page).padding(size::GAP * 2.0);
            let rules = format!("rules-{name}");
            draw(&rules, &ui, (width, 900.0), ui.ground(false, page));
            let back = container("").height(Length::Fill).width(Length::Fill);
            let page = ui.with_dialog(back, app.rules.dialog(&ui, Message::Rules));
            let limit = format!("limit-{name}");
            draw(&limit, &ui, (width, 500.0), ui.ground(false, page));
        }
    }

    /// `SHOTS` klasörüne belge ağacını yazar; gözle bakmak içindir.
    /// Writes the tree of documents into the `SHOTS` folder, for looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_the_documents() {
        for (name, query, width) in [
            ("documents", "lang=tr&look=light", 800.0),
            ("documents-ar", "lang=ar&look=dark", 800.0),
            ("documents-narrow", "lang=en&look=light", 300.0),
        ] {
            let mut app = App::new();
            app.choices = Choices::read(query, app.choices.locale);
            let ui = app.ui();
            let page = container(app.documents.view(&ui)).padding(size::GAP * 2.0);
            draw(name, &ui, (width, 560.0), ui.ground(false, page));
        }
    }

    /// `SHOTS` klasörüne her temanın görüntüsünü yazar; gözle bakmak içindir.
    /// Writes a picture of every theme into the `SHOTS` folder, for looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_every_theme() {
        for (theme, query) in Theme::ALL.into_iter().zip([
            "lang=tr&look=light",
            "lang=tr&look=light",
            "lang=ar&look=dark",
            "lang=en&look=light",
            "lang=ar&look=light",
            "lang=tr&look=dark",
        ]) {
            let mut app = App::new();
            app.choices = Choices::read(query, app.choices.locale);
            app.choices.theme = theme;
            app.page = Page::Parts;
            app.busy = app.choices.look == Look::Dark;
            draw(theme.id, &app.ui(), (1200.0, 800.0), app.view(Id::unique()));
        }
    }

    /// `SHOTS` klasörüne üst çubuktaki kurum menüsünü yazar: açık, dar yerde ve sağdan sola; gözle
    /// bakmak içindir.
    /// Writes the organization menu of the top bar into the `SHOTS` folder: open, in a small room
    /// and right to left; for looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_the_organizations() {
        for (name, query, width, press) in [
            (
                "org-menu",
                "lang=tr&look=light",
                1200.0,
                Some((330.0, 32.0)),
            ),
            ("org-tight", "lang=tr&look=light", 1000.0, None),
            ("org-ar", "lang=ar&look=dark", 1200.0, None),
        ] {
            let mut app = App::new();
            app.choices = Choices::read(query, app.choices.locale);
            let (ui, place) = (app.ui(), press.unwrap_or((4.0, 400.0)));
            draw_pressed(name, &ui, (width, 800.0), || app.view(Id::unique()), place);
        }
    }

    /// `SHOTS` klasörüne sayfaları yazar; gözle bakmak içindir.
    /// Writes the pages into the `SHOTS` folder, for looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_the_pages() {
        let (tr, ar) = ("lang=tr&look=light", "lang=ar&look=dark&theme=winter");
        for (name, query, page, tab, size, press) in [
            ("page-menus", tr, Page::Frame, 0, (1200.0, 800.0), None),
            ("page-panels", tr, Page::Frame, 1, (1200.0, 800.0), None),
            ("page-wide", tr, Page::Data, 0, (1920.0, 900.0), None),
            ("page-wide-ar", ar, Page::Data, 0, (1600.0, 800.0), None),
            ("page-panels-ar", ar, Page::Frame, 1, (1000.0, 700.0), None),
            (
                "page-settings",
                tr,
                Page::Settings,
                0,
                (1200.0, 700.0),
                None,
            ),
            ("page-about", ar, Page::Settings, 1, (1000.0, 700.0), None),
            ("page-entry", tr, Page::SignIn, 0, (1200.0, 760.0), None),
            ("page-entry-ar", ar, Page::SignIn, 0, (700.0, 760.0), None),
            ("page-steps", tr, Page::Data, 6, (1400.0, 1900.0), None),
            ("page-steps-ar", ar, Page::Data, 6, (560.0, 3000.0), None),
            ("page-splash", tr, Page::Splash, 0, (900.0, 600.0), None),
            ("page-tabs-ar", ar, Page::Parts, 2, (1000.0, 700.0), None),
            (
                "page-search",
                tr,
                Page::Data,
                0,
                (1200.0, 800.0),
                Some((640.0, 32.0)),
            ),
            (
                "page-drawer",
                tr,
                Page::Overview,
                0,
                (420.0, 800.0),
                Some((30.0, 32.0)),
            ),
            (
                "page-look",
                tr,
                Page::Parts,
                1,
                (1200.0, 800.0),
                Some((1010.0, 32.0)),
            ),
        ] {
            let mut app = App::new();
            app.choices = Choices::read(query, app.choices.locale);
            (app.page, app.tab) = (page, tab);
            let (ui, place) = (app.ui(), press.unwrap_or((4.0, 400.0)));
            draw_pressed(name, &ui, size, || app.view(Id::unique()), place);
        }
    }

    /// `SHOTS` klasörüne üst çubuğu değişik pencere genişliklerinde yazar; gözle bakmak içindir.
    /// Writes the top bar at different window widths into the `SHOTS` folder, for looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_the_bars() {
        for (kind, query) in [
            ("plain", "lang=tr&look=light"),
            ("winter", "lang=ar&look=dark&theme=winter"),
        ] {
            for width in [420_u16, 560, 700, 880, 1000, 1130, 1300, 1920] {
                let mut app = App::new();
                app.choices = Choices::read(query, app.choices.locale);
                app.page = Page::Data;
                let (ui, name) = (app.ui(), format!("bar-{kind}-{width:04}"));
                let size = (f32::from(width), 320.0);
                let view = || app.view(Id::unique());
                draw_pressed(&name, &ui, size, view, (4.0, 300.0));
            }
        }
    }

    /// `SHOTS` klasörüne hazır ekranları yazar; gözle bakmak içindir.
    /// Writes the ready screens into the `SHOTS` folder, for looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_the_screens() {
        let (wide, narrow) = ((1280.0, 860.0), (460.0, 860.0));
        let (tr, ar) = ("lang=tr&look=light", "lang=ar&look=dark&theme=winter");
        for (name, page, tab, row) in [
            ("work", Page::Work, 0, None),
            ("agenda", Page::Work, 1, None),
            ("stream", Page::Work, 2, None),
            ("flow", Page::Flow, 0, Some((560.0, 330.0))),
            ("chat", Page::Chat, 0, Some((400.0, 260.0))),
            ("mail", Page::Mail, 0, Some((400.0, 320.0))),
            ("notes", Page::Notes, 0, None),
            ("code", Page::Tools, 0, None),
            ("console", Page::Tools, 1, None),
            ("log", Page::Tools, 2, None),
            ("slides", Page::Parts, 4, None),
        ] {
            for (kind, query, size) in [("", tr, wide), ("-ar", ar, wide), ("-narrow", tr, narrow)]
            {
                let mut app = App::new();
                app.choices = Choices::read(query, app.choices.locale);
                app.screens = Screens::new(&app.choices.locale);
                (app.page, app.tab) = (page, tab);
                let row = row.filter(|_| kind.is_empty());
                let (ui, place) = (app.ui(), row.unwrap_or((4.0, 400.0)));
                let view = || app.view(Id::unique());
                draw_pressed(&format!("screen-{name}{kind}"), &ui, size, view, place);
            }
        }
    }

    /// `SHOTS` klasörüne bildirimleri ve pencereleri yazar; gözle bakmak içindir.
    /// Writes the notices and the windows into the `SHOTS` folder, for looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_the_feedback() {
        for (name, query, open, width) in [
            ("feedback", "lang=tr&look=light", None, 900.0),
            ("feedback-ar", "lang=ar&look=dark", None, 900.0),
            ("feedback-narrow", "lang=en&look=light", None, 420.0),
            ("delete", "lang=tr&look=light", Some(Open::Delete), 700.0),
            ("edit-ar", "lang=ar&look=dark", Some(Open::Edit), 700.0),
        ] {
            let mut app = App::new();
            app.choices = Choices::read(query, app.choices.locale);
            app.feedback = Feedback::shown(&app.choices.locale, open);
            let ui = app.ui();
            let page = app.feedback.view(&ui).map(Message::Feedback);
            let page = container(page)
                .padding(size::GAP * 2.0)
                .height(Length::Fill);
            let page = app.feedback.over(&ui, page.into(), Message::Feedback);
            let dialog = app.feedback.dialog(&ui, Message::Feedback);
            let page = ui.with_dialog(page, dialog);
            draw(name, &ui, (width, 960.0), ui.ground(false, page));
        }
    }

    /// `SHOTS` klasörüne formun adımlarını yazar; gözle bakmak içindir.
    /// Writes the steps of the form into the `SHOTS` folder, for looking at by eye.
    #[test]
    #[ignore = "görüntü dosyası yazar"]
    fn draw_the_form() {
        for (name, query, step) in [
            ("person", "lang=tr&look=light", 0),
            ("person-ar", "lang=ar&look=dark", 0),
            ("work", "lang=tr&look=light", 1),
            ("send", "lang=tr&look=light", 2),
            ("work-ar", "lang=ar&look=dark", 1),
        ] {
            let mut app = App::new();
            app.choices = Choices::read(query, app.choices.locale);
            app.sample = Sample::at(app.choices.locale, step);
            let ui = app.ui();
            let page = container(app.sample.view(&ui)).padding(size::GAP * 2.0);
            draw(name, &ui, (900.0, 960.0), ui.ground(false, page));
        }
    }
}
