//! Açık liste ve aranan yazı gibi, uygulamayı ilgilendirmeyen durumu kendi tutan parça.\
//! A part that keeps its own state, such as an open list or a typed search, which does not concern
//! the app.

use std::cell::RefCell;

use iced::advanced::widget::operation::{Outcome, focusable};
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, clipboard, layout, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Theme, Vector, mouse, window};

use crate::focus::{Enter, Go, Reveal, show};

type Start<'a, S> = Box<dyn Fn() -> S + 'a>;
type View<'a, S, E> = Box<dyn Fn(&S) -> Element<'a, E> + 'a>;
type Update<'a, S, E, M> = dyn Fn(&mut S, E, &mut Vec<M>) -> Wish + 'a;

/// Ekran yeniden çizilince yapılacak iş.\
/// What to do once the screen has been drawn again.
#[derive(Debug, Clone, Default)]
pub(crate) struct Wish {
    /// Odağın gideceği yer.\
    /// Where the focus goes.
    pub focus: Option<Id>,
    /// Kaydırma alanı ve onun içinde görünmesi gereken satırın yeri ile yüksekliği.\
    /// The scroll area, and the place and height of the row that must be seen inside it.
    pub show: Option<(Id, Rectangle)>,
    /// Odağın gittiği yer, içindeki kaydırma alanlarında görünür kılınsın mı?\
    /// Is the place the focus goes to made visible in the scroll areas inside?
    pub see: bool,
    /// Odağın gideceği yerin, içerikteki odaklanabilen öğeler arasındaki sırası.\
    /// The order of the place the focus goes to among the focusable items of the content.
    pub order: Option<usize>,
    /// Odak, bu kimlikteki öğenin içindeki ilk durağa gider.\
    /// The focus goes to the first stop inside the item with this identity.
    pub enter: Option<Id>,
    /// Panoya kopyalanacak yazı.\
    /// The text to copy to the clipboard.
    pub copy: Option<String>,
}

impl Wish {
    pub(crate) const NONE: Self = Self {
        focus: None,
        show: None,
        see: false,
        order: None,
        enter: None,
        copy: None,
    };

    pub(crate) fn focus(id: Id) -> Self {
        Self {
            focus: Some(id),
            ..Self::NONE
        }
    }

    /// Odağı verir ve odaklananı görünür kılar.\
    /// Gives the focus and makes what is focused visible.
    pub(crate) fn seen(id: Id) -> Self {
        Self {
            focus: Some(id),
            see: true,
            ..Self::NONE
        }
    }

    /// Odağı, daha önce bulunduğu sıraya geri verir.\
    /// Gives the focus back to the order it was at before.
    pub(crate) fn back(order: Option<usize>) -> Self {
        Self {
            order,
            ..Self::NONE
        }
    }

    /// Odağı öğenin içine sokar.\
    /// Takes the focus into the item.
    pub(crate) fn enter(id: Id) -> Self {
        Self {
            enter: Some(id),
            ..Self::NONE
        }
    }

    pub(crate) fn show(id: Id, top: f32, height: f32) -> Self {
        let place = Rectangle {
            y: top,
            height,
            ..Rectangle::default()
        };
        Self::reveal(id, place)
    }

    /// Kayan alanın içindeki bu yeri görünür kılar.\
    /// Makes this place inside the scrolling area visible.
    pub(crate) fn reveal(id: Id, place: Rectangle) -> Self {
        Self {
            show: Some((id, place)),
            ..Self::NONE
        }
    }

    pub(crate) fn copy(text: String) -> Self {
        Self {
            copy: Some(text),
            ..Self::NONE
        }
    }

    fn is_none(&self) -> bool {
        let walks = self.focus.is_some() || self.order.is_some() || self.enter.is_some();
        !walks && self.show.is_none() && self.copy.is_none()
    }

    fn run(&self, mut operate: impl FnMut(&mut dyn Operation)) {
        if let Some(id) = &self.focus {
            operate(&mut focusable::focus::<()>(id.clone()));
        }
        if let Some(order) = self.order {
            operate(&mut Go::to(order));
        }
        if let Some(id) = &self.enter {
            let mut enter = Enter::new(id.clone());
            operate(&mut enter);
            if let Some(order) = enter.to() {
                operate(&mut Go::to(order));
            }
        }
        if self.see {
            let mut find = show();
            operate(&mut find);
            if let Outcome::Chain(mut scroll) = find.finish() {
                operate(scroll.as_mut());
            }
        }
        if let Some((id, place)) = &self.show {
            operate(&mut Reveal {
                id: id.clone(),
                place: *place,
            });
        }
    }
}

/// Bir kez çizilen içerik. Durumunu kendi tutan parça, uygulamanın verdiği hazır içeriği buradan
/// alır; ekran her kurulduğunda içerik yeniden verilir.\
/// Content that is drawn once. A part that keeps its own state takes the ready content given by the
/// app from here; the content is given again each time the screen is built.
pub(crate) struct Once<T>(RefCell<Option<T>>);

impl<T> Once<T> {
    pub(crate) fn new(content: T) -> Self {
        Self(RefCell::new(Some(content)))
    }

    pub(crate) fn take(&self) -> T {
        let content = self.0.borrow_mut().take();
        content.expect("ekran her kurulduğunda bir kez çizilen içerik")
    }
}

impl<M> Once<Element<'_, M>> {
    /// İçeriğin satırda tuttuğu en.\
    /// The width the content takes in a row.
    pub(crate) fn width(&self) -> Length {
        let content = self.0.borrow();
        let size = content.as_ref().map(|content| content.as_widget().size());
        size.map_or(Length::Shrink, |size| size.width)
    }
}

struct Slot<S> {
    id: Option<Id>,
    state: S,
    wish: Wish,
    /// Durum, içerik kurulduktan sonra değişti mi? Odağın gideceği yer daha kurulmamış olabilir;
    /// istek, içerik yeniden kurulana kadar bekler.\
    /// Did the state change after the content was built? The place the focus goes to may not have
    /// been built yet; the wish waits until the content is built again.
    stale: bool,
}

/// `start` ilk durumu, `view` o durumun görünüşünü, `update` olayın durumda ve uygulamada yaptığını
/// verir.\
/// `start` gives the first state, `view` how that state looks, and `update` what an event does to
/// the state and to the app.
pub(crate) struct Local<'a, S, E, M> {
    id: Option<Id>,
    start: Start<'a, S>,
    view: View<'a, S, E>,
    update: Box<Update<'a, S, E, M>>,
    content: RefCell<Option<Element<'a, E>>>,
    width: Length,
}

impl<'a, S, E, M> Local<'a, S, E, M> {
    /// Kimliği değişen parça ilk durumundan başlar; aynı yere gelen başka alan öncekinin
    /// durumunu devralmaz.\
    /// A part whose identity changes begins from its first state; another field that comes to the
    /// same place does not take over the state of the one before.
    pub(crate) fn new(
        id: Option<Id>,
        start: impl Fn() -> S + 'a,
        view: impl Fn(&S) -> Element<'a, E> + 'a,
        update: impl Fn(&mut S, E, &mut Vec<M>) -> Wish + 'a,
    ) -> Self {
        Self {
            id,
            start: Box::new(start),
            view: Box::new(view),
            update: Box::new(update),
            content: RefCell::new(None),
            width: Length::Fill,
        }
    }

    /// Satırda bu eni tutar.\
    /// It takes this width in a row.
    pub(crate) fn width(mut self, width: Length) -> Self {
        self.width = width;
        self
    }

    /// Satırda içeriği kadar yer tutar.\
    /// It takes as much room in a row as its content.
    pub(crate) fn hug(mut self) -> Self {
        self.width = Length::Shrink;
        self
    }
}

/// Olayları duruma işler; uygulamanın iletilerini yollar ve ekranı yeniden kurdurur.\
/// Works the events into the state, sends the app's messages and has the screen built again.
fn carry<S, E, M>(
    slot: &mut Slot<S>,
    update: &Update<'_, S, E, M>,
    events: Vec<E>,
    shell: &mut Shell<'_, M>,
) {
    if events.is_empty() {
        return;
    }
    slot.stale = true;
    let mut out = Vec::new();
    for event in events {
        let wish = update(&mut slot.state, event, &mut out);
        slot.wish.focus = wish.focus.or(slot.wish.focus.take());
        slot.wish.show = wish.show.or(slot.wish.show.take());
        slot.wish.see |= wish.see;
        slot.wish.order = wish.order.or(slot.wish.order.take());
        slot.wish.enter = wish.enter.or(slot.wish.enter.take());
        slot.wish.copy = wish.copy.or(slot.wish.copy.take());
    }
    for message in out {
        shell.publish(message);
    }
    shell.invalidate_widgets();
    shell.request_redraw();
}

/// İçerideki öğenin isteklerini dışarıya aktarır.\
/// Passes the requests of the item inside to the outside.
fn pass<E, M>(own: &Shell<'_, E>, shell: &mut Shell<'_, M>) {
    if own.is_event_captured() {
        shell.capture_event();
    }
    if own.is_layout_invalid() {
        shell.invalidate_layout();
    }
    if own.are_widgets_invalid() {
        shell.invalidate_widgets();
    }
    shell.request_redraw_at(own.redraw_request());
    shell.request_input_method(own.input_method());
}

impl<'a, S: 'static, E: 'a, M> Widget<M, Theme, iced::Renderer> for Local<'a, S, E, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Slot<S>>()
    }

    fn state(&self) -> tree::State {
        // İçerik aynı durumdan kurulur; `start` her çağrıda başka kimlikler verebilir.
        // The content is built from the same state; `start` may give other identities at each call.
        let state = (self.start)();
        *self.content.borrow_mut() = Some((self.view)(&state));
        tree::State::new(Slot {
            id: self.id.clone(),
            state,
            wish: Wish::NONE,
            stale: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        let content = self.content.borrow();
        vec![Tree::new(content.as_ref().expect("kurulmuş içerik"))]
    }

    fn diff(&self, tree: &mut Tree) {
        if tree.state.downcast_ref::<Slot<S>>().id != self.id {
            tree.state = self.state();
            tree.children = self.children();
            return;
        }
        // Pencere boyutlanınca Iced aynı ekranı ikinci kez kurar; içerik o zaman hazırdır.
        // When the window is resized Iced sets up the same screen a second time; the content is
        // ready then.
        let slot: &mut Slot<S> = tree.state.downcast_mut();
        slot.stale = false;
        let mut content = self.content.borrow_mut();
        let content = content.get_or_insert_with(|| (self.view)(&slot.state));
        tree.children[0].diff(&*content);
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.get_mut().as_mut().expect("kurulmuş içerik");
        let content = content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.get_mut().as_mut().expect("kurulmuş içerik");
        let content = content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        let slot: &mut Slot<S> = tree.state.downcast_mut();
        let content = self.content.get_mut().as_mut().expect("kurulmuş içerik");
        let content = content.as_widget_mut();
        if draws(event) && !slot.stale && !slot.wish.is_none() {
            let mut wish = std::mem::take(&mut slot.wish);
            if let Some(text) = wish.copy.take() {
                clipboard.write(clipboard::Kind::Standard, text);
            }
            wish.run(|operation| {
                content.operate(&mut tree.children[0], layout, renderer, operation);
            });
            shell.request_redraw();
        }
        let mut events = Vec::new();
        let mut own = Shell::new(&mut events);
        if shell.is_event_captured() {
            own.capture_event();
        }
        content.update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            &mut own,
            viewport,
        );
        pass(&own, shell);
        carry(slot, &self.update, events, shell);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let content = self.content.borrow();
        let content = content.as_ref().expect("kurulmuş içerik").as_widget();
        content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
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
        let content = self.content.borrow();
        let content = content.as_ref().expect("kurulmuş içerik").as_widget();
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

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, iced::Renderer>> {
        let content = self.content.get_mut().as_mut().expect("kurulmuş içerik");
        let content = content.as_widget_mut();
        let inner = content.overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )?;
        Some(overlay::Element::new(Box::new(Above {
            inner,
            slot: tree.state.downcast_mut::<Slot<S>>(),
            update: &*self.update,
        })))
    }
}

fn draws(event: &Event) -> bool {
    matches!(event, Event::Window(window::Event::RedrawRequested(_)))
}

/// İçeriğin üstünde açılan yüzey.\
/// The surface that opens above the content.
struct Above<'b, S, E, M> {
    inner: overlay::Element<'b, E, Theme, iced::Renderer>,
    slot: &'b mut Slot<S>,
    update: &'b Update<'b, S, E, M>,
}

impl<S, E, M> overlay::Overlay<M, Theme, iced::Renderer> for Above<'_, S, E, M> {
    fn layout(&mut self, renderer: &iced::Renderer, window: Size) -> layout::Node {
        self.inner.as_overlay_mut().layout(renderer, window)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let inner = self.inner.as_overlay();
        inner.draw(renderer, theme, style, layout, cursor);
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let inner = self.inner.as_overlay_mut();
        inner.operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
    ) {
        let inner = self.inner.as_overlay_mut();
        // İsteği içerik siler; bu olay ona yüzeyden sonra gelir.
        // The content clears the wish; this event reaches it after the surface.
        if draws(event) && !self.slot.stale {
            let wish = &self.slot.wish;
            wish.run(|operation| inner.operate(layout, renderer, operation));
        }
        let mut events = Vec::new();
        let mut own = Shell::new(&mut events);
        if shell.is_event_captured() {
            own.capture_event();
        }
        inner.update(event, layout, cursor, renderer, clipboard, &mut own);
        pass(&own, shell);
        carry(self.slot, self.update, events, shell);
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let inner = self.inner.as_overlay();
        inner.mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &iced::Renderer,
    ) -> Option<overlay::Element<'c, M, Theme, iced::Renderer>> {
        let inner = self.inner.as_overlay_mut().overlay(layout, renderer)?;
        Some(overlay::Element::new(Box::new(Above {
            inner,
            slot: self.slot,
            update: self.update,
        })))
    }

    fn index(&self) -> f32 {
        self.inner.as_overlay().index()
    }
}

impl<'a, S: 'static, E: 'a, M: 'a> From<Local<'a, S, E, M>> for Element<'a, M> {
    fn from(own: Local<'a, S, E, M>) -> Self {
        Element::new(own)
    }
}
