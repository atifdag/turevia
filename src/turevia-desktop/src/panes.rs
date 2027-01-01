//! Sayfanın yanında ve altında açılan, kenarı sürüklenen panel.\
//! The panel that opens beside and below the page and whose edge is dragged.

use accesskit::Role;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::widget::container;
use iced::{Border, Element, Event, Length, Point, Rectangle, Size, Theme, Vector, mouse};
use turevia_messages::Words;
use turevia_shell::Panel;
use turevia_theme::{Icon, size};

use crate::Button;
use crate::edge::{Grab, Place, Side, edge};
use crate::part::Part;
use crate::ui::{Ui, paint};

/// Sayfa ile panel arasındaki, kenarın tutulduğu yer.\
/// The place between the page and the panel where the edge is held.
const EDGE: f32 = size::GAP * 1.5;

/// Panelin başlığının yüksekliği.\
/// The height of the heading of the panel.
pub(crate) const HEAD: f32 = 52.0;

/// Yan panel bundan dar yerde sayfanın altına iner.\
/// In a place narrower than this the side panel goes below the page.
const NARROW: f32 = 640.0;

/// Yan panelin alandan alabileceği en büyük pay.\
/// The largest share of the area a side panel can take.
const MOST: f32 = 0.6;

type OnChange<'a, Message> = Box<dyn Fn(Panel) -> Message + 'a>;

/// Sayfa ve yanındaki panel. Kenar sürüklenir, çift tıklayınca ilk boyutuna döner; odaktayken
/// oklarla yürür ve Enter ile kapanır.\
/// The page and the panel beside it. The edge is dragged, and a double click returns it to its first
/// size; while it has the focus it moves with the arrows and closes with Enter.
///
/// ```
/// use turevia_desktop::{PanelView, Ui};
/// use turevia_messages::Words;
/// use turevia_shell::Panel;
///
/// fn record<'a>(ui: &Ui, panel: Panel) -> iced::Element<'a, Panel> {
///     let words = Words::of(&ui.locale);
///     let page = ui.text(words.choose_mail);
///     let details = ui.text(words.no_records);
///     PanelView::new(ui, words.details, panel, |panel| panel, page, details).into()
/// }
/// ```
pub struct PanelView<'a, Message> {
    ui: Ui,
    label: String,
    panel: Panel,
    below: bool,
    on_change: OnChange<'a, Message>,
    page: Element<'a, Message>,
    content: Element<'a, Message>,
}

impl<'a, Message: Clone + 'a> PanelView<'a, Message> {
    /// Sayfayı ve panelin içini kurar. Panelin boyutunu uygulama tutar; `on_change` yeni hâlini
    /// verir.\
    /// Sets up the page and the inside of the panel. The app keeps the size of the panel;
    /// `on_change` gives its new state.
    pub fn new(
        ui: &Ui,
        label: impl Into<String>,
        panel: Panel,
        on_change: impl Fn(Panel) -> Message + 'a,
        page: impl Into<Element<'a, Message>>,
        content: impl Into<Element<'a, Message>>,
    ) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            panel,
            below: false,
            on_change: Box::new(on_change),
            page: page.into(),
            content: content.into(),
        }
    }

    /// Panel yanda değil altta durur.\
    /// The panel is at the bottom, not at the side.
    #[must_use]
    pub fn below(mut self) -> Self {
        self.below = true;
        self
    }

    const fn side(&self) -> Side {
        if self.below { Side::Below } else { Side::End }
    }

    fn drawn(self) -> Panes<'a, Message> {
        let ui = self.ui;
        let colors = *ui.colors();
        let side = self.side();
        let edge = edge(&ui, side, &self.label, self.panel, &self.on_change);
        let open = self.panel.is_open();
        let mut closed = self.panel;
        closed.toggle();
        let close = Button::only_icon(&ui, Icon::Close, Words::of(&ui.locale).close);
        let close = close.on_press((self.on_change)(closed));
        let title = ui
            .strong_text(self.label.clone())
            .size(16)
            .color(paint(ui.heading()));
        let head = ui.row(vec![ui.filling(title), close.into()]);
        let (start, end) = (size::GAP * 2.0, size::GAP);
        let (left, right) = if ui.rtl() { (end, start) } else { (start, end) };
        let head = container(head).center_y(HEAD).padding(iced::Padding {
            left,
            right,
            ..iced::Padding::ZERO
        });
        let inside = container(self.content).width(Length::Fill);
        let inside = inside.padding(iced::Padding {
            top: size::GAP / 2.0,
            right: start,
            bottom: start,
            left: start,
        });
        let inside: Element<'a, Message> = if self.below {
            ui.bare_scroll(inside).height(Length::Fill).into()
        } else {
            inside.into()
        };
        let body = ui.column(vec![head.into(), inside]).spacing(0);
        let body = container(body).padding(1).clip(true);
        let height = if self.below {
            Length::Fill
        } else {
            Length::Shrink
        };
        let body = body.width(Length::Fill).height(height).style(move |_| {
            container::background(paint(colors.surface)).border(Border {
                color: paint(colors.line),
                width: 1.0,
                radius: size::PANEL_RADIUS.into(),
            })
        });
        let part = Part::new(Role::Region, self.label, body);
        Panes {
            page: self.page,
            open: open.then(|| [edge, part.into()]),
            panel: self.panel,
            below: self.below,
            rtl: ui.rtl(),
            mark: paint(colors.accent),
            on_change: self.on_change,
        }
    }
}

struct Panes<'a, Message> {
    page: Element<'a, Message>,
    /// Kenar ve panel.\
    /// The edge and the panel.
    open: Option<[Element<'a, Message>; 2]>,
    panel: Panel,
    below: bool,
    rtl: bool,
    mark: iced::Color,
    on_change: OnChange<'a, Message>,
}

#[derive(Default)]
struct State {
    grab: Grab,
    /// Panel dar olduğu için sayfanın altına indi mi?\
    /// Has the panel gone below the page because the place is narrow?
    stacked: bool,
}

impl<Message> Panes<'_, Message> {
    fn place(&self, state: &State, layout: Layout<'_>) -> Place {
        let mut parts = layout.children().skip(1);
        let edge = parts.next().filter(|_| !state.stacked);
        let own = parts.next().map(|panel| panel.bounds().size());
        let own = own.unwrap_or_default();
        Place {
            side: if self.below { Side::Below } else { Side::End },
            area: layout.bounds(),
            edge: edge.map(|edge| edge.bounds()),
            own: if self.below { own.height } else { own.width },
            rtl: self.rtl,
        }
    }

    fn all(&self) -> Vec<&Element<'_, Message>> {
        let mut all = vec![&self.page];
        all.extend(self.open.iter().flatten());
        all
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Panes<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        let all = self.all();
        all.into_iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.all());
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "panelin boyutu f32'ye kayıpsız sığar"
    )]
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let room = limits.max();
        let wide = |width: f32| {
            let size = Size::new(width, room.height);
            layout::Limits::new(Size::new(width, 0.0), size)
        };
        let page = self.page.as_widget_mut();
        let Some([_, panel]) = &mut self.open else {
            let page = page.layout(&mut tree.children[0], renderer, &wide(room.width));
            return layout::Node::with_children(page.size(), vec![page]);
        };
        let state: &mut State = tree.state.downcast_mut();
        state.stacked = !self.below && room.width < NARROW;
        let own = self.panel.size() as f32;
        if self.below || state.stacked {
            let page = page.layout(&mut tree.children[0], renderer, &wide(room.width));
            let top = page.size().height;
            // Dar yerde kenar tutulmaz; panel içeriği kadar uzundur.
            // In a narrow place the edge is not held; the panel is as tall as its content.
            let height = if state.stacked { 0.0 } else { EDGE };
            let edge = layout::Node::new(Size::new(room.width, height));
            let limits = if state.stacked {
                wide(room.width)
            } else {
                let size = Size::new(room.width, own);
                layout::Limits::new(size, size)
            };
            let panel = panel.as_widget_mut();
            let panel = panel.layout(&mut tree.children[2], renderer, &limits);
            let size = Size::new(room.width, top + EDGE + panel.size().height);
            let children = vec![
                page,
                edge.move_to(Point::new(0.0, top)),
                panel.move_to(Point::new(0.0, top + EDGE)),
            ];
            return layout::Node::with_children(size, children);
        }
        let own = own.min(room.width * MOST);
        let left = room.width - own - EDGE;
        let page = page.layout(&mut tree.children[0], renderer, &wide(left));
        let panel = panel.as_widget_mut();
        let panel = panel.layout(&mut tree.children[2], renderer, &wide(own));
        let height = page.size().height.max(panel.size().height);
        let edge = layout::Node::new(Size::new(EDGE, height));
        let places = if self.rtl {
            [own + EDGE, own, 0.0]
        } else {
            [0.0, left, left + EDGE]
        };
        let children = [page, edge, panel].into_iter().zip(places);
        let children = children.map(|(node, x)| node.move_to(Point::new(x, 0.0)));
        layout::Node::with_children(Size::new(room.width, height), children.collect())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let stacked = tree.state.downcast_ref::<State>().stacked;
        operation.traverse(&mut |operation| {
            let mut parts = vec![&mut self.page];
            parts.extend(self.open.iter_mut().flatten());
            let parts = parts.into_iter().zip(&mut tree.children);
            for (at, ((part, tree), layout)) in parts.zip(layout.children()).enumerate() {
                // Tutulamayan kenar Tab durağı değildir.
                // An edge that cannot be held is not a Tab stop.
                if at != 1 || !stacked {
                    let part = part.as_widget_mut();
                    part.operate(tree, layout, renderer, operation);
                }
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
        let mut parts = vec![&mut self.page];
        parts.extend(self.open.iter_mut().flatten());
        let parts = parts.into_iter().zip(&mut tree.children);
        for ((part, tree), layout) in parts.zip(layout.children()) {
            part.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let place = self.place(tree.state.downcast_ref(), layout);
        let state: &mut State = tree.state.downcast_mut();
        let changed = state.grab.update(event, cursor, &place, self.panel, shell);
        if let Some(panel) = changed {
            shell.publish((self.on_change)(panel));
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
        let state: &State = tree.state.downcast_ref();
        let place = self.place(state, layout);
        if state.grab.is_held() || place.edge.is_some_and(|edge| cursor.is_over(edge)) {
            return place.side.cursor();
        }
        let parts = self.all().into_iter().zip(&tree.children);
        let parts = parts.zip(layout.children());
        parts
            .map(|((part, tree), layout)| {
                let part = part.as_widget();
                part.mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
        let parts = self.all().into_iter().zip(&tree.children);
        for ((part, tree), layout) in parts.zip(layout.children()) {
            let part = part.as_widget();
            part.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
        let state: &State = tree.state.downcast_ref();
        let place = self.place(state, layout);
        state.grab.draw(renderer, cursor, &place, self.mark);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let mut parts = vec![&mut self.page];
        parts.extend(self.open.iter_mut().flatten());
        let parts = parts.into_iter().zip(&mut tree.children);
        let open = parts
            .zip(layout.children())
            .filter_map(|((part, tree), layout)| {
                let part = part.as_widget_mut();
                part.overlay(tree, layout, renderer, viewport, translation)
            });
        let open: Vec<_> = open.collect();
        (!open.is_empty()).then(|| overlay::Group::with_children(open).overlay())
    }
}

impl<'a, Message: Clone + 'a> From<PanelView<'a, Message>> for Element<'a, Message> {
    fn from(own: PanelView<'a, Message>) -> Self {
        Element::new(own.drawn())
    }
}
