//! Verilen iznin kapsamı ve kayda göre süzme.\
//! The extent of a permission that was given and filtering by record.

use turevia_audit::AuditedWork;
use turevia_db::{Access, Column, Common, Error, Filter, Id, Result, Scope, Table, Together};
use turevia_validation::Kind;

use crate::guard::{Plain, Reads};
use crate::table::{ABOVE, ACCOUNT, BELOW, PERMISSION, RECORD, SUBJECT, given, shares, tree};
use crate::{Actor, Extent, Guard, Permission, Rights};

/// Kayda göre izin verilen bir tablo: kaydı kimin girdiğini ve hangi birimin olduğunu tutan sütunlar.\
/// A table whose permissions depend on the record: the columns that hold who added a record and of which unit it
/// is.
///
/// ```
/// use turevia_access::Records;
/// use turevia_db::{Column, Id, TenantTable, Tenanted};
///
/// const ID: Column<Id> = Column::new("id");
/// const ADDED_BY: Column<Id> = Column::new("added_by");
/// const UNIT: Column<Option<Id>> = Column::new("unit").links_tenant(&turevia_access::TENANT_UNITS);
/// const CUSTOMERS: TenantTable = TenantTable::new("customers", &[&ID, &ADDED_BY, &UNIT]);
///
/// const OWNED: Records<Tenanted> = Records::new(CUSTOMERS, &ID).owner(&ADDED_BY).unit(&UNIT);
/// # let _ = OWNED;
/// ```
#[derive(Debug, Clone, Copy)]
#[must_use]
pub struct Records<S: Scope = Common> {
    table: Table<S>,
    id: &'static Column<Id>,
    owner: Option<&'static Column<Id>>,
    unit: Option<&'static Column<Option<Id>>>,
    shared: bool,
}

impl<S: Scope> Records<S> {
    /// Tablo ve kayıt numarası. Başka sütun verilmezse daraltılmış izin hiçbir kaydı açmaz.\
    /// The table and the record number. If no other column is given a narrowed permission opens no record.
    pub const fn new(table: Table<S>, id: &'static Column<Id>) -> Self {
        Self {
            table,
            id,
            owner: None,
            unit: None,
            shared: false,
        }
    }

    /// Kaydı giren kişinin hesabını tutan sütun.\
    /// The column that holds the account of the person who added the record.
    pub const fn owner(mut self, column: &'static Column<Id>) -> Self {
        self.owner = Some(column);
        self
    }

    /// Kaydın birimini tutan sütun.\
    /// The column that holds the unit of the record.
    pub const fn unit(mut self, column: &'static Column<Option<Id>>) -> Self {
        self.unit = Some(column);
        self
    }

    /// Kaydın sahibi onu seçtiği kişilere de açabilir.\
    /// The owner of a record can also open it to the people they choose.
    pub const fn shared(mut self) -> Self {
        self.shared = true;
        self
    }
}

/// Verilen izin: kişinin hangi kayıtlarda işlem yapabileceği.\
/// The permission that was given: in which records the person can do the operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    pub(crate) permission: &'static str,
    pub(crate) extent: Extent,
    pub(crate) account: Option<Id>,
    pub(crate) unit: Option<Id>,
}

impl Grant {
    /// İznin kapsamı.\
    /// The extent of the permission.
    #[must_use]
    pub const fn extent(&self) -> Extent {
        self.extent
    }

    /// Yeni kaydın sahibi olarak yazılacak hesap; iş bir kişinin değilse `None`.\
    /// The account to be written as the owner of a new record; `None` if the work is not of a person.
    #[must_use]
    pub const fn account(&self) -> Option<Id> {
        self.account
    }

    /// Yeni kaydın birimi olarak yazılacak birim: kişinin birimi.\
    /// The unit to be written as that of a new record: the unit of the person.
    #[must_use]
    pub const fn unit(&self) -> Option<Id> {
        self.unit
    }

    /// Kişinin kapsamındaki kayıtlar. Listeye, sayıma ve tek kaydın koşuluna eklenir; kapsam dışındaki kayıt
    /// hiç yokmuş gibi “bulunamadı” yanıtını alır.\
    /// The records within the extent of the person. It is added to a list, a count and the condition of a single
    /// record; a record outside the extent gets a “not found” answer as if it did not exist.
    ///
    /// ```
    /// use turevia_access::{Grant, Records};
    /// use turevia_db::{Column, Id, Result, Row, Table, Db};
    ///
    /// const ID: Column<Id> = Column::new("id");
    /// const ADDED_BY: Column<Id> = Column::new("added_by");
    /// const NOTES: Table = Table::new("notes", &[&ID, &ADDED_BY]);
    /// const OWNED: Records = Records::new(NOTES, &ID).owner(&ADDED_BY);
    ///
    /// async fn notes(db: &Db, grant: &Grant) -> Result<Vec<Row>> {
    ///     db.read(&NOTES.select().filter(grant.only(&OWNED))).await
    /// }
    /// # let _ = notes;
    /// ```
    pub fn only<S: Scope>(&self, records: &Records<S>) -> Filter {
        let account = match (self.extent, self.account) {
            (Extent::All, _) => return Filter::all([]),
            (_, None) => return Filter::any([]),
            (_, Some(account)) => account,
        };
        let mut ways = Vec::new();
        if let Some(owner) = records.owner {
            ways.push(owner.is(account));
        }
        if let (Extent::Unit, Some(unit), Some(own)) = (self.extent, records.unit, self.unit) {
            ways.push(unit.is_in(&tree::<S>(), &BELOW, ABOVE.is(own)));
        }
        if records.shared {
            let mine = SUBJECT.is(records.table.name()).and(ACCOUNT.is(account));
            let mine = mine.and(PERMISSION.is(self.permission));
            ways.push(records.id.is_in(&shares::<S>(), &RECORD, mine));
        }
        Filter::any(ways)
    }
}

/// Kaydın açıldığı kişi.\
/// A person a record is opened to.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Share {
    /// Hesabı.\
    /// Their account.
    pub account: Id,
    /// Açılan izinlerin adları.\
    /// The names of the permissions that are open.
    pub permissions: Vec<String>,
}

impl Guard {
    /// Kaydı başka bir üyeye verilen izinler için açar; eskileri bunlarla değişir, liste boşsa paylaşım biter.
    /// Paylaşım rolün yerine geçmez: kişinin rolü izni vermiyorsa kayıt ona yine kapalıdır.\
    /// Opens a record to another member for the given permissions; they take the place of the old ones, and if
    /// the list is empty the sharing ends. Sharing does not stand in for a role: if the role of the person does
    /// not give the permission the record is still closed to them.
    ///
    /// # Errors
    ///
    /// Açılacak izin kendisinde yoksa “izin yok”; kaydı giren kişi değilse, kayıt veya öteki üye yoksa
    /// “bulunamadı” hatası. Tablo paylaşılamıyorsa “beklenmeyen” hata.\
    /// A “not allowed” error if they do not have the permission to be opened themselves; a “not found” error if
    /// they are not the one who added the record or there is no such record or other member. An “unexpected”
    /// error if the table cannot be shared.
    pub async fn share<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        records: &Records<A::Scope>,
        record: Id,
        with: Id,
        permissions: &[Permission],
    ) -> Result<()> {
        let mut work = self.trail.begin(db, &actor.who).await?;
        let rights = self.load(&mut work, actor, db.owner()).await?;
        self.owned(&mut work, &rights, records, record).await?;
        for permission in permissions {
            self.decide(&rights, permission)?;
        }
        let member = given::<A::Scope>().select().filter(ACCOUNT.is(with));
        if !permissions.is_empty() && work.rows(&member).await?.is_empty() {
            return Err(Error::new(Kind::NotFound, "there is no such member"));
        }
        let table = shares::<A::Scope>();
        let own = SUBJECT.is(records.table.name()).and(RECORD.is(record));
        let own = own.and(ACCOUNT.is(with));
        let old = work.rows(&table.select().filter(own.clone())).await?;
        let old: Vec<String> = old.iter().map(|row| row.get(&PERMISSION)).collect();
        for name in &old {
            if !permissions.iter().any(|one| one.name() == name) {
                let gone = own.clone().and(PERMISSION.is(name.as_str()));
                work.run(&table.delete(gone)).await?;
            }
        }
        for permission in permissions {
            if !old.iter().any(|one| one == permission.name()) {
                let add = table.insert().set(&SUBJECT, records.table.name());
                let add = add.set(&RECORD, record).set(&ACCOUNT, with);
                work.run(&add.set(&PERMISSION, permission.name())).await?;
            }
        }
        work.commit().await
    }

    /// Kaydın açıldığı kişiler. Yalnız kaydı giren kişi görebilir.\
    /// The people a record is opened to. Only the one who added the record can see them.
    ///
    /// # Errors
    ///
    /// [`share`](Self::share) gibi.\
    /// Like [`share`](Self::share).
    pub async fn shares<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        records: &Records<A::Scope>,
        record: Id,
    ) -> Result<Vec<Share>> {
        let rights = self.rights(db, actor).await?;
        self.owned(&mut Plain(db), &rights, records, record).await?;
        let own = SUBJECT.is(records.table.name()).and(RECORD.is(record));
        let own = shares::<A::Scope>().select().filter(own);
        let mut all: Vec<Share> = Vec::new();
        for row in db.read(&own.up(&ACCOUNT).up(&PERMISSION)).await? {
            let (account, permission) = (row.get(&ACCOUNT), row.get(&PERMISSION));
            match all.last_mut().filter(|one| one.account == account) {
                Some(one) => one.permissions.push(permission),
                None => all.push(Share {
                    account,
                    permissions: vec![permission],
                }),
            }
        }
        Ok(all)
    }

    /// Silinen kaydın paylaşımlarını da siler; kaydı silen işin içinde çağrılır.\
    /// Deletes the shares of a deleted record too; it is called within the work that deletes the record.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn unshare<W: Together>(
        &self,
        work: &mut AuditedWork<W>,
        records: &Records<W::Scope>,
        record: Id,
    ) -> Result<()> {
        let own = SUBJECT.is(records.table.name()).and(RECORD.is(record));
        work.run(&shares::<W::Scope>().delete_all(own)).await?;
        Ok(())
    }

    /// Kaydın sahibi bu kişi mi? Kurulum ve arka plan işi her kaydın sahibi sayılır.\
    /// Is this person the owner of the record? Installing and background jobs count as the owner of every record.
    async fn owned<R: Reads>(
        &self,
        from: &mut R,
        rights: &Rights,
        records: &Records<R::Scope>,
        record: Id,
    ) -> Result<()> {
        let (true, Some(owner)) = (records.shared, records.owner) else {
            let text = format!("the records of {} are not shared", records.table.name());
            return Err(Error::new(Kind::Unexpected, text));
        };
        let one = records.table.select().filter(records.id.is(record));
        let one = from.rows(&one.only(&[records.id, owner])).await?;
        // Başkasının kaydı, hiç olmayan kayıtla aynı yanıtı alır.
        // A record of someone else gets the same answer as one that does not exist.
        let own = |owner| rights.trusted || (rights.is_member() && rights.account == Some(owner));
        match one.first() {
            Some(row) if own(row.get(owner)) => Ok(()),
            _ => Err(Error::new(Kind::NotFound, "there is no such record")),
        }
    }
}
