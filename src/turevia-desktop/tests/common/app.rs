//! Durumu olan küçük bir uygulamayı klavye, fare ve ekran okuyucuyla kullanan yardımcı.
//! The helper that uses a small app with a state, by keyboard, mouse and screen reader.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use accesskit::{Node, Role, TreeUpdate};
use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::{Element, Event, Point, Size, mouse, window};
use turevia_desktop::Ui;
use turevia_locale::Locale;

use super::{Screen, focused, ui};

/// Uygulamanın ekranı.
/// The screen of the app.
pub type Draw<State, Told> = for<'s> fn(&Ui, &'s State) -> Element<'s, Told>;

pub struct App<State, Told> {
    screen: Screen,
    pub locale: Locale,
    /// Hareket azaltılmış mı? Yerler ölçülürken ara hareket beklenmesin diye baştan öyledir.
    /// Is motion reduced? It is at first, so that the movement is not waited for while the places
    /// are measured.
    pub still: bool,
    pub shown: State,
    draw: Draw<State, Told>,
    /// Uygulama iletiyi durumuna işler.
    /// The app applies the message to its state.
    take: fn(&mut State, &Told),
    told: Rc<RefCell<Vec<Told>>>,
}

impl<State, Told: Clone + 'static> App<State, Told> {
    pub fn new(
        size: (f32, f32),
        shown: State,
        draw: Draw<State, Told>,
        take: fn(&mut State, &Told),
    ) -> Self {
        let mut screen = Screen::new();
        screen.size = Size::from(size);
        let mut app = Self {
            screen,
            locale: Locale::TURKISH,
            still: true,
            shown,
            draw,
            take,
            told: Rc::default(),
        };
        app.settle();
        app
    }

    fn with<R>(&mut self, act: impl FnOnce(&mut Screen, Element<'_, u8>) -> R) -> R {
        self.told.borrow_mut().clear();
        let told = Rc::clone(&self.told);
        let ui = Ui {
            still: self.still,
            ..ui(self.locale)
        };
        let view = (self.draw)(&ui, &self.shown).map(move |one| {
            told.borrow_mut().push(one);
            u8::try_from(told.borrow().len() - 1).expect("ileti sayısı")
        });
        act(&mut self.screen, view)
    }

    fn after(&mut self, messages: &[u8]) -> Vec<Told> {
        let all = self.told.borrow().clone();
        let told = messages.iter().map(|at| all[usize::from(*at)].clone());
        let told: Vec<_> = told.collect();
        for one in &told {
            (self.take)(&mut self.shown, one);
        }
        told
    }

    fn send(&mut self, event: Event) -> Vec<Told> {
        let messages = self.with(|screen, view| screen.send(view, event));
        let told = self.after(&messages);
        self.settle();
        told
    }

    /// Bekleyen odak ve yerleşim işleri iki çizimde biter.
    /// The waiting focus and layout work ends in two drawings.
    pub fn settle(&mut self) {
        for _ in 0..3 {
            let event = Event::Window(window::Event::RedrawRequested(Instant::now()));
            let messages = self.with(|screen, view| screen.send(view, event));
            self.after(&messages);
        }
    }

    pub fn key(&mut self, key: Named) -> Vec<Told> {
        self.press(Key::Named(key), Modifiers::empty(), None)
    }

    /// Ctrl veya Cmd ile bir harf.
    /// A letter with Ctrl or Cmd.
    pub fn command(&mut self, letter: &str) -> Vec<Told> {
        self.press(Key::Character(letter.into()), Modifiers::COMMAND, None)
    }

    pub fn write(&mut self, words: &str) {
        for letter in words.chars() {
            let letter = letter.to_string();
            let key = Key::Character(letter.as_str().into());
            self.press(key, Modifiers::empty(), Some(&letter));
        }
    }

    pub fn press(&mut self, key: Key, modifiers: Modifiers, text: Option<&str>) -> Vec<Told> {
        self.send(Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers,
            text: text.map(Into::into),
            repeat: false,
        }))
    }

    pub fn at(&mut self, event: mouse::Event, place: Point) -> Vec<Told> {
        let messages = self.with(|screen, view| screen.at(view, Event::Mouse(event), place));
        self.after(&messages)
    }

    pub fn click(&mut self, button: mouse::Button, place: Point) -> Vec<Told> {
        self.at(mouse::Event::CursorMoved { position: place }, place);
        let mut told = self.at(mouse::Event::ButtonPressed(button), place);
        told.extend(self.at(mouse::Event::ButtonReleased(button), place));
        self.settle();
        told
    }

    /// Fareyle bir yerden ötekine sürükler.
    /// Drags with the mouse from one place to the other.
    pub fn drag(&mut self, from: Point, to: Point) -> Vec<Told> {
        let left = mouse::Button::Left;
        self.at(mouse::Event::CursorMoved { position: from }, from);
        let mut told = self.at(mouse::Event::ButtonPressed(left), from);
        for place in [Point::new(from.x + 10.0, from.y + 10.0), to] {
            told.extend(self.at(mouse::Event::CursorMoved { position: place }, place));
            self.settle();
        }
        told.extend(self.at(mouse::Event::ButtonReleased(left), to));
        self.settle();
        told
    }

    pub fn read(&mut self) -> TreeUpdate {
        self.with(Screen::read)
    }

    /// Pencerenin boyu değişir.
    /// The size of the window changes.
    pub fn resize(&mut self, size: (f32, f32)) {
        self.screen.size = Size::from(size);
        self.settle();
    }

    /// Kurulmuş ekrana, yeniden istemeden yeni boyut verir.
    /// Gives the built screen a new size without asking for it again.
    pub fn relayout(&mut self, size: (f32, f32)) -> TreeUpdate {
        self.with(|screen, view| screen.resized(view, Size::from(size)))
    }

    pub fn focus(&mut self) -> String {
        focused(&self.read())
    }

    pub fn tab(&mut self) {
        self.with(Screen::tab);
        self.settle();
    }

    /// Adı verilen öğeye Tab ile gider.
    /// Goes to the item with the given name with Tab.
    pub fn go(&mut self, name: &str) {
        for _ in 0..40 {
            if self.focus() == name {
                return;
            }
            self.tab();
        }
        panic!("{name} odağı almadı");
    }

    /// Adı ve türü verilen öğe.
    /// The item with the given name and role.
    pub fn node(&mut self, role: Role, name: &str) -> Option<Node> {
        let tree = self.read();
        let mut nodes = tree.nodes.into_iter().map(|(_, node)| node);
        nodes.find(|node| node.role() == role && node.label() == Some(name))
    }

    pub fn middle(&mut self, role: Role, name: &str) -> Point {
        let place = self.node(role, name).and_then(|node| node.bounds());
        let place = place.unwrap_or_else(|| panic!("{name} bulunamadı"));
        let middle = |from: f64, to: f64| f64::midpoint(from, to) as f32;
        Point::new(middle(place.x0, place.x1), middle(place.y0, place.y1))
    }
}
