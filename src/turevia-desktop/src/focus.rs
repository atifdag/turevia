//! Tab ile gezinme ve odağı görünür tutma.\
//! Moving with Tab and keeping the focus visible.

use std::any::Any;

use iced::advanced::widget::operation::scrollable::AbsoluteOffset;
use iced::advanced::widget::operation::{Focusable, Outcome, Scrollable, focusable};
use iced::advanced::widget::{Id, Operation, operate};
use iced::keyboard::{self, Key, key::Named};
use iced::{Rectangle, Subscription, Task, Vector};

/// Tab tuşuna basılınca haber verir; Shift ile basılmışsa `true` gelir. Gelen değer [`tab`]
/// işlevine verilir.\
/// Tells when the Tab key is pressed; `true` arrives if Shift was held. The value is passed to the
/// [`tab`] function.
pub fn tabs() -> Subscription<bool> {
    keyboard::listen().filter_map(|event| match event {
        keyboard::Event::KeyPressed {
            key: Key::Named(Named::Tab),
            modifiers,
            ..
        } if !modifiers.command() && !modifiers.alt() => Some(modifiers.shift()),
        _ => None,
    })
}

/// Odağı sıradaki öğeye, `back` doğruysa öncekine verir ve öğeyi görünür kılar. Son öğeden sonra
/// ilkine dönülür.\
/// Gives the focus to the next item, or to the previous one if `back` is true, and makes the item
/// visible. After the last item it goes back to the first one.
pub fn tab<T: Send + 'static>(back: bool) -> Task<T> {
    let step: Task<()> = operate(Step {
        back,
        look: Go::away(),
    });
    step.chain(operate(show())).discard()
}

/// Klavye odağını verilen kimlikteki öğeye götürür ve onu görünür kılar.\
/// Takes the keyboard focus to the item with the given identity and makes it visible.
pub fn focus<T: Send + 'static>(id: impl Into<Id>) -> Task<T> {
    let go: Task<()> = operate(focusable::focus(id.into()));
    go.chain(operate(show())).discard()
}

/// Odaktaki öğeyi, içinde bulunduğu kaydırma alanlarında görünür kılan iş.\
/// The operation that makes the focused item visible inside the scroll areas around it.
pub(crate) fn show() -> impl Operation {
    Find::default()
}

/// Bir kaydırma alanının sırası ve odağın görünmesi için gereken kayma.\
/// The order of a scroll area and the shift needed for the focus to be seen.
type Move = (usize, Vector);

#[derive(Default)]
struct Find {
    count: usize,
    /// İçinde bulunulan alanlar, dıştan içe: sırası ve görünen yeri.\
    /// The areas we are in, from the outside in: their order and visible place.
    inside: Vec<(usize, Rectangle)>,
    entered: Option<(usize, Rectangle)>,
    moves: Vec<Move>,
}

impl Operation for Find {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let entered = self.entered.take();
        self.inside.extend(entered);
        operate(self);
        self.entered = None;
        if entered.is_some() {
            self.inside.pop();
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        _content: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.entered = Some((self.count, bounds + translation));
        self.count += 1;
    }

    fn focusable(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if !state.is_focused() {
            return;
        }
        // Dıştaki alan, içtekinin kendisini görünür kılar.
        // The outer area makes the inner one itself visible.
        let mut target = bounds;
        for (index, seen) in self.inside.iter().rev() {
            let by = Vector::new(
                missing(target.x, target.width, seen.x, seen.width),
                missing(target.y, target.height, seen.y, seen.height),
            );
            if by != Vector::ZERO {
                self.moves.push((*index, by));
            }
            target = *seen;
        }
    }

    fn finish(&self) -> Outcome<()> {
        if self.moves.is_empty() {
            Outcome::None
        } else {
            Outcome::Chain(Box::new(Scroll {
                count: 0,
                moves: self.moves.clone(),
            }))
        }
    }
}

/// Öğenin tamamının görünmesi için gereken kayma; sığmayan öğenin başı görünür.\
/// The shift needed for the whole item to be seen; an item that does not fit shows its beginning.
fn missing(start: f32, length: f32, seen: f32, room: f32) -> f32 {
    if start < seen || length > room {
        start - seen
    } else {
        (start + length - seen - room).max(0.0)
    }
}

struct Scroll {
    count: usize,
    moves: Vec<Move>,
}

impl Operation for Scroll {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        _translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        for (_, by) in self.moves.iter().filter(|one| one.0 == self.count) {
            state.scroll_by(AbsoluteOffset { x: by.x, y: by.y }, bounds, content);
        }
        self.count += 1;
    }
}

/// Odağın yerini bulup bir adım götüren iş.\
/// The operation that finds where the focus is and takes it one step.
struct Step {
    back: bool,
    look: Go,
}

impl Operation for Step {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        self.look.focusable(id, bounds, state);
    }

    fn finish(&self) -> Outcome<()> {
        let count = self.look.count;
        let to = match (self.look.was, self.back) {
            _ if count == 0 => return Outcome::None,
            (None, false) => 0,
            (None, true) => count - 1,
            (Some(was), false) => (was + 1) % count,
            (Some(was), true) => (was + count - 1) % count,
        };
        Outcome::Chain(Box::new(Go::to(to)))
    }
}

/// Odağı verilen sıradaki öğeye götüren iş; öteki öğeler odağı bırakır.\
/// The operation that takes the focus to the item in the given order; the other items let go of the
/// focus.
pub(crate) struct Go {
    to: Option<usize>,
    /// Gezilen öğe sayısı.\
    /// The number of items walked.
    pub count: usize,
    /// Odağın bulunduğu sıra.\
    /// The order the focus was at.
    pub was: Option<usize>,
}

impl Go {
    pub(crate) const fn to(order: usize) -> Self {
        Self {
            to: Some(order),
            count: 0,
            was: None,
        }
    }

    /// Odağı bütün öğelerden kaldırır.\
    /// Takes the focus away from all items.
    pub(crate) const fn away() -> Self {
        Self {
            to: None,
            count: 0,
            was: None,
        }
    }
}

impl Operation for Go {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            self.was = Some(self.count);
        }
        if self.to == Some(self.count) {
            state.focus();
        } else {
            state.unfocus();
        }
        self.count += 1;
    }
}

/// Odaktaki kaydırma alanını tuşla kaydıran iş. Yalnız ilk alan kayar.\
/// The operation that scrolls the focused scroll area by key. Only the first area scrolls.
pub(crate) struct Push {
    pub key: Named,
    pub done: bool,
}

impl Push {
    /// Tuş kaydırma tuşu mu?\
    /// Is the key a scrolling key?
    pub(crate) fn accepts(key: Named) -> bool {
        matches!(
            key,
            Named::ArrowUp
                | Named::ArrowDown
                | Named::ArrowLeft
                | Named::ArrowRight
                | Named::PageUp
                | Named::PageDown
                | Named::Home
                | Named::End
        )
    }
}

impl Operation for Push {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if !self.done {
            operate(self);
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        _translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        const LINE: f32 = 40.0;
        let page = bounds.height * 0.9;
        let (x, y) = match self.key {
            Named::ArrowUp => (0.0, -LINE),
            Named::ArrowDown => (0.0, LINE),
            Named::ArrowLeft => (-LINE, 0.0),
            Named::ArrowRight => (LINE, 0.0),
            Named::PageUp => (0.0, -page),
            Named::PageDown => (0.0, page),
            Named::Home => (0.0, -content.height),
            _ => (0.0, content.height),
        };
        state.scroll_by(AbsoluteOffset { x, y }, bounds, content);
        self.done = true;
    }
}

/// Odağı, verilen kimlikteki öğenin içinde gelen ilk durağa götüren iş; içinde durak yoksa odak
/// yerinde kalır.\
/// The operation that takes the focus to the first stop inside the item with the given identity; if
/// there is no stop inside, the focus stays where it is.
pub(crate) struct Enter {
    id: Id,
    /// Sıradaki gezinti bu öğenin içidir.\
    /// The next walk is the inside of this item.
    found: bool,
    inside: bool,
    count: usize,
    to: Option<usize>,
}

impl Enter {
    pub(crate) const fn new(id: Id) -> Self {
        Self {
            id,
            found: false,
            inside: false,
            count: 0,
            to: None,
        }
    }

    /// Bulunan sıra.\
    /// The order that was found.
    pub(crate) const fn to(&self) -> Option<usize> {
        self.to
    }
}

impl Operation for Enter {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let before = self.inside;
        self.inside |= std::mem::take(&mut self.found);
        operate(self);
        self.inside = before;
    }

    fn custom(&mut self, id: Option<&Id>, _bounds: Rectangle, _state: &mut dyn Any) {
        self.found = id == Some(&self.id);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, _state: &mut dyn Focusable) {
        if self.inside && self.to.is_none() {
            self.to = Some(self.count);
        }
        self.count += 1;
    }
}

/// Odaktaki öğenin sırasını ve penceredeki yerini bulan iş.\
/// The operation that finds the order of the focused item and its place in the window.
#[derive(Default)]
pub(crate) struct Where {
    shift: Vector,
    next: Option<Vector>,
    count: usize,
    pub found: Option<(usize, Rectangle)>,
}

impl Operation for Where {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let before = self.shift;
        if let Some(scrolled) = self.next.take() {
            self.shift -= scrolled;
        }
        operate(self);
        (self.shift, self.next) = (before, None);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        _content: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.next = Some(translation);
    }

    fn focusable(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            self.found = Some((self.count, bounds + self.shift));
        }
        self.count += 1;
    }
}

/// Kaydırılan listede bir satırı görünür kılan iş.\
/// The operation that makes a row visible in a list that scrolls.
pub(crate) struct Reveal {
    pub id: Id,
    pub place: Rectangle,
}

impl Operation for Reveal {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content: Rectangle,
        translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        if id == Some(&self.id) {
            let place = self.place;
            let x = missing(place.x, place.width, translation.x, bounds.width);
            let y = missing(place.y, place.height, translation.y, bounds.height);
            state.scroll_by(AbsoluteOffset { x, y }, bounds, content);
        }
    }
}
