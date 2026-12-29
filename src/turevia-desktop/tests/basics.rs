//! Parçaların klavye ve ekran okuyucuyla davranışı.
//! How the parts behave with a keyboard and a screen reader.

use std::time::Instant;

use accesskit::{Action, ActionRequest, Node, NodeId, TreeId, TreeUpdate};
use iced::advanced::clipboard;
use iced::advanced::renderer::Headless;
use iced::advanced::widget::operation::{Operation, Outcome, focusable};
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, Font, Pixels, Size, mouse, window};
use iced_test::runtime::{UserInterface, user_interface};
use turevia_desktop::{Button, Role, Segments, Ui, answer, read};
use turevia_locale::Locale;
use turevia_theme::{Icon, Theme};

const WINDOW: Size = Size::new(600.0, 300.0);

/// Ekranı bellekte açar; durum iletiler arasında korunur.
/// Opens the screen in memory; the state is kept between messages.
struct Screen {
    renderer: iced::Renderer,
    cache: Option<user_interface::Cache>,
}

impl Screen {
    fn new() -> Self {
        Self {
            renderer: iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
                Font::DEFAULT,
                Pixels(14.0),
                Some("tiny-skia"),
            ))
            .expect("çizici"),
            cache: Some(user_interface::Cache::default()),
        }
    }

    fn with<T>(
        &mut self,
        view: Element<'_, u8>,
        act: impl FnOnce(
            &mut UserInterface<'_, u8, iced::Theme, iced::Renderer>,
            &mut iced::Renderer,
        ) -> T,
    ) -> T {
        let cache = self.cache.take().expect("önceki durum");
        let mut ui = UserInterface::build(view, WINDOW, cache, &mut self.renderer);
        let result = act(&mut ui, &mut self.renderer);
        self.cache = Some(ui.into_cache());
        result
    }

    fn send(&mut self, view: Element<'_, u8>, event: Event) -> Vec<u8> {
        self.with(view, |ui, renderer| {
            let mut messages = Vec::new();
            let _ = ui.update(
                &[event],
                mouse::Cursor::Unavailable,
                renderer,
                &mut clipboard::Null,
                &mut messages,
            );
            messages
        })
    }

    fn key(&mut self, view: Element<'_, u8>, key: Named) -> Vec<u8> {
        let press = iced_test::simulator::press_key(Key::Named(key), None);
        self.send(view, press)
    }

    fn tab(&mut self, view: Element<'_, u8>) {
        self.with(view, |ui, renderer| {
            let mut next: Option<Box<dyn Operation>> = Some(Box::new(focusable::focus_next()));
            while let Some(mut operation) = next.take() {
                ui.operate(renderer, operation.as_mut());
                if let Outcome::Chain(chained) = operation.finish() {
                    next = Some(chained);
                }
            }
        });
    }

    fn read(&mut self, view: Element<'_, u8>) -> TreeUpdate {
        self.with(view, |ui, renderer| {
            read("Deneme", WINDOW, 1.0, |operation| {
                ui.operate(renderer, operation)
            })
        })
    }
}

fn find<'t>(tree: &'t TreeUpdate, name: &str) -> &'t (NodeId, Node) {
    let mut nodes = tree.nodes.iter();
    let found = nodes.find(|(_, node)| node.label() == Some(name));
    found.unwrap_or_else(|| panic!("{name} bulunamadı"))
}

fn ui(locale: Locale) -> Ui {
    Ui {
        locale,
        ..Ui::new(Theme::TUREVIA, false)
    }
}

fn save<'a>(busy: bool) -> Element<'a, u8> {
    Button::new(&ui(Locale::TURKISH), "Kaydet")
        .icon(Icon::Save)
        .busy(busy)
        .on_press(1)
        .into()
}

#[test]
fn a_waiting_button_ignores_presses_and_keeps_the_focus() {
    let mut screen = Screen::new();
    assert!(screen.key(save(false), Named::Enter).is_empty(), "odak yok");
    screen.tab(save(false));
    assert_eq!(screen.key(save(false), Named::Enter), [1]);
    assert_eq!(screen.key(save(false), Named::Space), [1]);
    assert!(screen.key(save(true), Named::Enter).is_empty());
    let tree = screen.read(save(true));
    let (id, node) = find(&tree, "Kaydet");
    assert_eq!(tree.focus, *id);
    assert!(node.is_busy() && node.is_disabled() && !node.supports_action(Action::Click));
    assert_eq!(screen.key(save(false), Named::Enter), [1]);
}

#[test]
fn a_disabled_button_is_skipped_and_an_icon_button_has_a_name() {
    let view = || -> Element<'_, u8> {
        let ui = ui(Locale::TURKISH);
        iced::widget::row![
            Button::new(&ui, "Pasif"),
            Button::only_icon(&ui, Icon::Delete, "Sil").on_press(2),
            Button::new(&ui, "Ayrıntılar")
                .tip("Son değişiklikler")
                .on_press(3),
        ]
        .into()
    };
    let mut screen = Screen::new();
    screen.tab(view());
    let tree = screen.read(view());
    assert_eq!(tree.focus, find(&tree, "Sil").0);
    assert!(find(&tree, "Pasif").1.is_disabled());
    let details = &find(&tree, "Ayrıntılar").1;
    assert_eq!(details.description(), Some("Son değişiklikler"));
}

#[test]
fn a_screen_reader_press_becomes_the_message_once() {
    let mut screen = Screen::new();
    let tree = screen.read(save(false));
    let request = ActionRequest {
        action: Action::Click,
        target_tree: TreeId::ROOT,
        target_node: find(&tree, "Kaydet").0,
        data: None,
    };
    screen.with(save(false), |ui, renderer| {
        answer(&request, WINDOW, |operation| {
            ui.operate(renderer, operation)
        });
    });
    let draw = || Event::Window(window::Event::RedrawRequested(Instant::now()));
    assert_eq!(screen.send(save(false), draw()), [1]);
    assert!(screen.send(save(false), draw()).is_empty());
}

#[test]
fn arrows_choose_and_swap_sides_in_right_to_left_languages() {
    let view = |locale, selected: u8| -> Element<'_, u8> {
        let options =
            [(0, "Bir"), (1, "İki"), (2, "Üç")].map(|(value, text)| (value, text.to_owned()));
        Segments::new(&ui(locale), "Sayı", options, &selected, |value| value).into()
    };
    for (locale, forward, back) in [
        (Locale::TURKISH, Named::ArrowRight, Named::ArrowLeft),
        (Locale::ARABIC, Named::ArrowLeft, Named::ArrowRight),
    ] {
        let mut screen = Screen::new();
        screen.tab(view(locale, 0));
        assert_eq!(screen.key(view(locale, 0), forward), [1]);
        assert_eq!(screen.key(view(locale, 1), Named::ArrowDown), [2]);
        assert_eq!(screen.key(view(locale, 0), back), [2]);
        let tree = screen.read(view(locale, 1));
        assert_eq!(find(&tree, "Sayı").1.role(), Role::RadioGroup);
        assert_eq!(
            tree.focus,
            find(&tree, "İki").0,
            "odakta seçili olan okunur"
        );
    }
}

#[test]
fn holding_enter_does_not_repeat_the_press() {
    let mut screen = Screen::new();
    screen.tab(save(false));
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key,
        physical_key,
        location,
        modifiers,
        text,
        ..
    }) = iced_test::simulator::press_key(Key::Named(Named::Enter), None)
    else {
        panic!("tuş");
    };
    let held = Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key,
        physical_key,
        location,
        modifiers,
        text,
        repeat: true,
    });
    assert!(screen.send(save(false), held).is_empty());
}

#[test]
fn a_right_to_left_row_starts_at_the_top_right_and_keeps_the_reading_order() {
    let names = [
        "Bir", "İki", "Üç", "Dört", "Beş", "Altı", "Yedi", "Sekiz", "Dokuz", "On",
    ];
    let view = || -> Element<'_, u8> {
        let ui = ui(Locale::ARABIC);
        let buttons = names.map(|name| Button::new(&ui, name).on_press(1).into());
        ui.row(buttons.into()).wrap().into()
    };
    let mut screen = Screen::new();
    screen.tab(view());
    let tree = screen.read(view());
    assert_eq!(tree.focus, find(&tree, "Bir").0);
    let place = |name| find(&tree, name).1.bounds().expect("yeri");
    let (first, second, last) = (place("Bir"), place("İki"), place("On"));
    assert!((first.x1 - 600.0).abs() < 1.0 && second.x1 < first.x0);
    assert!(
        last.y0 > first.y1 && last.x1 > second.x0,
        "taşan satır da sağdan başlar"
    );
    let read: Vec<_> = tree
        .nodes
        .iter()
        .filter_map(|(_, node)| node.label())
        .collect();
    assert_eq!(read[1..], names);
}
