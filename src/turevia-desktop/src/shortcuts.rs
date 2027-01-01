//! Uygulamanın klavye kısayolları.\
//! The keyboard shortcuts of the app.

use iced::advanced::widget::Tree;
use iced::advanced::{Clipboard, Layout, Shell, Widget};
use iced::keyboard::{self, Key, Modifiers};
use iced::{Element, Event, Rectangle, Theme, mouse};
use turevia_shell::Shortcut;

use crate::ui::Ui;
use crate::wrap::passes;

impl Ui {
    /// Kısayollar sayfanın neresinde olunursa olunsun çalışır. Üstünde pencere açıkken çalışmaz;
    /// yalnız harften oluşan kısayol yazı kutusundayken de çalışmaz.\
    /// The shortcuts work wherever one is on the page. They do not work while a window is open over
    /// it; a shortcut that is only a letter does not work inside a text box either.
    ///
    /// ```
    /// use turevia_desktop::Ui;
    /// use turevia_messages::Words;
    /// use turevia_shell::Shortcut;
    ///
    /// fn page<'a>(ui: &Ui) -> iced::Element<'a, &'static str> {
    ///     ui.with_shortcuts(ui.text(Words::of(&ui.locale).notes), [(Shortcut::command("S"), "save")])
    /// }
    /// ```
    pub fn with_shortcuts<'a, Message: Clone + 'a>(
        &self,
        page: impl Into<Element<'a, Message>>,
        shortcuts: impl IntoIterator<Item = (Shortcut, Message)>,
    ) -> Element<'a, Message> {
        Element::new(Listener {
            page: page.into(),
            shortcuts: shortcuts.into_iter().collect(),
        })
    }
}

struct Listener<'a, Message> {
    page: Element<'a, Message>,
    shortcuts: Vec<(Shortcut, Message)>,
}

impl<Message> Listener<'_, Message> {
    /// Basılan tuşların kısayolu. Harfin yeri aranır: Arapça klavyede de aynı tuşa basılır.\
    /// The shortcut of the pressed keys. The place of the letter is looked for: the same key is
    /// pressed on an Arabic keyboard too.
    fn find(
        &self,
        key: &Key,
        physical: keyboard::key::Physical,
        modifiers: Modifiers,
    ) -> Option<&Message> {
        let name = match key {
            Key::Named(named) => format!("{named:?}"),
            Key::Character(typed) => {
                let letter = key.to_latin(physical).filter(|_| modifiers.command());
                letter.map_or_else(|| typed.to_string(), String::from)
            }
            Key::Unidentified => return None,
        };
        let (command, shift, alt) = (modifiers.command(), modifiers.shift(), modifiers.alt());
        let mut all = self.shortcuts.iter();
        all.find(|(one, _)| one.is(&name, command, shift, alt))
            .map(|(_, message)| message)
    }
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Listener<'_, Message> {
    passes!(page: children size layout operate mouse draw overlay);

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
        // Önce sayfa: yazı kutusunun aldığı harf kısayol sayılmaz.
        // The page first: a letter taken by a text box is not a shortcut.
        self.page.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if shell.is_event_captured() {
            return;
        }
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            repeat: false,
            ..
        }) = event
        else {
            return;
        };
        if let Some(message) = self.find(key, *physical_key, *modifiers) {
            shell.publish(message.clone());
            shell.capture_event();
        }
    }
}
