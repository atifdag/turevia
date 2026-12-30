//! Uygulamanın ve giriş ekranının üst çubuğu.
//! The top bar of the app and of the sign-in screen.

use iced::widget::{container, space, svg};
use iced::{Border, Element, Length, Padding, gradient};
use turevia_messages::Words;
use turevia_theme::{BAR_GLOW, BAR_TINT, Color, Icon, size};

use crate::app_layout::BAR;
use crate::ui::{Ui, paint};
use crate::window::{SYSTEM_FRAME, WindowWork};
use crate::{Button, MenuButton};

/// Çubuktaki yuvarlak düğmelerin köşesi.
/// The corner of the round buttons in the bar.
pub(crate) const ROUND: f32 = size::BUTTON / 2.0;

/// macOS'te pencere düğmelerinin kapladığı yer.
/// The room taken by the window buttons on macOS.
const LIGHTS: f32 = 76.0;

/// Üst çubuğun sonunda duran düğme veya menü.
/// A button or a menu at the end of the top bar.
pub struct Tool<'a, Message>(Kind<'a, Message>);

enum Kind<'a, Message> {
    Button(Button<'a, Message>),
    Menu(MenuButton<Message>),
}

impl<'a, Message> From<Button<'a, Message>> for Tool<'a, Message> {
    fn from(button: Button<'a, Message>) -> Self {
        Self(Kind::Button(button))
    }
}

impl<Message> From<MenuButton<Message>> for Tool<'_, Message> {
    fn from(menu: MenuButton<Message>) -> Self {
        Self(Kind::Menu(menu))
    }
}

impl<'a, Message: Clone + 'a> Tool<'a, Message> {
    pub(crate) fn map<Other: Clone + 'a>(
        self,
        change: impl Fn(Message) -> Other + 'a,
    ) -> Tool<'a, Other> {
        Tool(match self.0 {
            Kind::Button(button) => Kind::Button(button.map(change)),
            Kind::Menu(menu) => Kind::Menu(menu.map(change)),
        })
    }

    fn drawn(self, narrow: bool) -> Element<'a, Message> {
        match self.0 {
            Kind::Button(button) => button.ink(Color::WHITE).corners(ROUND).into(),
            Kind::Menu(menu) => {
                let menu = if narrow { menu.short() } else { menu };
                menu.ink(Color::WHITE).corners(ROUND.into()).into()
            }
        }
    }
}

/// Çubukta duranlar.
/// What stands in the bar.
pub(crate) struct Bar<'a, Message> {
    pub name: String,
    pub logo: Option<Element<'a, Message>>,
    pub narrow: bool,
    /// En başta duran menü düğmesi.
    /// The menu button at the very start.
    pub lead: Option<Element<'a, Message>>,
    /// Ortada duran arama düğmesi.
    /// The search button in the middle.
    pub middle: Option<Element<'a, Message>>,
    pub tools: Vec<Tool<'a, Message>>,
    /// Pencerenin düğmeleri; pencere ekranı kaplıyorsa doğrudur.
    /// The buttons of the window; true if the window covers the screen.
    pub window: Option<bool>,
}

impl<'a, Message: Clone + 'a> Bar<'a, Message> {
    pub(crate) fn draw(
        self,
        ui: &Ui,
        on_work: impl Fn(WindowWork) -> Message,
    ) -> Element<'a, Message> {
        let mut start = Vec::new();
        start.extend(self.lead);
        let named = !self.narrow || self.logo.is_none();
        start.extend(self.logo);
        if named {
            let name = ui.strong_text(self.name).size(17);
            start.push(name.color(iced::Color::WHITE).into());
        }
        let picture = ui.theme.bar.picture.filter(|_| !self.narrow);
        if let Some(picture) = picture {
            let picture = svg::Handle::from_memory(picture.as_bytes());
            let picture = svg(picture).width(202).height(BAR).opacity(0.94_f32);
            start.push(container(picture).width(Length::Fill).clip(true).into());
        }
        let start = ui.row(start).spacing(size::GAP * 1.5);
        let mut all = vec![ui.filling(start)];
        all.extend(self.middle);
        if !self.tools.is_empty() {
            let tools = self.tools.into_iter().map(|tool| tool.drawn(self.narrow));
            let tools = container(ui.row(tools.collect()).spacing(2)).padding(2);
            all.push(
                tools
                    .style(|_| {
                        let white = iced::Color::WHITE;
                        container::background(white.scale_alpha(BAR_TINT)).border(Border {
                            color: white.scale_alpha(0.2),
                            width: 1.0,
                            radius: (ROUND + 2.0).into(),
                        })
                    })
                    .into(),
            );
        }
        if let Some(covers) = self.window.filter(|_| !SYSTEM_FRAME) {
            let words = Words::of(&ui.locale);
            let (icon, name) = if covers {
                (Icon::Restore, words.restore)
            } else {
                (Icon::Maximize, words.maximize)
            };
            let works = [
                (Icon::Minus, words.minimize, WindowWork::Minimize),
                (icon, name, WindowWork::Maximize),
                (Icon::Close, words.close, WindowWork::Close),
            ];
            let works = works.map(|(icon, name, work)| {
                let button = Button::only_icon(ui, icon, name).ink(Color::WHITE);
                button.corners(ROUND).on_press(on_work(work)).into()
            });
            all.push(ui.row(works.into()).spacing(2).into());
        }
        let edge = size::GAP * 1.5;
        let lights = SYSTEM_FRAME && self.window.is_some();
        let left = if lights { LIGHTS } else { edge };
        let row = ui.row(all).spacing(size::GAP * 1.5);
        let (bar, look) = (ui.theme.bar, ui.dark);
        container(row)
            .width(Length::Fill)
            .center_y(BAR)
            .padding(Padding {
                left,
                right: edge,
                ..Padding::ZERO
            })
            .style(move |_| {
                let own = if look { bar.dark } else { bar.light };
                let lit = own.start.mix(own.middle, 0.5).mix(bar.glow, BAR_GLOW);
                let ground = gradient::Linear::new(iced::Degrees(106.0))
                    .add_stop(0.0, paint(own.start))
                    .add_stop(0.28, paint(lit))
                    .add_stop(0.58, paint(own.middle))
                    .add_stop(1.0, paint(own.end));
                container::Style {
                    text_color: Some(iced::Color::WHITE),
                    background: Some(ground.into()),
                    shadow: iced::Shadow {
                        color: iced::Color::BLACK.scale_alpha(0.2),
                        offset: iced::Vector::new(0.0, 2.0),
                        blur_radius: 10.0,
                    },
                    ..container::Style::default()
                }
            })
            .into()
    }
}

/// Boş yer.
/// An empty place.
pub(crate) fn nothing<'a, Message: 'a>() -> Element<'a, Message> {
    space().into()
}
