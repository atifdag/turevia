use turevia_locale::Currency;

/// Sütundaki değerlerin türü.\
/// The kind of the values in a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ColumnKind {
    /// Metin.\
    /// Text.
    Text,
    /// Seçeneklerden biri.\
    /// One of the options.
    Choice,
    /// Verilen kadar kesir basamağı olan sayı.\
    /// A number with the given number of decimals.
    Number(u8),
    /// Para.\
    /// Money.
    Money(Currency),
    /// Gün.\
    /// Day.
    Date,
    /// Saat.\
    /// Time.
    Time,
    /// Gün ve saat.\
    /// Day and time.
    DateTime,
    /// Açık veya kapalı; açık olan `1` yazılır.\
    /// On or off; on is written as `1`.
    Switch,
}

impl ColumnKind {
    /// Gün taşır mı? Günle süzülen sütun budur.\
    /// Does it carry a day? This is the column filtered by day.
    #[must_use]
    pub const fn is_day(self) -> bool {
        matches!(self, Self::Date | Self::DateTime)
    }

    /// Sayı gibi sona mı yaslanır?\
    /// Is it aligned to the end, like a number?
    #[must_use]
    pub const fn is_number(self) -> bool {
        matches!(self, Self::Number(_) | Self::Money(_))
    }
}

/// Tablonun bir sütunu.\
/// A column of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Column {
    id: &'static str,
    kind: ColumnKind,
    hidden: bool,
    sorts: bool,
    filters: bool,
}

macro_rules! kinds {
    ($($(#[doc = $about:literal])+ $name:ident => $kind:expr;)*) => {
        $($(#[doc = $about])+
        #[must_use]
        pub const fn $name(id: &'static str) -> Self {
            Self::new(id, $kind)
        })*
    };
}

impl Column {
    const fn new(id: &'static str, kind: ColumnKind) -> Self {
        Self {
            id,
            kind,
            hidden: false,
            sorts: true,
            filters: false,
        }
    }

    kinds! {
        /// Metin sütunu.\
        /// Text column.
        text => ColumnKind::Text;
        /// Seçenek sütunu: şehir veya durum gibi.\
        /// Option column, such as a city or a state.
        choice => ColumnKind::Choice;
        /// Gün sütunu.\
        /// Day column.
        date => ColumnKind::Date;
        /// Saat sütunu.\
        /// Time column.
        time => ColumnKind::Time;
        /// Gün ve saat sütunu.\
        /// Day and time column.
        date_time => ColumnKind::DateTime;
    }

    /// Verilen kadar kesir basamağı olan sayı sütunu.\
    /// Number column with the given number of decimals.
    #[must_use]
    pub const fn number(id: &'static str, decimals: u8) -> Self {
        Self::new(id, ColumnKind::Number(decimals))
    }

    /// Para sütunu.\
    /// Money column.
    #[must_use]
    pub const fn money(id: &'static str, currency: Currency) -> Self {
        Self::new(id, ColumnKind::Money(currency))
    }

    /// Kullanıcı açana kadar gizli durur.\
    /// Stays hidden until the user shows it.
    #[must_use]
    pub const fn hidden(mut self) -> Self {
        self.hidden = true;
        self
    }

    /// Başlığına basılınca sıralanmaz.\
    /// It is not sorted when its heading is pressed.
    #[must_use]
    pub const fn unsorted(mut self) -> Self {
        self.sorts = false;
        self
    }

    /// Filtre çubuğunda bulunur.\
    /// It is in the filter bar.
    ///
    /// # Panics
    ///
    /// Seçenek, sayı, para, gün ve gün ile saat dışındaki sütunun filtresi yoktur; onlarda durur. Gün ile saat
    /// de günle süzülür.\
    /// Columns other than options, numbers, money, days and days with times have no filter; stops on them. A
    /// day with a time is filtered by day too.
    #[must_use]
    pub const fn filtered(mut self) -> Self {
        let known = matches!(self.kind, ColumnKind::Choice) || self.kind.is_day();
        assert!(known || self.kind.is_number(), "bu sütunun filtresi yok");
        self.filters = true;
        self
    }

    /// Tek adı.\
    /// Its unique name.
    #[must_use]
    pub const fn id(&self) -> &'static str {
        self.id
    }

    /// Türü.\
    /// Its kind.
    #[must_use]
    pub const fn kind(&self) -> ColumnKind {
        self.kind
    }

    /// Başlangıçta gizli mi?\
    /// Is it hidden at the start?
    pub(crate) const fn starts_hidden(&self) -> bool {
        self.hidden
    }

    /// Sıralanabilir mi?\
    /// Can it be sorted?
    #[must_use]
    pub const fn is_sortable(&self) -> bool {
        self.sorts
    }

    /// Filtre çubuğunda mı?\
    /// Is it in the filter bar?
    #[must_use]
    pub const fn is_filtered(&self) -> bool {
        self.filters
    }
}
