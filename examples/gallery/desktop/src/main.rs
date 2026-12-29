//! Örnek uygulamanın masaüstü sürümü.
//! The desktop version of the example app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod charts;
mod customers;
mod documents;
mod export;
mod feedback;
mod prices;
mod sample;

use gallery_common::{Choices, GalleryTexts, LANGUAGES, PEOPLE, looks, overview, themes};
use iced::widget::{container, space};
use iced::window::{self, Id};
use iced::{Element, Event, Length, Subscription, Task, event, system, theme};
use turevia::data::Board;
use turevia::desktop::{self, Button, Reader, Segments, Settings, Ui};
use turevia::fonts;
use turevia::locale::fill;
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, size};

use crate::customers::Customers;
use crate::documents::Documents;
use crate::feedback::Feedback;
use crate::prices::Prices;
use crate::sample::Sample;

fn main() -> iced::Result {
    let mut app = iced::daemon(App::open, App::update, App::view)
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
    reader: Reader,
    choices: Choices,
    settings: Option<Settings>,
    system_dark: Option<bool>,
    glass: bool,
    busy: bool,
    count: i64,
    sample: Sample,
    feedback: Feedback,
    documents: Documents,
    customers: Customers,
    prices: Prices,
    board: Board,
}

#[derive(Debug, Clone)]
enum Message {
    Opened(Id),
    Returned(Id),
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
    Board(Board),
    Closed,
}

impl App {
    fn new() -> Self {
        let choices = Choices::read("", desktop::system_locale());
        Self {
            reader: Reader::default(),
            sample: Sample::new(choices.locale),
            feedback: Feedback::default(),
            documents: Documents::new(&choices.locale),
            customers: Customers::new(&choices.locale),
            prices: Prices::new(&choices.locale),
            board: overview(),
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
        let (_, open) = window::open(window::Settings {
            size: iced::Size::new(760.0, 760.0),
            min_size: Some(iced::Size::new(360.0, 400.0)),
            visible: false,
            transparent: true,
            blur: true,
            ..window::Settings::default()
        });
        let system = system::theme().map(Message::System);
        (
            Self::new(),
            Task::batch([open.map(Message::Opened), system]),
        )
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Opened(id) => {
                return self
                    .reader
                    .attach(id)
                    .chain(ask(id))
                    .chain(window::set_mode(id, window::Mode::Windowed));
            }
            Message::Returned(id) => return ask(id),
            Message::Read(settings) => self.settings = Some(settings),
            Message::Glass(glass) => self.glass = glass,
            Message::System(mode) => self.system_dark = Some(mode == theme::Mode::Dark),
            Message::Tab(back) => return desktop::tab(back),
            Message::Choose(choices) => {
                self.choices = *choices;
                self.sample.change_locale(choices.locale);
                self.customers.change_locale(&choices.locale);
                self.prices.change_locale(&choices.locale);
            }
            Message::Sample(event) => return self.sample.update(event).map(Message::Sample),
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
                return work.map(Message::Customers);
            }
            Message::Prices(event) => self.prices.update(event, &self.choices.locale),
            Message::Board(board) => self.board = board,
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
            window::close_events().map(|_| Message::Closed),
            event::listen_with(|event, _, id| match event {
                Event::Window(window::Event::Focused) => Some(Message::Returned(id)),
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
        Ui {
            locale: self.choices.locale,
            still: self.settings.is_some_and(|settings| settings.still),
            ..Ui::new(
                self.choices.theme,
                self.choices.look.is_dark(self.system_dark),
            )
        }
    }

    fn view(&self, _window: Id) -> Element<'_, Message> {
        let (ui, texts) = (self.ui(), self.texts());
        let content = ui
            .column(vec![
                ui.title(texts.title).into(),
                self.selectors(&ui),
                self.buttons(&ui),
                ui.card(ui.column(vec![
                    ui.strong_text(texts.icons).into(),
                    Element::from(ui.row(icons(&ui)).wrap()),
                ])),
                self.sample.view(&ui).map(Message::Sample),
                self.feedback.view(&ui).map(Message::Feedback),
                charts::view(&ui),
                charts::board(&ui, &self.board).map(Message::Board),
                self.customers.view(&ui).map(Message::Customers),
                self.prices.view(&ui).map(Message::Prices),
                self.documents.view(&ui).map(Message::Documents),
                self.people(&ui),
            ])
            .spacing(size::GAP * 2.0);
        let page = ui.scroll(texts.title, container(content).padding(size::GAP * 2.0));
        let page = self.customers.over(&ui, page, Message::Customers);
        let page = self.feedback.over(&ui, page, Message::Feedback);
        self.reader
            .screen(texts.title, self.scale(), ui.ground(self.glass, page))
    }

    fn selectors(&self, ui: &Ui) -> Element<'_, Message> {
        let choices = self.choices;
        let words = Words::of(&choices.locale);
        let languages = LANGUAGES.map(|(locale, name)| (locale, name.to_owned()));
        let (themes, looks) = (themes(&choices.locale), looks(&choices.locale));
        ui.card(
            ui.column(vec![
                Segments::new(ui, words.language, languages, &choices.locale, |locale| {
                    Message::Choose(Box::new(Choices { locale, ..choices }))
                })
                .into(),
                Segments::new(ui, words.theme, themes, &choices.theme, |theme| {
                    Message::Choose(Box::new(Choices { theme, ..choices }))
                })
                .into(),
                Segments::new(ui, words.look, looks, &choices.look, |look| {
                    Message::Choose(Box::new(Choices { look, ..choices }))
                })
                .into(),
            ])
            .spacing(size::GAP * 2.0),
        )
    }

    fn buttons(&self, ui: &Ui) -> Element<'_, Message> {
        let (texts, words) = (self.texts(), Words::of(&ui.locale));
        let count = [("count", self.count.into())];
        let buttons = vec![
            Button::new(ui, words.save)
                .kind(ButtonKind::Primary)
                .icon(Icon::Save)
                .busy(self.busy)
                .on_press(Message::Press)
                .into(),
            Button::new(ui, words.cancel)
                .on_press(Message::Press)
                .into(),
            Button::new(ui, words.details)
                .kind(ButtonKind::Quiet)
                .tip(texts.details_tip)
                .on_press(Message::Press)
                .into(),
            Button::new(ui, words.delete)
                .kind(ButtonKind::Danger)
                .icon(Icon::Delete)
                .on_press(Message::Press)
                .into(),
            Button::new(ui, texts.disabled).into(),
            Button::only_icon(ui, Icon::Refresh, texts.wait)
                .on_press(Message::Wait)
                .into(),
        ];
        ui.card(ui.column(vec![
            ui.strong_text(texts.buttons).into(),
            ui.row(buttons).wrap().into(),
            ui.muted(fill(texts.pressed, &ui.locale, &count)).into(),
        ]))
    }

    fn people(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = self.texts();
        let mut lines = vec![ui.strong_text(texts.people).into()];
        for (name, amount) in PEOPLE {
            let amount = self.choices.locale.numbers.format(amount, 2);
            lines.push(
                ui.row(vec![
                    ui.text(name).into(),
                    space().width(Length::Fill).into(),
                    ui.text(amount).into(),
                ])
                .into(),
            );
        }
        lines.push(ui.separator());
        lines.push(ui.muted(texts.about).into());
        ui.card(ui.column(lines))
    }
}

fn icons<'a>(ui: &Ui) -> Vec<Element<'a, Message>> {
    let icons = Icon::ALL.iter();
    icons.map(|icon| ui.icon(*icon, ui.colors().text)).collect()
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
    use iced_test::Simulator;
    use turevia::theme::{Look, Theme};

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
        for event in [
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
            cache = screen.into_cache();
        }
        let pixels = iced::Size::new(width as u32, height as u32);
        let shot = renderer::Headless::screenshot(&mut renderer, pixels, 1.0, iced::Color::WHITE);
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
                let page = app.customers.over(&ui, page, Message::Customers);
                ui.ground(false, page)
            };
            match press {
                Some(place) => draw_pressed(name, &ui, (width, 900.0), page, place),
                None => draw(name, &ui, (width, 900.0), page()),
            }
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
            "lang=ar&look=dark",
            "lang=en&look=light",
            "lang=ar&look=light",
            "lang=tr&look=dark",
        ]) {
            let mut app = App::new();
            app.choices = Choices::read(query, app.choices.locale);
            app.choices.theme = theme;
            app.busy = app.choices.look == Look::Dark;
            draw(theme.id, &app.ui(), (760.0, 760.0), app.view(Id::unique()));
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
