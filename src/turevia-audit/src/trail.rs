use turevia_db::{Access, Clock, Result, Scope, Select, Tenants};

use crate::table::{NUMBER, entries};
use crate::{AuditedWork, Event, Who};

/// Değişiklik izinin nasıl tutulacağı. Uygulamada bir tane kurulur ve dağıtılır.\
/// How the record of changes is kept. One is made in an app and handed around.
///
/// Varsayılan olarak değerler de yazılır ve her kayıt bir öncekinin özetini taşır. Aradan bir kayıt silinir
/// veya değiştirilirse [`check`](Self::check) bunu bulur.\
/// By default the values are written too and every entry carries the digest of the one before it. If an
/// entry in between is deleted or changed, [`check`](Self::check) finds it.
#[derive(Debug, Clone)]
#[must_use]
pub struct Trail {
    pub(crate) values: bool,
    pub(crate) chained: bool,
    pub(crate) clock: Clock,
}

impl Default for Trail {
    fn default() -> Self {
        Self::new()
    }
}

impl Trail {
    /// Değerleri yazan ve kayıtları birbirine bağlayan iz.\
    /// A record that writes the values and ties the entries together.
    pub const fn new() -> Self {
        Self {
            values: true,
            chained: true,
            clock: Clock::system(),
        }
    }

    /// Neyden neye değiştiğini yazmaz; kimin, hangi kayıtta, ne zaman ne yaptığı kalır.\
    /// Does not write from what to what something changed; who did what, in which record and when remain.
    pub const fn without_values(mut self) -> Self {
        self.values = false;
        self
    }

    /// Kayıtlara özet yazmaz. Oynanan kayıt yakalanamaz; yalnız eksik numara bulunur. Özet bir kez
    /// yazılmaya başladıktan sonra kapatılırsa denetim izi bozuk sayar.\
    /// Does not write a digest to the entries. An entry that was tampered with cannot be caught; only a
    /// missing number is found. If this is turned off after digests were written, the check takes the
    /// record as broken.
    pub const fn without_chain(mut self) -> Self {
        self.chained = false;
        self
    }

    /// Saati değiştirir; sınamada elle ilerletilen saat verilir.\
    /// Changes the clock; in a test a clock moved by hand is given.
    pub fn with_clock(mut self, clock: Clock) -> Self {
        self.clock = clock;
        self
    }

    /// İzi tutulan işi başlatır. Aynı kurumda izi tutulan işler birbirini bekler; numaranın boşluksuz
    /// kalması bundandır. İş kısa tutulur, arasında dış hizmet çağrılmaz.\
    /// Starts work whose changes are recorded. Recorded work in the same tenant waits for each other; this
    /// is why the numbers leave no gaps. Keep the work short and do not call outside services in between.
    ///
    /// # Errors
    ///
    /// İz tabloları kurulmamışsa veya veritabanına ulaşılamazsa.\
    /// If the tables of the record were not made or the database cannot be reached.
    pub async fn begin<A: Access>(&self, db: &A, who: &Who) -> Result<AuditedWork<A::Work>> {
        AuditedWork::begin(self, db, who).await
    }

    /// Tek bir olayı yazar.\
    /// Writes a single event.
    ///
    /// # Errors
    ///
    /// [`begin`](Self::begin) gibi.\
    /// Like [`begin`](Self::begin).
    pub async fn note<A: Access>(&self, db: &A, who: &Who, event: Event) -> Result<()> {
        let mut work = self.begin(db, who).await?;
        work.note(event);
        work.commit().await
    }

    /// İzin kayıtları, en yenisi önde. [`column`](crate::column) sütunlarıyla süzülür; `Listing` de bu
    /// sorguyla kurulur. Okunan satır [`Entry`](crate::Entry) olur.\
    /// The entries, the newest first. They are filtered with the columns in [`column`](crate::column); a
    /// `Listing` is built with this query too. A row that is read becomes an [`Entry`](crate::Entry).
    #[allow(clippy::unused_self)]
    pub fn entries<S: Scope>(&self) -> Select<S> {
        entries::<S>().select().down(&NUMBER)
    }

    /// Destek için açılan her kurumu, o kurumun izine yazar. Yazılamazsa kurum açılmaz.\
    /// Writes every tenant opened for support to the record of that tenant. If it cannot be written the
    /// tenant is not opened.
    #[must_use]
    pub fn watch(&self, tenants: Tenants) -> Tenants {
        let trail = self.clone();
        tenants.watched(move |opening| {
            let trail = trail.clone();
            async move {
                let event = Event::new("support_opened").with("reason", opening.reason);
                trail
                    .note(&opening.db, &Who::support(opening.who), event)
                    .await
            }
        })
    }
}
