//! Panelin tutulan kenarı: fareyle ve parmakla sürüklenir, oklarla yürür.\
//! The edge a panel is held by: it is dragged with the mouse and the finger and walks with the
//! arrows.

use accesskit::Role;
use iced::advanced::mouse::Click;
use iced::advanced::mouse::click;
use iced::advanced::{Renderer as _, Shell, renderer};
use iced::keyboard::key::Named;
use iced::widget::Space;
use iced::{Element, Event, Length, Point, Rectangle, mouse, touch, window};
use turevia_messages::Words;
use turevia_shell::Panel;

use crate::part::Part;
use crate::ui::Ui;

/// Oklarla bir basışta değişen boyut.\
/// How much the size changes with one press of an arrow.
const STEP: u32 = 16;

/// Panelin, yanında durduğu sayfaya göre yeri.\
/// The place of the panel relative to the page it stands beside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Start,
    End,
    Below,
}

impl Side {
    /// Farenin gösterdiği boyut; `area` panelin ve sayfanın alanıdır.\
    /// The size the mouse points to; `area` is the area of the panel and the page.
    fn reach(self, area: Rectangle, place: Point, rtl: bool) -> f32 {
        match (self, rtl) {
            (Self::Below, _) => area.y + area.height - place.y,
            (Self::End, false) | (Self::Start, true) => area.x + area.width - place.x,
            (Self::End, true) | (Self::Start, false) => place.x - area.x,
        }
    }

    /// Paneli büyüten ve küçülten oklar.\
    /// The arrows that grow the panel and make it smaller.
    const fn arrows(self, rtl: bool) -> [Named; 2] {
        match (self, rtl) {
            (Self::Below, _) => [Named::ArrowUp, Named::ArrowDown],
            (Self::End, false) | (Self::Start, true) => [Named::ArrowLeft, Named::ArrowRight],
            (Self::End, true) | (Self::Start, false) => [Named::ArrowRight, Named::ArrowLeft],
        }
    }

    pub(crate) const fn cursor(self) -> mouse::Interaction {
        match self {
            Self::Below => mouse::Interaction::ResizingVertically,
            Self::Start | Self::End => mouse::Interaction::ResizingHorizontally,
        }
    }
}

/// Kenarın klavye ve ekran okuyucu yüzü. Enter, şeridi olan paneli inceltir ve genişletir, olmayanı
/// kapatır.\
/// The keyboard and screen reader face of the edge. Enter shrinks and widens a panel with a strip,
/// and closes one without it.
pub(crate) fn edge<'a, Message: Clone + 'a>(
    ui: &Ui,
    side: Side,
    label: &str,
    panel: Panel,
    on_change: impl Fn(Panel) -> Message,
) -> Element<'a, Message> {
    let changed = |change: &dyn Fn(&mut Panel)| {
        let mut panel = panel;
        change(&mut panel);
        on_change(panel)
    };
    let grown = changed(&|panel| panel.grow(STEP));
    let lessened = changed(&|panel| panel.lessen(STEP));
    let entered = changed(&|panel| {
        if panel.strip() > 0 {
            panel.set_thin(!panel.is_thin());
        } else {
            panel.toggle();
        }
    });
    let [grow, lessen] = side.arrows(ui.rtl());
    let name = Words::of(&ui.locale).panel_size;
    let space = Space::new().width(Length::Fill).height(Length::Fill);
    let mut part = Part::new(Role::Splitter, name, space).keys(ui, move |key| {
        Some(if key == grow {
            grown.clone()
        } else if key == lessen {
            lessened.clone()
        } else if key == Named::Enter {
            entered.clone()
        } else {
            return None;
        })
    });
    let (least, most) = panel.limits();
    let least = if panel.strip() > 0 {
        panel.strip()
    } else {
        least
    };
    part.facts.range = Some([panel.extent().into(), least.into(), most.into()]);
    part.description(label)
        .ring_within(ui.colors().accent)
        .into()
}

/// Tutulan kenarın durumu.\
/// The state of the held edge.
#[derive(Default)]
pub(crate) struct Grab {
    /// Farenin, sürükleme başlarken panelin sınırına uzaklığı.\
    /// How far the mouse was from the border of the panel when dragging began.
    held: Option<f32>,
    click: Option<Click>,
}

/// Kenarın yeri.\
/// The place of the edge.
#[derive(Clone, Copy)]
pub(crate) struct Place {
    pub side: Side,
    /// Panelin ve sayfanın alanı.\
    /// The area of the panel and the page.
    pub area: Rectangle,
    /// Kenar; tutulamıyorsa yoktur.\
    /// The edge; there is none if it cannot be held.
    pub edge: Option<Rectangle>,
    /// Panelin ekrandaki boyutu.\
    /// The size of the panel on the screen.
    pub own: f32,
    pub rtl: bool,
}

impl Grab {
    pub(crate) const fn is_held(&self) -> bool {
        self.held.is_some()
    }

    /// Olayı işler; panelin boyutu değiştiyse yenisini verir. Sürüklerken kapanan panel, fare
    /// bırakılmadan geri çekilince açılır.\
    /// Handles the event and gives the new panel if its size changed. A panel that closed while
    /// being dragged opens again if it is pulled back before the mouse is let go.
    pub(crate) fn update<Message>(
        &mut self,
        event: &Event,
        cursor: mouse::Cursor,
        place: &Place,
        mut panel: Panel,
        shell: &mut Shell<'_, Message>,
    ) -> Option<Panel> {
        let before = panel;
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if !shell.is_event_captured() =>
            {
                let at = cursor.position_over(place.edge?)?;
                let click = Click::new(at, mouse::Button::Left, self.click);
                let double = click.kind() == click::Kind::Double;
                self.click = Some(click);
                if double {
                    panel.reset();
                    self.held = None;
                } else {
                    self.held = Some(place.side.reach(place.area, at, place.rtl) - place.own);
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. }) => {
                if let (Some(held), Some(at)) = (self.held, cursor.land().position()) {
                    let size = place.side.reach(place.area, at, place.rtl) - held;
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "ekran boyutu u32'ye sığar, eksi değer sıfır olur"
                    )]
                    panel.resize(size.max(0.0) as u32);
                    shell.capture_event();
                }
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
            | Event::Window(window::Event::Unfocused) => self.held = None,
            _ => {}
        }
        (panel != before).then_some(panel)
    }

    /// Üstünde durulan veya tutulan kenarın çizgisi.\
    /// The line of an edge that is hovered or held.
    pub(crate) fn draw(
        &self,
        renderer: &mut iced::Renderer,
        cursor: mouse::Cursor,
        place: &Place,
        mark: iced::Color,
    ) {
        let Some(bounds) = place.edge else { return };
        if self.held.is_none() && !cursor.is_over(bounds) {
            return;
        }
        let bar = if place.side == Side::Below {
            Rectangle {
                x: bounds.x + 24.0,
                y: bounds.center_y() - 1.0,
                width: (bounds.width - 48.0).max(0.0),
                height: 2.0,
            }
        } else {
            Rectangle {
                x: bounds.center_x() - 1.0,
                y: bounds.y + 24.0,
                width: 2.0,
                height: (bounds.height - 48.0).max(0.0),
            }
        };
        let bar = renderer::Quad {
            bounds: bar,
            ..renderer::Quad::default()
        };
        renderer.fill_quad(bar, mark);
    }
}
