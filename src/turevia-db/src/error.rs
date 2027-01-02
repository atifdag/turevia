use std::error::Error as StdError;
use std::fmt;
use std::time::Duration;

use turevia_validation::{Fault, Kind};

/// Veritabanında yapılamayan iş: ortak türü, biliniyorsa sütunu ve günlüğe yazılacak ayrıntısı.\
/// Work that could not be done in the database: its common kind, its column if it is known and the
/// details to be written to the log.
///
/// Ayrıntı kullanıcıya gösterilmez; `turevia_log::fault(error.kind(), &error)` onu günlüğe yazar ve
/// kullanıcıya gidecek hatayı verir.\
/// The details are not shown to the user; `turevia_log::fault(error.kind(), &error)` writes them to
/// the log and gives the fault that goes to the user.
#[derive(Debug)]
pub struct Error(Box<Inner>);

#[derive(Debug)]
struct Inner {
    kind: Kind,
    column: Option<String>,
    field: Option<turevia_validation::Error>,
    wait: Option<Duration>,
    cause: Box<dyn StdError + Send + Sync>,
}

impl Error {
    /// Ortak türü ve nedeni verilen hata. Veritabanı paketleri kendi hatalarını bununla çevirir.\
    /// An error with its common kind and its cause. The database packages turn their own errors into
    /// this.
    #[must_use]
    pub fn new(kind: Kind, cause: impl Into<Box<dyn StdError + Send + Sync>>) -> Self {
        Self(Box::new(Inner {
            kind,
            column: None,
            field: None,
            wait: None,
            cause: cause.into(),
        }))
    }

    /// Hatanın ilgili olduğu sütunu ekler.\
    /// Adds the column the error is about.
    #[must_use]
    pub fn column(mut self, name: impl Into<String>) -> Self {
        self.0.column = Some(name.into());
        self
    }

    /// Yeniden denemeden önce beklenecek süre; kullanıcıya gidecek hatada da bulunur.\
    /// The time to wait before trying again; it is in the fault that goes to the user too.
    #[must_use]
    pub fn wait(mut self, time: Duration) -> Self {
        self.0.wait = Some(time);
        self
    }

    /// Bağ kuralına takılan komutun türü: silinen kayıt kullanılıyordur, yazılan kaydın gösterdiği
    /// kayıt ise yoktur.\
    /// The kind for a command stopped by a link rule: a record being deleted is in use, and the record
    /// that a written one points to does not exist.
    #[must_use]
    pub fn link(command: &str) -> Kind {
        let start = command.trim_start().get(..6).unwrap_or_default();
        if start.eq_ignore_ascii_case("delete") {
            Kind::InUse
        } else {
            Kind::NotFound
        }
    }

    /// Sütunun veya form alanının kabul etmediği değer; hata, kullanıcıya o alanın altında görünür.\
    /// A value that a column or a form field does not accept; the error is shown to the user below that
    /// field.
    #[must_use]
    pub fn refused(column: &str, error: turevia_validation::Error) -> Self {
        let mut all = Self::new(Kind::InvalidInput, error).column(column);
        all.0.field = Some(error);
        all
    }

    /// Kodun hatası: eksik sütun, tanımsız ad gibi.\
    /// An error of the code: a missing column, an unknown name and so on.
    pub(crate) fn wrong(text: impl Into<String>) -> Self {
        Self::new(Kind::Unexpected, text.into())
    }

    /// Ortak türü.\
    /// Its common kind.
    #[must_use]
    pub const fn kind(&self) -> Kind {
        self.0.kind
    }

    /// Hatanın ilgili olduğu sütun. Kayıt zaten varsa aynı değeri taşıyan sütundur; form alanının
    /// altına hata yazmakta kullanılır.\
    /// The column the error is about. If the record already exists it is the column with the same
    /// value; it is used to write an error below a form field.
    #[must_use]
    pub fn column_name(&self) -> Option<&str> {
        self.0.column.as_deref()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0.kind.id())?;
        if let Some(column) = &self.0.column {
            write!(f, " ({column})")?;
        }
        write!(f, ": {}", self.0.cause)
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(&*self.0.cause)
    }
}

impl From<&Error> for Fault {
    /// Kullanıcıya gidecek hata; ayrıntı taşımaz.\
    /// The fault that goes to the user; it carries no details.
    fn from(error: &Error) -> Self {
        let mut fault = Self::new(error.kind());
        fault.wait = error.0.wait;
        match (&error.0.column, error.0.field) {
            (Some(column), Some(error)) => fault.field(column.clone(), error),
            _ => fault,
        }
    }
}

/// Veritabanı işinin sonucu.\
/// The result of work in the database.
pub type Result<T, E = Error> = std::result::Result<T, E>;
