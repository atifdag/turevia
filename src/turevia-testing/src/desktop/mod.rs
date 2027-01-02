//! Masaüstü ekranını pencere açmadan, bellekte sınamak.\
//! Testing a desktop screen in memory, without opening a window.
//!
//! [`App`], uygulamanın durumunu, ekranını ve iletiyi işleyen işlevini alır; klavye ve fareyle
//! kullanılır. Ekranda ne olduğuna ekran okuyucunun gördüğü yapıdan bakılır, böylece sınama aynı
//! zamanda ekran okuyucu kullananların işini de denetler. [`Screen`] daha alttaki parçadır: durumu
//! sınamanın kendisi tutar.\
//! [`App`] takes the state of the app, its screen and the function that handles a message; it is used by
//! keyboard and mouse. What is on the screen is looked at through what a screen reader sees, so the test
//! also checks the work of people who use one. [`Screen`] is the lower part: the test itself keeps the
//! state.
//!
//! ```
//! use iced::Element;
//! use turevia_desktop::{Button, Ui};
//! use turevia_testing::desktop::{App, Role};
//!
//! #[derive(Clone)]
//! struct Add;
//!
//! fn view<'a>(ui: &Ui, count: &'a u32) -> Element<'a, Add> {
//!     Button::new(ui, format!("Ekle ({count})")).on_press(Add).into()
//! }
//!
//! let mut app = App::new((400.0, 200.0), 0, view, |count, Add| *count += 1);
//! app.press_on(Role::Button, "Ekle (0)");
//! assert_eq!(app.shown, 1);
//! assert!(app.has(Role::Button, "Ekle (1)"));
//! assert!(app.unnamed().is_empty());
//! ```

mod app;

pub use accesskit::{Node, NodeId, Role, TreeUpdate};
pub use app::{App, Draw};

use iced::advanced::clipboard;
use iced::advanced::renderer::Headless;
use iced::advanced::widget::operation::Outcome;
use iced::futures::StreamExt;
use iced::futures::executor::block_on;
use iced::keyboard::{Key, key::Named};
use iced::{Element, Event, Font, Pixels, Point, Size, mouse};
use iced_test::runtime::{Action, UserInterface, task, user_interface};
use turevia_desktop::{read, tab};

/// Bellekte açılan ekran. Parçaların kendi durumu iletiler arasında korunur.\
/// A screen opened in memory. The own state of the parts is kept between messages.
pub struct Screen {
    renderer: iced::Renderer,
    cache: Option<user_interface::Cache>,
    /// Ekranın boyu.\
    /// The size of the screen.
    pub size: Size,
}

impl std::fmt::Debug for Screen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Screen({:?})", self.size)
    }
}

impl Screen {
    /// Bu boyda boş ekran.\
    /// An empty screen of this size.
    ///
    /// # Panics
    ///
    /// Ekran bellekte çizilemezse durur.\
    /// Stops if the screen cannot be drawn in memory.
    #[must_use]
    pub fn new(size: Size) -> Self {
        let renderer = block_on(<iced::Renderer as Headless>::new(
            Font::DEFAULT,
            Pixels(14.0),
            Some("tiny-skia"),
        ));
        Self {
            renderer: renderer.expect("çizici"),
            cache: Some(user_interface::Cache::default()),
            size,
        }
    }

    /// Kurulmuş ekranla doğrudan iş yapar.\
    /// Works directly with the built screen.
    ///
    /// # Panics
    ///
    /// İçinden yeniden çağrılırsa durur.\
    /// Stops if it is called again from inside.
    pub fn with<Message, T>(
        &mut self,
        view: Element<'_, Message>,
        act: impl FnOnce(
            &mut UserInterface<'_, Message, iced::Theme, iced::Renderer>,
            &mut iced::Renderer,
        ) -> T,
    ) -> T {
        let cache = self.cache.take().expect("önceki durum");
        let mut ui = UserInterface::build(view, self.size, cache, &mut self.renderer);
        let result = act(&mut ui, &mut self.renderer);
        self.cache = Some(ui.into_cache());
        result
    }

    /// Olayı gönderir, ekranın söylediği iletileri verir.\
    /// Sends an event and gives the messages the screen told.
    pub fn send<Message>(&mut self, view: Element<'_, Message>, event: Event) -> Vec<Message> {
        self.press(view, event, mouse::Cursor::Unavailable)
    }

    /// Olayı, fare verilen yerdeyken gönderir.\
    /// Sends the event while the mouse is at the given place.
    pub fn at<Message>(
        &mut self,
        view: Element<'_, Message>,
        event: Event,
        place: Point,
    ) -> Vec<Message> {
        self.press(view, event, mouse::Cursor::Available(place))
    }

    fn press<Message>(
        &mut self,
        view: Element<'_, Message>,
        event: Event,
        cursor: mouse::Cursor,
    ) -> Vec<Message> {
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

    /// Bir tuşa basar.\
    /// Presses a key.
    pub fn key<Message>(&mut self, view: Element<'_, Message>, key: Named) -> Vec<Message> {
        let press = iced_test::simulator::press_key(Key::Named(key), None);
        self.send(view, press)
    }

    /// Tab tuşunun işini çalıştırır.\
    /// Runs the work of the Tab key.
    pub fn tab<Message>(&mut self, view: Element<'_, Message>) {
        self.with(view, |ui, renderer| {
            let Some(mut work) = task::into_stream(tab::<()>(false)) else {
                return;
            };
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

    /// Kurulmuş ekranı, yeniden istemeden başka boyutta kurar ve okur.\
    /// Sets up a built screen in another size without asking for it again, and reads it.
    ///
    /// # Panics
    ///
    /// [`with`](Self::with) içinden çağrılırsa durur.\
    /// Stops if it is called from inside [`with`](Self::with).
    pub fn resized<Message>(&mut self, view: Element<'_, Message>, size: Size) -> TreeUpdate {
        let cache = self.cache.take().expect("önceki durum");
        let ui = UserInterface::build(view, self.size, cache, &mut self.renderer);
        self.size = size;
        let mut ui = ui.relayout(size, &mut self.renderer);
        let tree = read(TITLE, size, 1.0, |operation| {
            ui.operate(&self.renderer, operation);
        });
        self.cache = Some(ui.into_cache());
        tree
    }

    /// Ekran okuyucunun gördüğü yapı.\
    /// What a screen reader sees.
    pub fn read<Message>(&mut self, view: Element<'_, Message>) -> TreeUpdate {
        let size = self.size;
        self.with(view, |ui, renderer| {
            read(TITLE, size, 1.0, |operation| {
                ui.operate(renderer, operation)
            })
        })
    }
}

/// Okunan pencerenin adı.\
/// The name of the window that is read.
const TITLE: &str = "test";

/// Odaktaki öğenin adı; odak yoksa boştur.\
/// The name of the focused item; empty if there is no focus.
#[must_use]
pub fn focused(tree: &TreeUpdate) -> String {
    let mut nodes = tree.nodes.iter();
    let found = nodes.find(|(id, _)| *id == tree.focus);
    let name = found.and_then(|(_, node)| node.label());
    name.unwrap_or_default().to_owned()
}

/// Bu addaki ilk öğe.\
/// The first item with this name.
///
/// # Panics
///
/// Öğe yoksa durur.\
/// Stops if there is no such item.
#[must_use]
pub fn find<'t>(tree: &'t TreeUpdate, name: &str) -> &'t (NodeId, Node) {
    let mut nodes = tree.nodes.iter();
    let found = nodes.find(|(_, node)| node.label() == Some(name));
    found.unwrap_or_else(|| panic!("{name} bulunamadı"))
}

/// Kullanılabildiği hâlde adı olmayan öğelerin türleri. Ekran okuyucu bunları yalnız “düğme” diye
/// okur; kullanan ne işe yaradıklarını bilemez.\
/// The roles of items that can be used but have no name. A screen reader reads them only as “button”;
/// the user cannot know what they are for.
#[must_use]
pub fn unnamed(tree: &TreeUpdate) -> Vec<Role> {
    let used = |role: Role| {
        matches!(
            role,
            Role::Button
                | Role::CheckBox
                | Role::ComboBox
                | Role::EditableComboBox
                | Role::Link
                | Role::MenuItem
                | Role::MenuItemCheckBox
                | Role::MenuItemRadio
                | Role::MultilineTextInput
                | Role::PasswordInput
                | Role::RadioButton
                | Role::Slider
                | Role::SpinButton
                | Role::Switch
                | Role::Tab
                | Role::TextInput
        )
    };
    let nodes = tree.nodes.iter().map(|(_, node)| node);
    let bare = nodes.filter(|node| {
        let name = node.label().unwrap_or_default();
        used(node.role()) && name.trim().is_empty() && node.labelled_by().is_empty()
    });
    bare.map(Node::role).collect()
}
