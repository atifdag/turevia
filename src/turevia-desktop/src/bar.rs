//! Uygulamanın ve giriş ekranının üst çubuğu.\
//! The top bar of the app and of the sign-in screen.

use std::cell::Cell;
use std::rc::Rc;

use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::widget::text::Wrapping;
use iced::widget::{container, space, svg};
use iced::{
    Border, Element, Event, Length, Point, Rectangle, Size, Theme, Vector, gradient, mouse,
};
use turevia_messages::Words;
use turevia_theme::{Color, Icon, size};

use crate::app_layout::BAR;
use crate::shade::shade;
use crate::ui::{Ui, paint};
use crate::window::{SYSTEM_FRAME, WindowWork};
use crate::{Button, MenuButton};

/// Çubuktaki yuvarlak düğmelerin köşesi.\
/// The corner of the round buttons in the bar.
pub(crate) const ROUND: f32 = size::BUTTON / 2.0;

/// Temanın çubuktaki çiziminin eni.\
/// The width of the theme's drawing in the bar.
const PICTURE: f32 = 202.0;

/// macOS'te pencere düğmelerinin kapladığı yer.\
/// The room taken by the window buttons on macOS.
const LIGHTS: f32 = 76.0;

/// Baştaki menü düğmesinin yeri: simgesi gezinme panelindeki simgelerin, logo da oradaki yazıların
/// hizasında durur.\
/// The place of the menu button at the start: its icon stands in line with the icons in the
/// navigation pane, and the logo in line with the texts there.
const LEAD: f32 = 29.0;

/// Çubuğun sonu; kapatma düğmesi ayrıntı panelindeki daraltma düğmesinin üstüne gelir.\
/// The end of the bar; the close button comes above the shrink button of the details pane.
const END: f32 = size::GAP * 2.0 + 1.0;

/// Çalışma alanının kenarı ile sayfanın içeriği arasındaki boşluk.\
/// The space between the edge of the workspace and the content of the page.
const INSET: f32 = size::GAP * 3.0 + 1.0;

/// Çubuktaki bölümlerin arası.\
/// The space between the parts of the bar.
const BETWEEN: f32 = size::GAP * 1.5;

/// Arama düğmesinin en geniş hâli.\
/// The search button at its widest.
const SEARCH: f32 = 512.0;

/// Arama düğmesinin yazısıyla durabildiği en dar yer; daha azında yalnız simgesi kalır.\
/// The smallest room in which the search button stands with its text; in less only its icon is left.
const LEAST: f32 = 200.0;

/// Çalışma alanının okuma yönünde başladığı ve bittiği yer. Yerleşimde bulunur; çubuk kendini buna
/// göre hizalar, panel kayarken de onunla birlikte kayar.\
/// Where the workspace begins and ends in the reading direction. It is found in the layout; the bar
/// aligns itself to it, and slides together with a sliding pane.
pub(crate) type Workspace = Rc<Cell<[f32; 2]>>;

/// Çubuktaki yazının ve simgelerin rengi.\
/// The color of the text and the icons in the bar.
pub(crate) const fn ink(ui: &Ui) -> Color {
    ui.theme.bar_ink(ui.dark)
}

/// Çubukta düğmelerin arkasındaki ince zemin.\
/// The thin ground behind the buttons in the bar.
pub(crate) fn tint(ui: &Ui) -> iced::Color {
    paint(ink(ui)).scale_alpha(ui.theme.bar_tint())
}

/// Üst çubuğun sonunda duran düğme veya menü.\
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

    fn drawn(self, narrow: bool, ink: Color) -> Element<'a, Message> {
        match self.0 {
            Kind::Button(button) => button.ink(ink).corners(ROUND).into(),
            Kind::Menu(menu) => {
                let menu = if narrow { menu.short() } else { menu };
                menu.ink(ink).corners(ROUND.into()).into()
            }
        }
    }
}

/// Çubukta duranlar.\
/// What stands in the bar.
pub(crate) struct Bar<'a, Message> {
    pub name: String,
    pub logo: Option<Element<'a, Message>>,
    pub narrow: bool,
    /// En başta duran menü düğmesi.\
    /// The menu button at the very start.
    pub lead: Option<Element<'a, Message>>,
    /// Adın yanında, aramanın önünde duran seçim menüsü.\
    /// The choice menu beside the name, before the search.
    pub switcher: Option<MenuButton<Message>>,
    /// Ortada duran arama düğmesinin geniş hâli ve simgesi.\
    /// The wide form of the search button in the middle, and its icon.
    pub middle: Option<[Element<'a, Message>; 2]>,
    /// Panelleri gösterip gizleyen düğmeler.\
    /// The buttons that show and hide the panes.
    pub panes: Vec<Element<'a, Message>>,
    pub tools: Vec<Tool<'a, Message>>,
    /// Pencerenin düğmeleri; pencere ekranı kaplıyorsa doğrudur.\
    /// The buttons of the window; true if the window covers the screen.
    pub window: Option<bool>,
    pub workspace: Workspace,
}

impl<'a, Message: Clone + 'a> Bar<'a, Message> {
    pub(crate) fn draw(
        self,
        ui: &Ui,
        on_work: impl Fn(WindowWork) -> Message,
    ) -> Element<'a, Message> {
        let ink = ink(ui);
        let name = ui.strong_text(self.name).size(17).color(paint(ink));
        let name = name.wrapping(Wrapping::None);
        let [switcher, short] = match self.switcher {
            Some(menu) => [menu.clone(), menu.short()].map(|menu| {
                let menu = menu.ink(ink).corners(ROUND.into());
                Some(pill(ui, menu))
            }),
            None => [None, None],
        };
        let picture = ui.theme.bar.and_then(|bar| bar.picture);
        let picture = picture.map(|picture| {
            let picture = svg::Handle::from_memory(picture.as_bytes());
            let picture = svg(picture).width(PICTURE).height(BAR).opacity(0.94_f32);
            container(picture).width(Length::Fill).clip(true).into()
        });
        let [search, icon] = self.middle.map_or([None, None], |forms| forms.map(Some));

        let own = |all: Vec<Element<'a, Message>>| {
            (!all.is_empty()).then(|| pill(ui, ui.row(all).spacing(2)))
        };
        let panes = own(self.panes);
        let tools = self.tools.into_iter();
        let tools = own(tools.map(|tool| tool.drawn(self.narrow, ink)).collect());
        let window = self.window.filter(|_| !SYSTEM_FRAME).map(|covers| {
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
                let button = Button::only_icon(ui, icon, name).ink(ink);
                button.corners(ROUND).on_press(on_work(work)).into()
            });
            ui.row(works.into()).spacing(2).into()
        });

        let (rtl, narrow) = (ui.rtl(), self.narrow);
        let lights = SYSTEM_FRAME && self.window.is_some();
        let start = match (lights && !rtl, self.lead.is_some() && !narrow) {
            (true, _) => LIGHTS,
            (_, true) => LEAD,
            _ => BETWEEN,
        };
        let end = match (lights && rtl, narrow) {
            (true, _) => LIGHTS,
            (_, true) => BETWEEN,
            _ => END,
        };
        let parts = [
            self.lead,
            self.logo,
            Some(name.into()),
            switcher,
            short,
            picture,
            search,
            icon,
            panes,
            tools,
            window,
        ];
        let line = Line {
            has: std::array::from_fn(|part| parts[part].is_some()),
            parts: parts.map(|part| part.unwrap_or_else(nothing)),
            pads: [start, end],
            narrow,
            rtl,
            workspace: self.workspace,
        };
        let bar = ui.theme.bar.map(|bar| bar.stops(ui.dark));
        container(Element::new(line))
            .width(Length::Fill)
            .height(BAR)
            .style(move |_| {
                // Boyasız çubuk pencerenin zemininde, cam açıksa camda durur.
                // A bar without paint stands on the ground of the window, on the glass if it is on.
                let Some(stops) = bar else {
                    return container::Style {
                        text_color: Some(paint(ink)),
                        ..container::Style::default()
                    };
                };
                let ground = gradient::Linear::new(iced::Degrees(106.0));
                let ground = stops.into_iter().fold(ground, |ground, (at, color)| {
                    ground.add_stop(at, paint(color))
                });
                container::Style {
                    text_color: Some(paint(ink)),
                    background: Some(ground.into()),
                    shadow: shade(0.2, iced::Vector::new(0.0, 2.0), 10.0),
                    ..container::Style::default()
                }
            })
            .into()
    }
}

/// Çubuktaki araçların arkasındaki açık renkli, yuvarlak zemin.\
/// The light, round ground behind the tools in the bar.
fn pill<'a, Message: 'a>(
    ui: &Ui,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let tint = tint(ui);
    let ground = move |_: &Theme| {
        container::background(tint).border(Border {
            color: tint.scale_alpha(2.0),
            width: 1.0,
            radius: (ROUND + 2.0).into(),
        })
    };
    container(content).padding(2).style(ground).into()
}

/// Çubuktaki parçaların sırası; Tab ve ekran okuyucu da bu sırayı izler. Seçim menüsünün ve
/// aramanın iki hâlinden yalnız biri görünür.\
/// The order of the parts in the bar; Tab and the screen reader follow this order too. Only one of
/// the two forms of the choice menu and of the search is seen.
const HEAD: usize = 0;
const LOGO: usize = 1;
const NAME: usize = 2;
const SWITCHER: usize = 3;
const SWITCHER_ICON: usize = 4;
const DRAWING: usize = 5;
const FINDER: usize = 6;
const FINDER_ICON: usize = 7;
const PANES: usize = 8;
const TOOLS: usize = 9;
const WINDOW: usize = 10;
const COUNT: usize = 11;

/// Çubuktakileri alttaki bölgelere hizalayan satır. Menü düğmesi, logo ve ad gezinme panelinin,
/// seçim menüsü ve arama çalışma alanının, araçlar çalışma alanının sonunun, pencere düğmeleri
/// pencerenin sonunun üstündedir.\
/// The line that aligns what is in the bar to the regions below. The menu button, the logo and the
/// name are above the navigation pane, the choice menu and the search above the workspace, the
/// tools above the end of the workspace and the window buttons above the end of the window.
///
/// Yer azaldıkça sırayla çizim, uygulamanın adı, seçim menüsünün yazısı ve aramanın yazısı
/// gizlenir; yine yetmezse hiza bırakılır. Telefon kadar dar pencerede panel düğmeleri ve logo da
/// gizlenir; paneller aramadan ve kısayollarıyla yine açılır.\
/// As the room gets smaller the drawing, the name of the app, the text of the choice menu and the
/// text of the search are hidden in turn; if that is not enough the alignment is given up. In a
/// window as narrow as a phone the pane buttons and the logo are hidden too; the panes are still
/// opened from the search and with their shortcuts.
struct Line<'a, Message> {
    parts: [Element<'a, Message>; COUNT],
    has: [bool; COUNT],
    /// Baştaki ve sondaki boşluk.\
    /// The space at the start and at the end.
    pads: [f32; 2],
    narrow: bool,
    rtl: bool,
    workspace: Workspace,
}

/// Parçaların okuma yönündeki yeri ve eni; görünmeyen parçanın yeri yoktur.\
/// The place and the width of the parts in the reading direction; a part that is not seen has none.
type Places = [Option<(f32, f32)>; COUNT];

impl<Message> Line<'_, Message> {
    /// Kendi enleri bilinen parçaları yerleştirir.\
    /// Places the parts whose own widths are known.
    fn places(&self, window: f32, own: &[f32; COUNT]) -> Places {
        // Parçanın ve ardındaki boşluğun eni; olmayan parça yer kaplamaz.
        // The width of the part and of the space after it; a part that is missing takes no room.
        let after = |part: usize| {
            if self.has[part] {
                own[part] + BETWEEN
            } else {
                0.0
            }
        };
        let [from, to] = self.workspace.get();
        let head = if self.has[HEAD] {
            own[HEAD] + size::GAP / 2.0
        } else {
            0.0
        };
        let far = window - self.pads[1] - after(WINDOW);
        let icons = after(SWITCHER_ICON) + after(FINDER_ICON) + own[TOOLS];
        let mut brand = self.pads[0] + head + after(LOGO);
        let mut panes = after(PANES);
        if brand + icons + panes > far {
            panes = 0.0;
        }
        let has_logo = self.has[LOGO] && brand + icons + panes <= far;
        if !has_logo {
            brand -= after(LOGO);
        }
        let ends = panes + own[TOOLS];

        // Çalışma alanının içeriği nerede başlayıp bitiyorsa çubuktakiler de orada başlayıp biter.
        // Pencere düğmesi yoksa ve dar pencerede araçlar pencerenin sonuna dayanır.
        // What is in the bar starts and ends where the content of the workspace does. Without window
        // buttons and in a narrow window the tools lean on the end of the window.
        let start = if self.narrow { 0.0 } else { from + INSET };
        let end = if self.has[WINDOW] && !self.narrow {
            far.min(to - INSET)
        } else {
            far
        };
        let name = own[NAME] + if has_logo { size::GAP - BETWEEN } else { 0.0 };
        let named = |named: bool| brand + if named { name + BETWEEN } else { 0.0 };
        let finder = if self.has[FINDER] {
            LEAST + BETWEEN
        } else {
            0.0
        };
        let forms = [
            (after(SWITCHER), finder, true),
            (after(SWITCHER_ICON), finder, true),
            (after(SWITCHER_ICON), finder, false),
            (after(SWITCHER_ICON), after(FINDER_ICON), false),
        ];
        // Son hâl telefon kadar dar pencerede de sığar.
        // The last form fits in a window as narrow as a phone too.
        let mut chosen = (3, false);
        'all: for (at, (switcher, finder, aligned)) in forms.into_iter().enumerate() {
            for own_name in [true, false] {
                let first = named(own_name);
                let (first, last) = if aligned {
                    (first.max(start), end)
                } else {
                    (first, far)
                };
                if first + switcher + finder + ends <= last {
                    chosen = (at, own_name);
                    break 'all;
                }
            }
        }
        let (form, has_name) = chosen;
        let (switcher, finder, _) = forms[form];
        let rest = switcher + finder + ends;
        let first = named(has_name);
        // Sığmıyorsa önce son, sonra baş yalnız gereken kadar kayar; kenar sürüklenirken çubuk
        // sıçramaz.
        // If it does not fit, first the end and then the start slide only as far as needed; the bar
        // does not jump while an edge is dragged.
        let start = first.max(start);
        let end = end.max(start + rest).min(far);
        let start = start.min(end - rest).max(first);

        let mut places: Places = [None; COUNT];
        let mut put = |part: usize, at: f32, width: f32| {
            places[part] = self.has[part].then_some((at, width));
        };
        put(HEAD, self.pads[0], own[HEAD]);
        if has_logo {
            put(LOGO, self.pads[0] + head, own[LOGO]);
        }
        if has_name {
            put(NAME, first - BETWEEN - own[NAME], own[NAME]);
        }
        let part = if form == 0 { SWITCHER } else { SWITCHER_ICON };
        put(part, start, own[part]);
        put(WINDOW, far + BETWEEN, own[WINDOW]);
        put(TOOLS, end - own[TOOLS], own[TOOLS]);
        let mut last = end - ends;
        if panes > 0.0 {
            put(PANES, last, own[PANES]);
        }
        last -= BETWEEN;
        let next = start + switcher;
        if form == 3 {
            put(FINDER_ICON, last - own[FINDER_ICON], own[FINDER_ICON]);
        } else if self.has[FINDER] {
            let left = last - next;
            let spare = PICTURE + BETWEEN;
            let draws = self.has[DRAWING] && form == 0 && left >= spare + LEAST;
            let spare = if draws { spare } else { 0.0 };
            let width = (left - spare).max(left * 0.6).clamp(LEAST, SEARCH);
            let width = width.min(left);
            // Arama çalışma alanının ortasında durur, yer yetmezse komşularına dayanır.
            // The search stands in the middle of the workspace; if there is not enough room it
            // leans on its neighbors.
            let middle = f32::midpoint(from, to) - width / 2.0;
            let at = middle.min(last - width).max(next);
            put(FINDER, at, width);
            last = at - BETWEEN;
        }
        // Yarısı sığmayan çizim kesik bir leke gibi durur, bu yüzden hiç çizilmez.
        // A drawing of which half does not fit looks like a cut stain, so it is not drawn at all.
        let room = (last - next).min(PICTURE);
        if form == 0 && room >= PICTURE / 2.0 {
            put(DRAWING, next, room);
        }
        places
    }
}

/// Son yerleşimde görünen parçalar.\
/// The parts seen in the last layout.
#[derive(Default)]
struct Seen([bool; COUNT]);

impl Seen {
    fn of(tree: &Tree) -> [bool; COUNT] {
        tree.state.downcast_ref::<Self>().0
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Line<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Seen>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Seen::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let all = limits.max();
        let mut nodes = vec![layout::Node::default(); COUNT];
        let mut own = [0.0; COUNT];
        let mut lay = |parts: &mut [Element<'_, Message>; COUNT], part: usize, width: f32| {
            let limits = layout::Limits::new(Size::ZERO, Size::new(width, all.height));
            let content = parts[part].as_widget_mut();
            content.layout(&mut tree.children[part], renderer, &limits)
        };
        for part in (0..COUNT).filter(|part| !matches!(*part, DRAWING | FINDER)) {
            if self.has[part] {
                nodes[part] = lay(&mut self.parts, part, f32::INFINITY);
                own[part] = nodes[part].size().width;
            }
        }
        let places = self.places(all.width, &own);
        for (part, place) in places.into_iter().enumerate() {
            let Some((at, width)) = place else {
                nodes[part] = layout::Node::default();
                continue;
            };
            if matches!(part, DRAWING | FINDER) {
                nodes[part] = lay(&mut self.parts, part, width);
            }
            let node = std::mem::take(&mut nodes[part]);
            let x = if self.rtl { all.width - at - width } else { at };
            let y = (all.height - node.size().height) / 2.0;
            nodes[part] = node.move_to(Point::new(x, y));
        }
        let seen: &mut Seen = tree.state.downcast_mut();
        seen.0 = places.map(|place| place.is_some());
        layout::Node::with_children(all, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let seen = Seen::of(tree);
        operation.traverse(&mut |operation| {
            let parts = self.parts.iter_mut().zip(&mut tree.children);
            let parts = parts.zip(layout.children()).zip(seen);
            for (((part, tree), layout), _) in parts.filter(|(_, seen)| *seen) {
                let part = part.as_widget_mut();
                part.operate(tree, layout, renderer, operation);
            }
        });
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
        let seen = Seen::of(tree);
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        let parts = parts.zip(layout.children()).zip(seen);
        for (((part, tree), layout), _) in parts.filter(|(_, seen)| *seen) {
            part.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let parts = self.parts.iter().zip(&tree.children);
        let parts = parts.zip(layout.children()).zip(Seen::of(tree));
        let parts = parts.filter(|(_, seen)| *seen);
        let hands = parts.map(|(((part, tree), layout), _)| {
            let part = part.as_widget();
            part.mouse_interaction(tree, layout, cursor, viewport, renderer)
        });
        hands.max().unwrap_or_default()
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
        let parts = self.parts.iter().zip(&tree.children);
        let parts = parts.zip(layout.children()).zip(Seen::of(tree));
        for (((part, tree), layout), _) in parts.filter(|(_, seen)| *seen) {
            let part = part.as_widget();
            part.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let seen = Seen::of(tree);
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        let parts = parts.zip(layout.children()).zip(seen);
        let open = parts.filter(|(_, seen)| *seen);
        let open = open.filter_map(|(((part, tree), layout), _)| {
            let part = part.as_widget_mut();
            part.overlay(tree, layout, renderer, viewport, translation)
        });
        let open: Vec<_> = open.collect();
        (!open.is_empty()).then(|| overlay::Group::with_children(open).overlay())
    }
}

/// Boş yer.\
/// An empty place.
pub(crate) fn nothing<'a, Message: 'a>() -> Element<'a, Message> {
    space().into()
}
