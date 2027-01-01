//! Süresi dolunca haber veren içerik.\
//! A content that tells when its time is over.

use std::time::{Duration, Instant};

use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget};
use iced::{Element, Event, Rectangle, Theme, keyboard, mouse, window};

use crate::watch::Inside;
use crate::wrap::passes;

/// Süresi dolunca haber veren içerik. Fare üstündeyken ve odak içindeyken süre işlemez, ikisi de
/// çıkınca baştan başlar.\
/// A content that tells when its time is over. The time does not run while the mouse is over it or
/// the focus is in it, and starts again when both have left.
pub(crate) struct Timed<'a, Message> {
    pub content: Element<'a, Message>,
    /// Verilmezse süre işlemez.\
    /// No time runs without it.
    pub time: Option<Duration>,
    pub message: Message,
    /// Yalnız klavyeyle gelen odak mı bekletir? Fareyle basılan düğmede kalan odak o zaman
    /// sayılmaz.\
    /// Does only the focus that came by keyboard hold the time? The focus that stays on a button
    /// pressed with the mouse does not count then.
    pub keys_only: bool,
}

#[derive(Default)]
struct Clock {
    since: Option<Instant>,
    over: bool,
    pressed: bool,
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Timed<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Clock>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Clock::default())
    }

    passes!(content: children size layout operate mouse draw overlay);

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
        let content = self.content.as_widget_mut();
        let inner = &mut tree.children[0];
        content.update(
            inner, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        let clock: &mut Clock = tree.state.downcast_mut();
        let Some(time) = self.time else {
            clock.since = None;
            return;
        };
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) => {
                let over = cursor.is_over(layout.bounds());
                if over != clock.over {
                    clock.over = over;
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(_)) => clock.pressed = true,
            Event::Keyboard(keyboard::Event::KeyPressed { .. }) => clock.pressed = false,
            Event::Window(window::Event::RedrawRequested(now)) => {
                let mut inside = Inside::default();
                content.operate(inner, layout, renderer, &mut inside);
                if clock.over || (inside.0 && !(self.keys_only && clock.pressed)) {
                    clock.since = None;
                    return;
                }
                let end = *clock.since.get_or_insert(*now) + time;
                if *now >= end {
                    clock.since = None;
                    shell.publish(self.message.clone());
                    shell.request_redraw();
                } else {
                    shell.request_redraw_at(end);
                }
            }
            _ => {}
        }
    }
}
