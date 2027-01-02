use turevia_db::Id;

use crate::{Field, WhoKind};

/// İşi yapan.\
/// The one who does the work.
///
/// ```
/// use turevia_audit::Who;
///
/// let person = Who::user("user-7").request("req-41");
/// let night = Who::job("invoice_reminder");
/// # let _ = (person, night);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct Who {
    pub(crate) kind: WhoKind,
    pub(crate) id: String,
    pub(crate) request: Option<String>,
}

impl Who {
    fn new(kind: WhoKind, id: impl Into<String>) -> Self {
        Self {
            kind,
            id: id.into(),
            request: None,
        }
    }

    /// Kullanıcı. Adı veya e-postası değil, kaydının numarası verilir; iz silinemediği için kişisel
    /// bilgi taşımamalıdır.\
    /// A user. The number of the record is given, not the name or email; the record of changes cannot be
    /// deleted, so it should not carry personal information.
    pub fn user(id: impl Into<String>) -> Self {
        Self::new(WhoKind::User, id)
    }

    /// Kendiliğinden çalışan iş ve adı.\
    /// A job that runs by itself, and its name.
    pub fn job(name: impl Into<String>) -> Self {
        Self::new(WhoKind::Job, name)
    }

    /// Destek veren kişi.\
    /// A person who gives support.
    pub fn support(id: impl Into<String>) -> Self {
        Self::new(WhoKind::Support, id)
    }

    /// İşi başlatan isteğin numarası; günlükte aynı numara aranır.\
    /// The number of the request that started the work; the same number is searched in the log.
    pub fn request(mut self, number: impl Into<String>) -> Self {
        self.request = Some(number.into());
        self
    }
}

/// Uygulamanın kendi olayı: rapor indirildi, kullanıcı giriş yaptı gibi bir kaydı değiştirmeyen işler.\
/// An event of the app's own: work that does not change a record, such as a report that was downloaded or
/// a user who signed in.
///
/// ```
/// use turevia_audit::Event;
///
/// let event = Event::new("report_downloaded").about("reports", "sales").with("month", "2027-01");
/// # let _ = event;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct Event {
    pub(crate) action: String,
    pub(crate) subject: String,
    pub(crate) record: String,
    pub(crate) fields: Vec<Field>,
    pub(crate) person: Option<Id>,
}

impl Event {
    /// Kalıcı bir adı olan olay; ad ekranda o dilin yazısına çevrilir.\
    /// An event with a lasting name; on the screen the name is turned into the text of the language.
    pub fn new(action: impl Into<String>) -> Self {
        Self {
            action: action.into(),
            subject: String::new(),
            record: String::new(),
            fields: Vec::new(),
            person: None,
        }
    }

    /// Olayın hangi tablonun hangi kaydıyla ilgili olduğu.\
    /// Which record of which table the event is about.
    pub fn about(mut self, subject: impl Into<String>, record: impl Into<String>) -> Self {
        self.subject = subject.into();
        self.record = record.into();
        self
    }

    /// Olayın bir ayrıntısı. Değerler yazılmasın denmiş olsa da yazılır; gizli bilgi verilmez.\
    /// A detail of the event. It is written even if values are not to be written; no secret is given here.
    pub fn with(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.fields.push(Field {
            name: name.into(),
            secret: false,
            personal: false,
            before: None,
            after: Some(value.into()),
        });
        self
    }

    /// Olayın ilgili olduğu kişi. Kişinin verisi silinince olaydaki kişisel değerler de silinir.\
    /// The person the event is about. The personal values in the event are erased too when the data of the
    /// person is erased.
    pub const fn person(mut self, person: Id) -> Self {
        self.person = Some(person);
        self
    }

    /// Olaya kişisel bir bilgi ekler; kişi [`person`](Self::person) ile verilir.\
    /// Adds a piece of personal information to the event; the person is given with
    /// [`person`](Self::person).
    pub fn with_personal(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self = self.with(name, value);
        if let Some(field) = self.fields.last_mut() {
            field.personal = true;
        }
        self
    }
}
