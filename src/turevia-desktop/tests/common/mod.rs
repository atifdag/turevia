//! Parçaların testlerinde ekranı bellekte açan yardımcı.
//! The helper that opens the screen in memory in the tests of the parts.

#[allow(dead_code)]
pub mod app;

use accesskit::{Node, NodeId, TreeUpdate};
use iced::advanced::clipboard;
use iced::advanced::renderer::Headless;
use iced::advanced::widget::operation::Outcome;
use iced::futures::StreamExt;
use iced::futures::executor::block_on;
use iced::keyboard::{Key, key::Named};
use iced::{Element, Event, Font, Pixels, Point, Size, mouse};
use iced_test::runtime::{Action, UserInterface, task, user_interface};
use turevia_desktop::{Ui, read, tab};
use turevia_locale::Locale;
use turevia_theme::Theme;

pub const WINDOW: Size = Size::new(600.0, 300.0);

/// Ekranı bellekte açar; durum iletiler arasında korunur.
/// Opens the screen in memory; the state is kept between messages.
pub struct Screen {
    renderer: iced::Renderer,
    cache: Option<user_interface::Cache>,
    pub size: Size,
}

impl Screen {
    pub fn new() -> Self {
        Self {
            renderer: block_on(<iced::Renderer as Headless>::new(
                Font::DEFAULT,
                Pixels(14.0),
                Some("tiny-skia"),
            ))
            .expect("çizici"),
            cache: Some(user_interface::Cache::default()),
            size: WINDOW,
        }
    }

    pub fn with<T>(
        &mut self,
        view: Element<'_, u8>,
        act: impl FnOnce(
            &mut UserInterface<'_, u8, iced::Theme, iced::Renderer>,
            &mut iced::Renderer,
        ) -> T,
    ) -> T {
        let cache = self.cache.take().expect("önceki durum");
        let mut ui = UserInterface::build(view, self.size, cache, &mut self.renderer);
        let result = act(&mut ui, &mut self.renderer);
        self.cache = Some(ui.into_cache());
        result
    }

    pub fn send(&mut self, view: Element<'_, u8>, event: Event) -> Vec<u8> {
        self.press(view, event, mouse::Cursor::Unavailable)
    }

    /// Olayı, fare verilen yerdeyken gönderir.
    /// Sends the event while the mouse is at the given place.
    #[allow(dead_code)]
    pub fn at(&mut self, view: Element<'_, u8>, event: Event, place: Point) -> Vec<u8> {
        self.press(view, event, mouse::Cursor::Available(place))
    }

    fn press(&mut self, view: Element<'_, u8>, event: Event, cursor: mouse::Cursor) -> Vec<u8> {
        self.with(view, |ui, renderer| {
            let mut messages = Vec::new();
            let _ = ui.update(
                &[event],
                cursor,
                renderer,
                &mut clipboard::Null,
                &mut messages,
            );
            messages
        })
    }

    #[allow(dead_code)]
    pub fn key(&mut self, view: Element<'_, u8>, key: Named) -> Vec<u8> {
        let press = iced_test::simulator::press_key(Key::Named(key), None);
        self.send(view, press)
    }

    /// Tab tuşunun işini çalıştırır.
    /// Runs the work of the Tab key.
    pub fn tab(&mut self, view: Element<'_, u8>) {
        self.with(view, |ui, renderer| {
            let mut work = task::into_stream(tab::<()>(false)).expect("iş");
            while let Some(action) = block_on(work.next()) {
                let Action::Widget(mut operation) = action else {
                    continue;
                };
                loop {
                    ui.operate(renderer, operation.as_mut());
                    let Outcome::Chain(next) = operation.finish() else {
                        break;
                    };
                    operation = next;
                }
            }
        });
    }

    /// Kurulmuş ekranı, yeniden istemeden başka boyutta kurar ve okur.
    /// Sets up a built screen in another size without asking for it again, and reads it.
    #[allow(dead_code)]
    pub fn resized(&mut self, view: Element<'_, u8>, size: Size) -> TreeUpdate {
        let cache = self.cache.take().expect("önceki durum");
        let ui = UserInterface::build(view, self.size, cache, &mut self.renderer);
        self.size = size;
        let mut ui = ui.relayout(size, &mut self.renderer);
        let tree = read("Deneme", size, 1.0, |operation| {
            ui.operate(&self.renderer, operation);
        });
        self.cache = Some(ui.into_cache());
        tree
    }

    pub fn read(&mut self, view: Element<'_, u8>) -> TreeUpdate {
        let size = self.size;
        self.with(view, |ui, renderer| {
            read("Deneme", size, 1.0, |operation| {
                ui.operate(renderer, operation)
            })
        })
    }
}

/// Odaktaki öğenin adı.
/// The name of the focused item.
#[allow(dead_code)]
pub fn focused(tree: &TreeUpdate) -> String {
    let mut nodes = tree.nodes.iter();
    let found = nodes.find(|(id, _)| *id == tree.focus);
    let name = found.and_then(|(_, node)| node.label());
    name.unwrap_or_default().to_owned()
}

#[allow(dead_code)]
pub fn find<'t>(tree: &'t TreeUpdate, name: &str) -> &'t (NodeId, Node) {
    let mut nodes = tree.nodes.iter();
    let found = nodes.find(|(_, node)| node.label() == Some(name));
    found.unwrap_or_else(|| panic!("{name} bulunamadı"))
}

pub fn ui(locale: Locale) -> Ui {
    Ui {
        locale,
        ..Ui::new(Theme::TUREVIA, false)
    }
}
