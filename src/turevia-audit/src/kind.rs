/// İşi yapanın türü.\
/// The kind of the one who does the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WhoKind {
    /// Uygulamanın kullanıcısı.\
    /// A user of the app.
    User,
    /// Kendiliğinden çalışan iş.\
    /// A job that runs by itself.
    Job,
    /// Destek veren kişi.\
    /// A person who gives support.
    Support,
}

impl WhoKind {
    /// Tablodaki adı.\
    /// Its name in the table.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Job => "job",
            Self::Support => "support",
        }
    }

    pub(crate) fn of(id: &str) -> Self {
        match id {
            "job" => Self::Job,
            "support" => Self::Support,
            _ => Self::User,
        }
    }
}
