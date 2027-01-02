//! Uygulamanın sayfaları, menüsü ve çerçevesi.
//! The pages, the menu and the frame of the app.

use gallery_common::{Choices, GalleryTexts, LANGUAGES, ORGS, PEOPLE, looks, themes};
use iced::widget::{space, svg};
use iced::{Element, Length};
use turevia::desktop::{AppFrame, Button, EntryScreen, MenuButton, MenuItem, Segments, Tabs, Ui};
use turevia::locale::fill;
use turevia::messages::Words;
use turevia::shell::{Command, NavItem};
use turevia::theme::{ButtonKind, Icon, Look, Tone, size};

use crate::{App, Message, charts, feedback, screens};

/// Uygulamanın sayfası.
/// A page of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Overview,
    Parts,
    Form,
    Data,
    Frame,
    Work,
    Flow,
    Chat,
    Mail,
    Notes,
    Tools,
    SignIn,
    Splash,
    Settings,
}

impl Page {
    const ALL: [Self; 14] = [
        Self::Overview,
        Self::Parts,
        Self::Form,
        Self::Data,
        Self::Frame,
        Self::Work,
        Self::Flow,
        Self::Chat,
        Self::Mail,
        Self::Notes,
        Self::Tools,
        Self::SignIn,
        Self::Splash,
        Self::Settings,
    ];

    const fn id(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Parts => "parts",
            Self::Form => "form",
            Self::Data => "data",
            Self::Frame => "frame",
            Self::Work => "work",
            Self::Flow => "flow",
            Self::Chat => "chat",
            Self::Mail => "mail",
            Self::Notes => "notes",
            Self::Tools => "tools",
            Self::SignIn => "sign-in",
            Self::Splash => "splash",
            Self::Settings => "settings",
        }
    }

    fn read(id: &str) -> Self {
        let found = Self::ALL.into_iter().find(|page| page.id() == id);
        found.unwrap_or(Self::Overview)
    }

    fn label(self, texts: &GalleryTexts, words: &Words) -> &'static str {
        match self {
            Self::Overview => texts.board,
            Self::Parts => texts.parts,
            Self::Form => texts.form,
            Self::Data => texts.data,
            Self::Frame => texts.frame,
            Self::Work => texts.work,
            Self::Flow => texts.flows,
            Self::Chat => texts.chat,
            Self::Mail => texts.mail,
            Self::Notes => words.notes,
            Self::Tools => texts.tools,
            Self::SignIn => words.sign_in,
            Self::Splash => texts.splash,
            Self::Settings => words.settings,
        }
    }
}

fn icon(id: &str) -> Icon {
    match id {
        "components" => Icon::Columns,
        "screens" => Icon::File,
        "settings" => Icon::Settings,
        _ => Icon::Home,
    }
}

/// Örnek uygulamanın çizimi; ürün logosu yerine geçer.
/// The drawing of the example app; it stands in for a product logo.
fn logo<'a, Message: 'a>(ui: &Ui, side: f32) -> Element<'a, Message> {
    let (ground, ink) = (ui.colors().accent, ui.colors().on_accent);
    let drawing = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'>\
         <rect x='.5' y='.5' width='31' height='31' rx='8' fill='{ground}' stroke='{ink}' \
         stroke-opacity='.35'/><path d='M9 11h14M16 11v11' fill='none' stroke='{ink}' \
         stroke-width='3.5' stroke-linecap='round'/></svg>"
    );
    let drawing = svg::Handle::from_memory(drawing.into_bytes());
    svg(drawing).width(side).height(side).into()
}

impl App {
    /// Açık sayfayı çerçevesiyle çizer.
    /// Draws the open page with its frame.
    pub fn screen(&self, ui: &Ui) -> Element<'_, Message> {
        match self.page {
            Page::SignIn => {
                let texts = self.texts();
                let form = self.outside.sign_in(ui).map(Message::Outside);
                let [language, look] = self.choice_menus(ui);
                EntryScreen::new(ui, texts.title, form)
                    .logo(logo(ui, 32.0))
                    .tool(language)
                    .tool(look)
                    .aside(texts.slogan, texts.slogan_detail)
                    .window(self.maximized, Message::Window)
                    .glass(self.glass)
                    .into()
            }
            Page::Splash => {
                let screen = self.outside.splash(ui, logo(ui, 72.0));
                ui.ground(self.glass, screen.map(Message::Outside))
            }
            _ => self.framed(ui),
        }
    }

    fn framed(&self, ui: &Ui) -> Element<'_, Message> {
        let (texts, words) = (self.texts(), Words::of(&ui.locale));
        let places = |pages: &[Page]| {
            let place = |page: &Page| NavItem::new(page.id(), page.label(texts, words));
            pages.iter().map(place).collect::<Vec<_>>()
        };
        let mut items = places(&[Page::Overview]);
        let parts = places(&[Page::Parts, Page::Form, Page::Data, Page::Frame]);
        items.push(NavItem::section("components", texts.components, parts));
        let screens = places(&[
            Page::Work,
            Page::Flow,
            Page::Chat,
            Page::Mail,
            Page::Notes,
            Page::Tools,
            Page::SignIn,
            Page::Splash,
        ]);
        items.push(NavItem::section("screens", texts.screens, screens));
        let commands = looks(&ui.locale).into_iter();
        let commands = commands.map(|(look, name)| Command::new(look.id(), name).group(words.look));
        let choices = self.choices;
        let run = move |id: String| {
            let look = Look::from_id(&id).unwrap_or(choices.look);
            choose(Choices { look, ..choices })
        };
        let person = vec![
            MenuItem::heading("Ada Brook").detail("ada@example.com"),
            MenuItem::new(words.settings)
                .icon(Icon::Settings)
                .separated()
                .on_press(Message::Go(Page::Settings)),
            MenuItem::new(words.sign_out)
                .icon(Icon::SignOut)
                .separated()
                .on_press(Message::Go(Page::SignIn)),
        ];
        // Durum çubuğu doğrudan pencerenin zeminindedir.
        // The status bar is straight on the ground of the window.
        let over = ui.on_glass(self.glass);
        let refresh = Button::new(ui, words.refresh).kind(ButtonKind::Quiet);
        let refresh = refresh.on_press(Message::Feedback(feedback::Event::Show(Tone::Success)));
        let status = vec![
            over.muted(texts.status_product)
                .size(size::SMALL_TEXT)
                .into(),
            refresh.into(),
            ui.badge(texts.connected, Tone::Success),
        ];
        let title = self.page.label(texts, words);
        let customer_page = self.page == Page::Data && self.tab == 0;
        let page = ui.column(vec![
            ui.page_header(title, None, Vec::new()),
            self.inside(ui),
        ]);
        let [language, look] = self.choice_menus(ui);
        let go = |id: String| Message::Go(Page::read(&id));
        let current = self.page.id();
        let page = page.spacing(size::GAP * 2.0);
        let [editing, leaving] = self.customers.dialogs(ui, Message::Customers);
        let frame = AppFrame::new(ui, texts.title, items, current, icon, go, page)
            .logo(logo(ui, 32.0))
            .pinned(places(&[Page::Settings]))
            .commands(commands.collect(), run)
            .switcher(self.org_menu(ui))
            .tool(language)
            .tool(look)
            .tool(MenuButton::person(ui, "Ada Brook", person))
            .status(status)
            .navigation(self.navigation, Message::Navigation)
            .window(self.maximized, Message::Window)
            .dialog(editing)
            .dialog(leaving)
            .dialog(self.rules.dialog(ui, Message::Rules))
            .dialog(self.feedback.dialog(ui, Message::Feedback))
            .glass(self.glass);
        if customer_page {
            self.customers.panels(ui, frame, Message::Customers).into()
        } else {
            frame.into()
        }
    }

    /// Dil ve görünüm menüleri; uygulamada da giriş ekranında da aynıdır.
    /// The language and look menus; the same in the app and on the sign-in screen.
    fn choice_menus(&self, ui: &Ui) -> [MenuButton<Message>; 2] {
        let choices = self.choices;
        let language = move |locale| choose(Choices { locale, ..choices });
        let look = move |look| choose(Choices { look, ..choices });
        let theme = move |theme| choose(Choices { theme, ..choices });
        [
            ui.language_menu(LANGUAGES, language),
            ui.look_menu(choices.look, look, themes(&ui.locale), theme),
        ]
    }

    /// Üst çubukta adın yanında duran kurum menüsü.
    /// The organization menu beside the name in the top bar.
    fn org_menu(&self, ui: &Ui) -> MenuButton<Message> {
        let rows = ORGS.iter().enumerate().map(|(at, name)| {
            let row = MenuItem::new(*name).checked(at == self.org);
            row.on_press(Message::Org(at))
        });
        let menu = MenuButton::new(ui, ORGS[self.org], rows.collect());
        menu.icon(Icon::Building).kind(ButtonKind::Quiet)
    }

    fn inside(&self, ui: &Ui) -> Element<'_, Message> {
        let (texts, words) = (self.texts(), Words::of(&ui.locale));
        match self.page {
            Page::Form => self.sample.view(ui).map(Message::Sample),
            Page::Parts => {
                let names = [
                    texts.buttons,
                    texts.feedback,
                    texts.icons,
                    texts.people,
                    texts.cards_slide,
                ];
                self.tabbed(ui, texts.parts, &names, |tab| match tab {
                    0 => self.buttons(ui),
                    1 => self.feedback.view(ui).map(Message::Feedback),
                    2 => ui.card(ui.row(icons(ui)).wrap()),
                    3 => self.people(ui),
                    _ => screens::slides(ui),
                })
            }
            Page::Data => {
                let names = [
                    texts.customers,
                    texts.prices,
                    texts.documents,
                    texts.large_list,
                    texts.stream_changes,
                    texts.org_settings,
                    texts.entry_steps,
                ];
                self.tabbed(ui, texts.data, &names, |tab| match tab {
                    0 => self.customers.view(ui).map(Message::Customers),
                    1 => self.prices.view(ui).map(Message::Prices),
                    2 => self.documents.view(ui).map(Message::Documents),
                    3 => self.large.view(ui).map(Message::Large),
                    4 => self.changes.view(ui).map(Message::Changes),
                    5 => self.rules.view(ui).map(Message::Rules),
                    _ => self.steps.view(ui).map(Message::Steps),
                })
            }
            Page::Frame => {
                let names = [texts.menus, texts.panels];
                self.tabbed(ui, texts.frame, &names, |tab| match tab {
                    0 => self.frame.menus(ui).map(Message::Frame),
                    _ => self.frame.panels(ui).map(Message::Frame),
                })
            }
            Page::Work => {
                let names = [texts.cards, texts.calendar, texts.stream];
                let page = |tab| match tab {
                    0 => self.screens.board(ui),
                    1 => self.screens.calendar(ui),
                    _ => self.screens.stream(ui),
                };
                self.tabbed(ui, texts.work, &names, |tab| {
                    page(tab).map(Message::Screens)
                })
            }
            Page::Flow => self.screens.approval(ui).map(Message::Screens),
            Page::Chat => self.screens.chat(ui).map(Message::Screens),
            Page::Mail => self.screens.mail(ui).map(Message::Screens),
            Page::Notes => self.screens.notes(ui).map(Message::Screens),
            Page::Tools => {
                let names = [texts.code, texts.console, texts.server_log];
                let page = |tab| match tab {
                    0 => self.screens.code(ui),
                    1 => self.screens.console(ui),
                    _ => self.screens.log(ui),
                };
                self.tabbed(ui, texts.tools, &names, |tab| {
                    page(tab).map(Message::Screens)
                })
            }
            Page::Settings => {
                let names = [words.general, words.about];
                self.tabbed(ui, words.settings, &names, |tab| match tab {
                    0 => self.settings(ui),
                    _ => about(ui),
                })
            }
            _ => {
                let names = [texts.board_tab, texts.charts];
                self.tabbed(ui, texts.board, &names, |tab| match tab {
                    0 => charts::board(ui, &self.board).map(Message::Board),
                    _ => charts::view(ui),
                })
            }
        }
    }

    /// Bölümleri sekmelere ayrılmış sayfa.
    /// A page whose parts are divided into tabs.
    fn tabbed<'a>(
        &'a self,
        ui: &Ui,
        label: &str,
        names: &[&str],
        inside: impl FnOnce(usize) -> Element<'a, Message>,
    ) -> Element<'a, Message> {
        let names = names.iter().map(|&name| name.to_owned()).enumerate();
        let inside = inside(self.tab);
        Tabs::new(ui, label, names, &self.tab, Message::Part, inside).into()
    }

    fn settings(&self, ui: &Ui) -> Element<'_, Message> {
        let choices = self.choices;
        let (texts, words) = (self.texts(), Words::of(&choices.locale));
        let languages = LANGUAGES.map(|(locale, name)| (locale, name.to_owned()));
        let (themes, looks) = (themes(&choices.locale), looks(&choices.locale));
        let look = Segments::new(ui, words.look, looks, &choices.look, |look| {
            choose(Choices { look, ..choices })
        });
        let theme = Segments::new(ui, words.theme, themes, &choices.theme, |theme| {
            choose(Choices { theme, ..choices })
        });
        let language = Segments::new(ui, words.language, languages, &choices.locale, |locale| {
            choose(Choices { locale, ..choices })
        });
        ui.settings_card(vec![
            ui.setting(words.look, Some(texts.look_help), look),
            ui.setting(words.theme, Some(texts.theme_help), theme),
            ui.setting(words.language, Some(texts.language_help), language),
        ])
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

fn choose(choices: Choices) -> Message {
    Message::Choose(Box::new(choices))
}

fn about<'a>(ui: &Ui) -> Element<'a, Message> {
    let license = include_str!("../../../../../LICENSE-MIT").to_owned();
    ui.about_card(
        GalleryTexts::of(&ui.locale).title,
        env!("CARGO_PKG_VERSION"),
        Some("© 2026 Atıf DAĞ"),
        Some(logo(ui, 72.0)),
        [("Turevia, MIT".to_owned(), license)],
    )
}

fn icons<'a>(ui: &Ui) -> Vec<Element<'a, Message>> {
    let icons = Icon::ALL.iter();
    icons.map(|icon| ui.icon(*icon, ui.colors().text)).collect()
}
