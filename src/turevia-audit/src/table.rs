use turevia_db::{AnyColumn, Column, Id, Index, Schema, Scope, Table, TenantTable};

/// İz kaydının sütunları; listeyi süzmek ve sıralamak için.\
/// The columns of the record of changes, for filtering and sorting a list.
pub mod column {
    use turevia_db::{Column, Stamp};

    /// Kaydın sıra numarası; 1'den başlar ve boşluk bırakmaz.\
    /// The number of the entry; it starts at 1 and leaves no gaps.
    pub const NUMBER: Column<i64> = Column::new("number");
    /// Ne zaman olduğu.\
    /// When it happened.
    pub const AT: Column<Stamp> = Column::new("at");
    /// İşi yapanın türü: `user`, `job` veya `support`.\
    /// The kind of the one who did it: `user`, `job` or `support`.
    pub const WHO_KIND: Column<String> = Column::text("who_kind", 10);
    /// İşi yapanın kayıt numarası veya arka plan işinin adı.\
    /// The record number of the one who did it, or the name of the background job.
    pub const WHO: Column<String> = Column::text("who", 100);
    /// İsteğin numarası; günlükteki satırlar bununla bulunur.\
    /// The number of the request; the lines in the log are found with it.
    pub const REQUEST: Column<Option<String>> = Column::text("request", 100);
    /// Ne olduğu: `added`, `changed`, `deleted`, `support_opened`,
    /// `person_erased` veya uygulamanın kendi olayı.\
    /// What happened: `added`, `changed`, `deleted`, `support_opened`,
    /// `person_erased` or an event of the app's own.
    pub const ACTION: Column<String> = Column::text("action", 60);
    /// Hangi tabloda olduğu.\
    /// In which table it happened.
    pub const SUBJECT: Column<String> = Column::text("subject", 60);
    /// Hangi kayıtta olduğu.\
    /// In which record it happened.
    pub const RECORD: Column<String> = Column::text("record", 200);
}

pub(crate) use column::{ACTION, AT, NUMBER, RECORD, REQUEST, SUBJECT, WHO, WHO_KIND};

pub(crate) const FIELDS: Column<Option<String>> = Column::long_text("fields");
pub(crate) const DIGEST: Column<Option<String>> = Column::text("digest", 64);
/// Kaydın ait olduğu kişinin numarası.\
/// The number of the person the record belongs to.
pub(crate) const PERSON: Column<Option<Id>> = Column::new("person").since(2);
/// Kişisel değerler. Kişinin verisi silinince yalnız bu sütun boşalır; zincire girmediği için zincir
/// bozulmaz.\
/// The personal values. When the data of the person is erased only this column is emptied; it is not part of
/// the chain, so the chain does not break.
pub(crate) const PERSONAL: Column<Option<String>> = Column::long_text("personal").since(2);
/// Kişisel değerlerin özeti; zincire bu girer.\
/// The digest of the personal values; this is what goes into the chain.
pub(crate) const PERSONAL_DIGEST: Column<Option<String>> =
    Column::text("personal_digest", 64).since(2);

const COLUMNS: &[&dyn AnyColumn] = &[
    &NUMBER,
    &AT,
    &WHO_KIND,
    &WHO,
    &REQUEST,
    &ACTION,
    &SUBJECT,
    &RECORD,
    &FIELDS,
    &DIGEST,
    &PERSON,
    &PERSONAL,
    &PERSONAL_DIGEST,
];
const INDEXES: &[Index] = &[
    Index::on(&["at"]),
    Index::on(&["subject", "record"]),
    Index::on(&["person"]).since(2),
];

/// Ekrandaki listenin sütunlarının veritabanındaki karşılığı; sunucunun liste bağı
/// [`History::table`](crate::History::table), [`Trail::entries`](crate::Trail::entries) ve bununla
/// kurulur.\
/// What the columns of the list on the screen stand for in the database; the list link of the server is
/// built with [`History::table`](crate::History::table), [`Trail::entries`](crate::Trail::entries) and
/// this.
pub const LISTED: &[(&str, &dyn AnyColumn)] = &[
    ("at", &AT),
    ("who", &WHO),
    ("action", &ACTION),
    ("subject", &SUBJECT),
    ("record", &RECORD),
];

/// İzin son numarasını ve özetini tutan tek satır. İzi tutulan işler önce bu satırı alır; böylece aynı
/// kurumda sırayla yapılırlar ve numara boşluk bırakmaz.\
/// The single row that holds the last number and digest. Recorded work takes this row first, so it is done
/// one after another within a tenant and the numbers leave no gaps.
pub(crate) const NAME: Column<String> = Column::text("name", 10);
pub(crate) const LAST: Column<i64> = Column::new("last");
pub(crate) const LAST_DIGEST: Column<Option<String>> = Column::text("digest", 64);
pub(crate) const OWN: &str = "main";

const HEADS: &[&dyn AnyColumn] = &[&NAME, &LAST, &LAST_DIGEST];

const COMMON: Table = Table::new("turevia_audit", COLUMNS).indexes(INDEXES);
const COMMON_HEAD: Table = Table::new("turevia_audit_head", HEADS);
const TENANT: TenantTable = TenantTable::new("turevia_tenant_audit", COLUMNS).indexes(INDEXES);
const TENANT_HEAD: TenantTable = TenantTable::new("turevia_tenant_audit_head", HEADS);

pub(crate) const fn entries<S: Scope>() -> Table<S> {
    let name = if S::OWNED {
        TENANT.name()
    } else {
        COMMON.name()
    };
    Table::new(name, COLUMNS).indexes(INDEXES)
}

pub(crate) const fn heads<S: Scope>() -> Table<S> {
    let name = if S::OWNED {
        TENANT_HEAD.name()
    } else {
        COMMON_HEAD.name()
    };
    Table::new(name, HEADS)
}

/// Kurum ayrımı olmayan uygulamanın iz tabloları. Uygulamanın tablolarından ayrı sürümlenir; güncelleme
/// komutunda ikisi de çağrılır. Kurumlu uygulamada, kurum eklemek gibi hiçbir kuruma ait olmayan işlerin
/// izini de bunlar tutar.\
/// The tables of an app that does not separate tenants. Their version is separate from the app's own
/// tables; both are called in the update command. In an app with tenants they keep the record of work that
/// belongs to no tenant, such as adding a tenant.
#[must_use]
pub fn schema() -> Schema {
    Schema::new("turevia_audit", &[&COMMON, &COMMON_HEAD])
}

/// Kurumların iz tabloları; her kurumun izi ayrı numaralanır.
/// [`Tenants::upgrade`](turevia_db::Tenants::upgrade) ile kurulur.\
/// The tables of the tenants; the record of each tenant has its own numbers. They are made with
/// [`Tenants::upgrade`](turevia_db::Tenants::upgrade).
#[must_use]
pub fn tenant_schema() -> Schema {
    Schema::new("turevia_tenant_audit", &[&TENANT, &TENANT_HEAD])
}
