use turevia_db::{
    Access, AnyColumn, Clock, Column, Id, Index, Result, Row, Schema, Scope, Stamp, Table,
    TenantTable,
};

/// Rıza istenen bir konu ve metninin sürümü. Metin değişince sürüm artırılır; verilmiş rıza yeni metin için
/// geçmez ve yeniden sorulur.\
/// A matter consent is asked for and the version of its text. The version goes up when the text changes; the
/// consent given before does not count for the new text and is asked for again.
///
/// Eski metinler uygulamada saklanır; kişinin neye rıza verdiği sürümünden bulunur.\
/// Keep the old texts in the app; what the person consented to is found from the version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub struct Consent {
    name: &'static str,
    version: u32,
}

impl Consent {
    /// Konunun kalıcı kısa adı ve metnin sürümü.\
    /// The lasting short name of the matter and the version of the text.
    ///
    /// # Panics
    ///
    /// Ad boşsa veya 60 harften uzunsa durur.\
    /// Stops if the name is empty or longer than 60 letters.
    pub const fn new(name: &'static str, version: u32) -> Self {
        assert!(
            !name.is_empty() && name.len() <= 60,
            "rızanın adı 1 ile 60 harf arasındadır"
        );
        Self { name, version }
    }

    /// Kısa adı.\
    /// Its short name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Metnin sürümü.\
    /// The version of the text.
    #[must_use]
    pub const fn version(&self) -> u32 {
        self.version
    }
}

/// Kişinin bir konudaki son yanıtı.\
/// The last answer of a person on a matter.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Answer {
    /// Konunun kısa adı.\
    /// The short name of the matter.
    pub name: String,
    /// Kişinin gördüğü metnin sürümü.\
    /// The version of the text the person saw.
    pub version: u32,
    /// Kabul etti mi? Geri alınan ve reddedilen rızada `false` olur.\
    /// Did the person accept? It is `false` for consent that was withdrawn or refused.
    pub given: bool,
    /// Yanıtın zamanı.\
    /// When it was answered.
    pub at: Stamp,
    /// Yanıtı kaydeden: çoğunlukla kişinin kendisi, kâğıttaki onayı giren bir görevli de olabilir.\
    /// Who recorded the answer: mostly the person, but it can also be a clerk who enters an approval on
    /// paper.
    pub who: String,
}

const ID: Column<Id> = Column::new("id");
const PERSON: Column<Id> = Column::new("person");
const NAME: Column<String> = Column::text("name", 60);
const VERSION: Column<i64> = Column::new("text_version");
const GIVEN: Column<bool> = Column::new("given");
const AT: Column<Stamp> = Column::new("at");
const WHO: Column<String> = Column::text("who", 100);

const COLUMNS: &[&dyn AnyColumn] = &[&ID, &PERSON, &NAME, &VERSION, &GIVEN, &AT, &WHO];
const INDEXES: &[Index] = &[Index::on(&["person"])];
const COMMON: Table = Table::new("turevia_consents", COLUMNS).indexes(INDEXES);
const TENANT: TenantTable = TenantTable::new("turevia_tenant_consents", COLUMNS).indexes(INDEXES);

const fn table<S: Scope>() -> Table<S> {
    let name = if S::OWNED {
        TENANT.name()
    } else {
        COMMON.name()
    };
    Table::new(name, COLUMNS).indexes(INDEXES)
}

/// Kurum ayrımı olmayan uygulamanın rıza tablosu.\
/// The consent table of an app that does not separate tenants.
#[must_use]
pub fn schema() -> Schema {
    Schema::new("turevia_consents", &[&COMMON])
}

/// Kurumların rıza tablosu.\
/// The consent table of the tenants.
#[must_use]
pub fn tenant_schema() -> Schema {
    Schema::new("turevia_tenant_consents", &[&TENANT])
}

/// Uygulamanın rıza istediği konular. Her yanıt yeni bir kayıttır; eskisi değişmez ve kanıt olarak durur.
/// Kişinin verisi silinince rıza kayıtları kalır, çünkü kişinin yalnız numarasını taşırlar.\
/// The matters the app asks consent for. Every answer is a new record; the old one does not change and stays
/// as proof. The consent records stay when the data of a person is erased, because they hold only the number
/// of the person.
///
/// ```
/// use turevia_db::Id;
/// use turevia_privacy::{Consent, Consents};
///
/// const NEWS: Consent = Consent::new("newsletter", 1);
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # let db = turevia_sqlite::memory();
/// turevia_privacy::schema().upgrade(&db).await?;
/// let consents = Consents::new(&[NEWS]);
/// let ada = Id::new();
/// assert_eq!(consents.to_ask(&db, ada).await?, [NEWS]);
///
/// consents.give(&db, ada, NEWS, "user-7").await?;
/// assert!(consents.is_given(&db, ada, NEWS).await?);
///
/// // Metnin yeni sürümü yeniden sorulur.
/// // The new version of the text is asked for again.
/// let newer = Consent::new("newsletter", 2);
/// assert_eq!(Consents::new(&[newer]).to_ask(&db, ada).await?, [newer]);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
#[must_use]
pub struct Consents {
    all: Vec<Consent>,
    clock: Clock,
}

impl Consents {
    /// Verilen konular.\
    /// The given matters.
    ///
    /// # Panics
    ///
    /// Aynı ad iki kez verilirse durur.\
    /// Stops if the same name is given twice.
    pub fn new(all: &[Consent]) -> Self {
        for (at, one) in all.iter().enumerate() {
            let same = all[..at].iter().any(|other| other.name == one.name);
            assert!(!same, "{} rızası iki kez tanımlı", one.name);
        }
        Self {
            all: all.to_vec(),
            clock: Clock::system(),
        }
    }

    /// Saati değiştirir; sınamada elle ilerletilen saat verilir.\
    /// Changes the clock; in a test a clock moved by hand is given.
    pub fn with_clock(mut self, clock: Clock) -> Self {
        self.clock = clock;
        self
    }

    /// Kişi, metnin bu sürümünü kabul etti.\
    /// The person accepted this version of the text.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa veya `who` 100 harften uzunsa.\
    /// If the database cannot be reached or `who` is longer than 100 letters.
    pub async fn give<A: Access>(
        &self,
        db: &A,
        person: Id,
        consent: Consent,
        who: &str,
    ) -> Result<()> {
        self.answer(db, person, consent, who, true).await
    }

    /// Kişi reddetti veya verdiği rızayı geri aldı. Metin değişmedikçe yeniden sorulmaz.\
    /// The person refused or withdrew the consent given before. It is not asked for again unless the text
    /// changes.
    ///
    /// # Errors
    ///
    /// [`give`](Self::give) gibi.\
    /// Like [`give`](Self::give).
    pub async fn refuse<A: Access>(
        &self,
        db: &A,
        person: Id,
        consent: Consent,
        who: &str,
    ) -> Result<()> {
        self.answer(db, person, consent, who, false).await
    }

    async fn answer<A: Access>(
        &self,
        db: &A,
        person: Id,
        consent: Consent,
        who: &str,
        given: bool,
    ) -> Result<()> {
        let add = table::<A::Scope>()
            .insert()
            .set(&ID, Id::new())
            .set(&PERSON, person)
            .set(&NAME, consent.name)
            .set(&VERSION, i64::from(consent.version))
            .set(&GIVEN, given)
            .set(&AT, self.clock.now())
            .set(&WHO, who);
        db.run(&add).await.map(|_| ())
    }

    /// Kişinin bütün yanıtları, en yenisi önde.\
    /// All answers of the person, the newest first.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn history<A: Access>(&self, db: &A, person: Id) -> Result<Vec<Answer>> {
        let own = table::<A::Scope>().select().filter(PERSON.is(person));
        let mut rows = db.read(&own).await?;
        // Aynı anda verilen iki yanıtın sırası, sırayla artan kayıt numarasındadır.
        // The order of two answers given at the same moment is in the record number, which goes up.
        rows.sort_by_key(|row| std::cmp::Reverse((row.get(&AT), row.get(&ID))));
        Ok(rows.iter().map(read).collect())
    }

    /// Kişi metnin şimdiki sürümüne rıza veriyor mu?\
    /// Does the person consent to the current version of the text?
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn is_given<A: Access>(&self, db: &A, person: Id, consent: Consent) -> Result<bool> {
        let all = self.history(db, person).await?;
        let last = all.iter().find(|answer| answer.name == consent.name);
        Ok(last.is_some_and(|last| last.given && last.version == consent.version))
    }

    /// Kişiye sorulacak konular: hiç sorulmamış olanlar ve metni son yanıttan sonra değişenler.\
    /// The matters to ask the person: those never asked and those whose text changed after the last answer.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn to_ask<A: Access>(&self, db: &A, person: Id) -> Result<Vec<Consent>> {
        let answers = self.history(db, person).await?;
        let open = self.all.iter().filter(|one| {
            let last = answers.iter().find(|answer| answer.name == one.name);
            last.is_none_or(|last| last.version < one.version)
        });
        Ok(open.copied().collect())
    }
}

fn read(row: &Row) -> Answer {
    Answer {
        name: row.get(&NAME),
        version: u32::try_from(row.get(&VERSION)).unwrap_or(0),
        given: row.get(&GIVEN),
        at: row.get(&AT),
        who: row.get(&WHO),
    }
}
