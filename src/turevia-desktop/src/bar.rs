//! Uygulamanın ve giriş ekranının üst çubuğu.
//! The top bar of the app and of the sign-in screen.

use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::widget::{container, space, svg};
use iced::{
    Border, Element, Event, Length, Padding, Rectangle, Size, Theme, Vector, gradient, mouse,
};
use turevia_messages::Words;
use turevia_theme::{BAR_TINT, Color, Icon, size};

use crate::app_layout::BAR;
use crate::ui::{Ui, paint};
use crate::window::{SYSTEM_FRAME, WindowWork};
use crate::wrap::passes;
use crate::{Button, MenuButton};

/// Çubuktaki yuvarlak düğmelerin köşesi.
/// The corner of the round buttons in the bar.
pub(crate) const ROUND: f32 = size::BUTTON / 2.0;

/// Temanın çubuktaki çiziminin eni.
/// The width of the theme's drawing in the bar.
const PICTURE: f32 = 202.0;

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
    /// Adın yanında, aramanın önünde duran seçim menüsü.
    /// The choice menu beside the name, before the search.
    pub switcher: Option<MenuButton<Message>>,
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
        // Seçim menüsü olan çubukta baştaki bölüm aramadan geniştir: menünün adı olağan pencerede
        // sığar, arama yine de kalan yerin beşte ikisini alır.
        // In a bar with a choice menu the part at the start is wider than the search: the name of
        // the menu fits in a usual window, and the search still takes two fifths of the room left.
        let shares = if self.switcher.is_some() {
            [3, 2]
        } else {
            [1, 1]
        };
        if let Some(menu) = self.switcher {
            let drawn =
                |menu: MenuButton<Message>| pill(menu.ink(Color::WHITE).corners(ROUND.into()));
            let short = drawn(menu.clone().short());
            start.push(if self.narrow {
                short
            } else {
                Element::new(Fit([drawn(menu), short]))
            });
        }
        let picture = ui.theme.bar.picture.filter(|_| !self.narrow);
        if let Some(picture) = picture {
            let picture = svg::Handle::from_memory(picture.as_bytes());
            let picture = svg(picture).width(PICTURE).height(BAR).opacity(0.94_f32);
            let picture = container(picture).width(Length::Fill).clip(true);
            start.push(Element::new(Roomy(picture.into())));
        }
        let start = container(ui.filling(ui.row(start).spacing(size::GAP * 1.5)));
        let mut all = vec![start.width(Length::FillPortion(shares[0])).into()];
        let middle = self.middle.map(container);
        all.extend(middle.map(|middle| middle.width(Length::FillPortion(shares[1])).into()));
        if !self.tools.is_empty() {
            let tools = self.tools.into_iter().map(|tool| tool.drawn(self.narrow));
            all.push(pill(ui.row(tools.collect()).spacing(2)));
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
                let ground = gradient::Linear::new(iced::Degrees(106.0));
                let stops = bar.stops(look).into_iter();
                let ground = stops.fold(ground, |ground, (at, color)| {
                    ground.add_stop(at, paint(color))
                });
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

/// Çubuktaki araçların arkasındaki açık renkli, yuvarlak zemin.
/// The light, round ground behind the tools in the bar.
fn pill<'a, Message: 'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let ground = |_: &Theme| {
        let white = iced::Color::WHITE;
        container::background(white.scale_alpha(BAR_TINT)).border(Border {
            color: white.scale_alpha(0.2),
            width: 1.0,
            radius: (ROUND + 2.0).into(),
        })
    };
    container(content).padding(2).style(ground).into()
}

/// Yerine sığıyorsa geniş, sığmıyorsa dar hâli kullanılan içerik. Hangisinin kullanılacağı yerleşimde
/// belli olur; pencerenin eni değil, içeriğe kalan yer belirler.
/// Content of which the wide form is used if it fits its room and the narrow form if it does not.
/// Which one is used is found out in the layout; the room left for the content decides, not the
/// width of the window.
struct Fit<'a, Message>([Element<'a, Message>; 2]);

impl<Message> Fit<'_, Message> {
    /// Son yerleşimde seçilen hâlin sırası.
    /// The place of the form chosen in the last layout.
    fn chosen(tree: &Tree) -> usize {
        *tree.state.downcast_ref::<usize>()
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Fit<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<usize>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(0_usize)
    }

    fn children(&self) -> Vec<Tree> {
        self.0.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.0);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let room = limits.max();
        let free = layout::Limits::new(Size::ZERO, Size::new(f32::INFINITY, room.height));
        let wide = self.0[0].as_widget_mut();
        let wide = wide.layout(&mut tree.children[0], renderer, &free);
        let fits = wide.size().width <= room.width;
        *tree.state.downcast_mut::<usize>() = usize::from(!fits);
        if fits {
            return wide;
        }
        let short = self.0[1].as_widget_mut();
        short.layout(&mut tree.children[1], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let at = Self::chosen(tree);
        let content = self.0[at].as_widget_mut();
        content.operate(&mut tree.children[at], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let at = Self::chosen(tree);
        self.0[at].as_widget_mut().update(
            &mut tree.children[at],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let at = Self::chosen(tree);
        let content = self.0[at].as_widget();
        content.mouse_interaction(&tree.children[at], layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let at = Self::chosen(tree);
        let content = self.0[at].as_widget();
        content.draw(
            &tree.children[at],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let at = Self::chosen(tree);
        let content = self.0[at].as_widget_mut();
        content.overlay(
            &mut tree.children[at],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

/// Yeri daralınca görünmeyen çizim. Çubukta araçlar çoğalınca çizime dar bir şerit kalır; yarısı
/// sığmayan çizim kesik bir leke gibi durur, bu yüzden hiç çizilmez.
/// A drawing that is not seen when its room gets small. When the tools in the bar grow in number a
/// narrow strip is left for the drawing; a drawing of which half does not fit looks like a cut
/// stain, so it is not drawn at all.
struct Roomy<'a, Message>(Element<'a, Message>);

impl<Message> Widget<Message, Theme, iced::Renderer> for Roomy<'_, Message> {
    passes!(0: children size layout operate mouse update overlay);

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if layout.bounds().width >= PICTURE / 2.0 {
            let content = self.0.as_widget();
            content.draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                layout,
                cursor,
                viewport,
            );
        }
    }
}

/// Boş yer.
/// An empty place.
pub(crate) fn nothing<'a, Message: 'a>() -> Element<'a, Message> {
    space().into()
}
