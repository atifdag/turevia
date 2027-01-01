//! Pencere başlığını kendi çizen uygulamanın penceresi.\
//! The window of an app that draws its own title bar.

use std::rc::Rc;

use iced::advanced::widget::Tree;
use iced::advanced::{Clipboard, Layout, Shell, Widget, mouse::Click, mouse::click};
use iced::window::{self, Direction, Id};
use iced::{Element, Event, Point, Rectangle, Size, Task, Theme, mouse};

use crate::app_layout::BAR;
use crate::wrap::passes;

/// Pencereye yapılanı uygulamanın iletisine çevirir.\
/// Turns what is done to the window into the message of the app.
pub(crate) type OnWork<'a, Message> = Rc<dyn Fn(WindowWork) -> Message + 'a>;

/// Pencerenin çerçevesini işletim sistemi mi çizer?\
/// Does the operating system draw the frame of the window?
pub(crate) const SYSTEM_FRAME: bool = cfg!(target_os = "macos");

/// Bu sistemde cam zemin olabilir mi? Olamazsa pencere saydam açılmaz: Linux'ta işlemcinin çizdiği
/// saydam pencere X11 altında hiç görünmez.\
/// Can there be a glass background on this system? If not, the window opens solid: on Linux a
/// transparent window drawn by the processor is not seen at all under X11.
const GLASS: bool = cfg!(any(target_os = "windows", target_os = "macos"));

/// Kenarın ve köşenin tutulduğu pay.\
/// The room by which an edge and a corner is held.
const HOLD: [f32; 2] = [5.0, 14.0];

/// Çerçevesini [`AppFrame`](crate::AppFrame) çizen pencerenin ayarları. macOS'te pencere
/// düğmelerini ve kenarı sistem çizer, öteki sistemlerde uygulama.\
/// The settings of a window whose frame is drawn by [`AppFrame`](crate::AppFrame). On macOS the
/// system draws the window buttons and the edge; on the other systems the app does.
///
/// Pencere gizli açılır; uygulama onu [`Reader`](crate::Reader) bağlandıktan sonra gösterir. Cam
/// zemin için Windows'ta ve macOS'te saydamdır.\
/// The window opens hidden; the app shows it after the [`Reader`](crate::Reader) is attached. For
/// the glass background it is transparent on Windows and macOS.
///
/// Linux'ta sistemde seçilen yazı tipini de burada okur; yazı tipi vermeyen tema onu kullanır.\
/// On Linux it also reads the font chosen in the system here; a theme that gives no font uses it.
#[must_use]
pub fn window_settings() -> window::Settings {
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    crate::system::use_system_font();
    #[cfg(target_os = "windows")]
    let platform_specific = window::settings::PlatformSpecific {
        corner_preference: window::settings::platform::CornerPreference::Round,
        ..Default::default()
    };
    #[cfg(target_os = "macos")]
    let platform_specific = window::settings::PlatformSpecific {
        title_hidden: true,
        titlebar_transparent: true,
        fullsize_content_view: true,
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let platform_specific = Default::default();
    window::Settings {
        size: Size::new(1200.0, 800.0),
        min_size: Some(Size::new(400.0, 480.0)),
        decorations: SYSTEM_FRAME,
        transparent: GLASS,
        blur: GLASS,
        visible: false,
        // Kapatma isteği önce uygulamaya gelir; kaydedilmemiş iş varsa sorar.
        // The request to close comes to the app first; it asks if there is unsaved work.
        exit_on_close_request: false,
        platform_specific,
        ..window::Settings::default()
    }
}

/// Kullanıcının pencereye yaptığı.\
/// What the user does to the window.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum WindowWork {
    /// Başlığından taşıyor.\
    /// Moving it by its title bar.
    Drag,
    /// Görev çubuğuna indiriyor.\
    /// Sending it to the taskbar.
    Minimize,
    /// Ekranı kaplatıyor veya eski boyuna döndürüyor.\
    /// Making it cover the screen or taking it back to its old size.
    Maximize,
    /// Kapatıyor. Uygulama isterse önce sorar.\
    /// Closing it. The app asks first if it wants to.
    Close,
    /// Kenarından veya köşesinden boyutlandırıyor.\
    /// Resizing it by an edge or a corner.
    Resize(Direction),
}

impl WindowWork {
    /// İşi pencerede yapar.\
    /// Does the work on the window.
    pub fn run<T: Send + 'static>(self, window: Id) -> Task<T> {
        match self {
            Self::Drag => window::drag(window),
            Self::Minimize => window::minimize(window, true),
            Self::Maximize => window::toggle_maximize(window),
            Self::Close => window::close(window),
            Self::Resize(direction) => window::drag_resize(window, direction),
        }
    }
}

/// Pencerenin kenarlarını ve başlığını tutulur kılan sarmal. İçeriğin üstünde bir yüzey açıkken de
/// çalışır.\
/// A wrapper that makes the edges and the title bar of the window held. It works while a surface is
/// open over the content too.
pub(crate) struct Grips<'a, Message> {
    pub content: Element<'a, Message>,
    /// Pencere ekranı kaplamıyorsa kenarları tutulur.\
    /// The edges can be held if the window does not cover the screen.
    pub edges: bool,
    pub on_work: Box<dyn Fn(WindowWork) -> Message + 'a>,
}

/// Verilen noktada tutulan kenar veya köşe.\
/// The edge or corner held at the given point.
fn edge(place: Point, window: Rectangle) -> Option<Direction> {
    let (left, top) = (place.x - window.x, place.y - window.y);
    let (right, bottom) = (window.width - left, window.height - top);
    let [side, corner] = HOLD;
    if left.min(right).min(top).min(bottom) > side {
        return None;
    }
    let near = [left, right, top, bottom].map(|away| away <= corner);
    Some(match near {
        [true, _, true, _] => Direction::NorthWest,
        [_, true, true, _] => Direction::NorthEast,
        [true, _, _, true] => Direction::SouthWest,
        [_, true, _, true] => Direction::SouthEast,
        [true, ..] => Direction::West,
        [_, true, ..] => Direction::East,
        [_, _, true, _] => Direction::North,
        _ => Direction::South,
    })
}

const fn shape(direction: Direction) -> mouse::Interaction {
    match direction {
        Direction::North | Direction::South => mouse::Interaction::ResizingVertically,
        Direction::East | Direction::West => mouse::Interaction::ResizingHorizontally,
        Direction::NorthEast | Direction::SouthWest => mouse::Interaction::ResizingDiagonallyUp,
        Direction::NorthWest | Direction::SouthEast => mouse::Interaction::ResizingDiagonallyDown,
    }
}

impl<Message> Grips<'_, Message> {
    fn held(&self, cursor: mouse::Cursor, window: Rectangle) -> Option<Direction> {
        // Açık bir pencerenin altındaki fare de sayılır.
        // The mouse under an open window counts too.
        let place = cursor.land().position().filter(|_| self.edges)?;
        edge(place, window)
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Grips<'_, Message> {
    fn tag(&self) -> iced::advanced::widget::tree::Tag {
        iced::advanced::widget::tree::Tag::of::<Option<Click>>()
    }

    fn state(&self) -> iced::advanced::widget::tree::State {
        iced::advanced::widget::tree::State::new(None::<Click>)
    }

    passes!(content: children size layout operate draw overlay);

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
        let bounds = layout.bounds();
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        );
        if let Some(direction) = self.held(cursor, bounds).filter(|_| pressed) {
            shell.publish((self.on_work)(WindowWork::Resize(direction)));
            shell.capture_event();
            return;
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if !pressed || shell.is_event_captured() {
            return;
        }
        let last: &mut Option<Click> = tree.state.downcast_mut();
        let place = cursor.land().position();
        let Some(place) = place.filter(|place| place.y - bounds.y < BAR) else {
            *last = None;
            return;
        };
        let click = Click::new(place, mouse::Button::Left, *last);
        *last = Some(click);
        let work = if click.kind() == click::Kind::Double {
            WindowWork::Maximize
        } else {
            WindowWork::Drag
        };
        shell.publish((self.on_work)(work));
        shell.capture_event();
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if let Some(direction) = self.held(cursor, layout.bounds()) {
            return shape(direction);
        }
        let content = self.content.as_widget();
        content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Çerçevesiz pencere her kenarından ve köşesinden boyutlanmalı, içindeki düğmeler çalışmalı.
    /// Köşelere, kenarlara ve ortaya basılır; köşenin payının kenardan geniş olduğu da görülür.
    /// A window without a frame must be resized by every edge and corner, and the buttons inside
    /// must work. The corners, the edges and the middle are pressed; it is also seen that a corner
    /// has more room than an edge.
    #[test]
    fn every_edge_and_corner_can_be_held() {
        let window = Rectangle::new(Point::ORIGIN, Size::new(800.0, 600.0));
        let at = |x, y| edge(Point::new(x, y), window).map(|held| format!("{held:?}"));
        for (x, y, held) in [
            (2.0, 10.0, "NorthWest"),
            (790.0, 1.0, "NorthEast"),
            (3.0, 595.0, "SouthWest"),
            (799.0, 599.0, "SouthEast"),
            (400.0, 0.0, "North"),
            (400.0, 598.0, "South"),
            (1.0, 300.0, "West"),
            (797.0, 300.0, "East"),
        ] {
            assert_eq!(at(x, y).as_deref(), Some(held));
        }
        assert_eq!(at(400.0, 300.0), None);
        assert_eq!(at(10.0, 10.0), None);
    }
}
