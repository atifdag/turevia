//! Bir formun ekran çizmeyen bölümü: alanların değeri, görünecek hatalar, gönderme ve adımlar.\
//! The part of a form that draws no screen: the values of the fields, the errors to show,
//! submitting and steps.
//!
//! İyi bir form kullanıcı daha yazarken hata göstermez, yanlış alanı düzeltince hatayı hemen
//! kaldırır, aynı kaydı iki kez göndermez ve kayıt başarısız olursa yazılanları silmez. Bu paket
//! bu davranışı bir kez kurar; web, masaüstü ve telefon parçaları aynısını kullanır.\
//! A good form does not show an error while the user is still typing, removes it as soon as the
//! field is corrected, does not send the same record twice and does not delete what was typed if
//! saving fails. This package sets up that behavior once; the web, desktop and phone parts all use
//! it.
//!
//! # Formun işleyişi / How a form works
//! Alanları tanımlayın, kullanıcının yaptığını [`Form`] değerine bildirin. Hata alandan çıkınca
//! görünür:\
//! Define the fields and tell the [`Form`] what the user does. An error is seen when the user
//! leaves the field:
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
//!
//! assert!(form.is_sending());
//! form.finish(true);
//! assert!(!form.is_sending());
//! ```
//!
//! # Paketin bölümleri / What is inside
//! * [`Form`] ve [`Field`]: form ve alanları. Uygulama kendi kuralını [`Field::own`] ile ekler.\
//!   [`Form`] and [`Field`]: the form and its fields. The app adds its own rule with
//!   [`Field::own`].
//! * [`Picker`]: aranan ve klavyeyle gezilen seçim listesi.\
//!   [`Picker`]: a list to choose from that is searched and walked with the keyboard.
//! * [`Calendar`]: gün seçilen takvim. [`Slider`]: iki ucu arasında değer seçilen sürgü.\
//!   [`Calendar`]: a calendar for choosing a day. [`Slider`]: a slider for choosing a value between
//!   two ends.
//! * [`File`] ve [`FileState`]: seçilen dosyalar ve ne kadarının gönderildiği.\
//!   [`File`] and [`FileState`]: the chosen files and how much of them has been sent.

mod calendar;
mod draft;
mod field;
mod files;
mod form;
mod picker;
mod slider;
mod times;
mod transfer;
mod value;
mod widget;

pub use calendar::Calendar;
pub use field::{Field, Keyboard, Kind, OwnRule};
pub use files::{File, FileState};
pub use form::{Form, Submit};
pub use picker::{Pick, Picker};
pub use slider::Slider;
pub use times::{time_row, times};
pub use transfer::{move_marked, place};
pub use value::{Value, Values};
pub use widget::Widget;

/// Listede, takvimde ve sürgüde iş gören tuşlar.\
/// The keys that work in a list, a calendar and a slider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// Yukarı ok.\
    /// Up arrow.
    Up,
    /// Aşağı ok.\
    /// Down arrow.
    Down,
    /// Sol ok.\
    /// Left arrow.
    Left,
    /// Sağ ok.\
    /// Right arrow.
    Right,
    /// Başa gitme.\
    /// Home.
    Home,
    /// Sona gitme.\
    /// End.
    End,
    /// Bir sayfa yukarı.\
    /// Page up.
    PageUp,
    /// Bir sayfa aşağı.\
    /// Page down.
    PageDown,
    /// Seçme: Enter veya boşluk.\
    /// Choosing: Enter or space.
    Enter,
    /// Kapatma.\
    /// Closing.
    Escape,
}
