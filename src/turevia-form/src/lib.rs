//! Form davranışı: alanların değeri, görünecek hatalar, gönderme ve adımlar. Ekran çizmez.
//! Form behaviour: the values of the fields, the errors to show, submitting and steps. It draws no
//! screen.
//!
//! ```
//! use turevia_form::{Field, Form, Submit};
//! use turevia_locale::Locale;
//! use turevia_validation::Code;
//!
//! let mut form = Form::new(Locale::TURKISH, [
//!     Field::text("name").required(),
//!     Field::email("email").required(),
//! ]);
//! form.write("name", "Ada");
//! form.write("email", "ada@");
//! assert_eq!(form.error("email"), None);
//! form.leave("email");
//! assert_eq!(form.error("email").unwrap().code, Code::InvalidEmail);
//!
//! form.write("email", "ada@example.com");
//! let Submit::Ready(values) = form.submit() else { panic!() };
//! assert_eq!(values.text("email"), Some("ada@example.com"));
//! ```

mod calendar;
mod field;
mod files;
mod form;
mod notices;
mod picker;
mod slider;
mod value;
mod widget;

pub use calendar::Calendar;
pub use field::{Field, Keyboard, Kind, OwnRule};
pub use files::{File, FileState};
pub use form::{Form, Submit};
pub use notices::{NoticeQueue, Shown};
pub use picker::{Pick, Picker};
pub use slider::Slider;
pub use value::{Value, Values};
pub use widget::Widget;

/// Listede, takvimde ve sürgüde iş gören tuşlar.
/// The keys that work in a list, a calendar and a slider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// Yukarı ok.
    /// Up arrow.
    Up,
    /// Aşağı ok.
    /// Down arrow.
    Down,
    /// Sol ok.
    /// Left arrow.
    Left,
    /// Sağ ok.
    /// Right arrow.
    Right,
    /// Başa gitme.
    /// Home.
    Home,
    /// Sona gitme.
    /// End.
    End,
    /// Bir sayfa yukarı.
    /// Page up.
    PageUp,
    /// Bir sayfa aşağı.
    /// Page down.
    PageDown,
    /// Seçme: Enter veya boşluk.
    /// Choosing: Enter or space.
    Enter,
    /// Kapatma.
    /// Closing.
    Escape,
}
