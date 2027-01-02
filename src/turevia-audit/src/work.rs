use std::fmt;

use turevia_db::{Access, ChangeKind, Clock, Error, Id, Result, Row, Select, Together, Write};
use turevia_validation::Kind;

use crate::entry::Line;
use crate::table::{LAST, LAST_DIGEST, NAME, OWN, PERSON, PERSONAL, entries, heads};
use crate::{Event, Field, Trail, Who};

/// İzi kendiliğinden tutulan iş. [`Trail::begin`] ile başlar, [`commit`](Self::commit) ile yazılır;
/// yazılmadan bırakılırsa değişiklik de izi de geri alınır.\
/// Work whose changes are recorded by themselves. It starts with [`Trail::begin`] and is written with
/// [`commit`](Self::commit); if it is let go without that, both the changes and their record are undone.
pub struct AuditedWork<W: Together> {
    work: W,
    who: Who,
    clock: Clock,
    values: bool,
    chained: bool,
    /// Kurumun son kaydının numarası ve özeti.\
    /// The number and the digest of the last entry of the tenant.
    last: i64,
    digest: String,
    lines: Vec<Line>,
    /// Verisi bu işte silinen kişiler.\
    /// The persons whose data is erased in this work.
    forgotten: Vec<Id>,
    failed: Option<Kind>,
}

impl<W: Together> fmt::Debug for AuditedWork<W> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AuditedWork({:?})", self.work)
    }
}

impl<W: Together> AuditedWork<W> {
    pub(crate) async fn begin<A>(trail: &Trail, db: &A, who: &Who) -> Result<Self>
    where
        A: Access<Work = W, Scope = W::Scope>,
    {
        let heads = heads::<W::Scope>();
        // Satırı değiştirmek onu bu iş bitene kadar tutar; değeri aynı kalır.
        // Changing the row holds it until this work ends; its value stays the same.
        let take = heads.update(NAME.is(OWN)).add(&LAST, 0);
        let mut work = db.begin().await?;
        match work.run(&take).await {
            Err(error) if error.kind() == Kind::NotFound => {
                // Kurumun ilk izi. Satır ayrı bir işte eklenir; aynı anda gelen ikinci istek onu bulur.
                // The first record of the tenant. The row is added in separate work; a second request at
                // the same time finds it.
                drop(work);
                let add = heads.insert().set(&NAME, OWN).set(&LAST, 0);
                match db.run(&add).await {
                    Err(error) if error.kind() != Kind::AlreadyExists => return Err(error),
                    _ => {}
                }
                work = db.begin().await?;
                work.run(&take).await?;
            }
            done => {
                done?;
            }
        }
        let head = work.read(&heads.select().filter(NAME.is(OWN))).await?;
        let Some(head) = head.first() else {
            return Err(Error::new(Kind::Unexpected, "the audit head is gone"));
        };
        let seed = || db.owner().map(|id| id.to_string()).unwrap_or_default();
        Ok(Self {
            work,
            who: who.clone(),
            clock: trail.clock.clone(),
            values: trail.values,
            chained: trail.chained,
            last: head.get(&LAST),
            digest: head.get(&LAST_DIGEST).unwrap_or_else(seed),
            lines: Vec::new(),
            forgotten: Vec::new(),
            failed: None,
        })
    }

    /// Kaydı ekler, değiştirir veya siler ve her kaydın değişikliğini ize yazar; etkilenen kayıt sayısını
    /// verir. Değeri aynı kalan kayıt için iz tutulmaz.\
    /// Adds, changes or deletes a record, writes the change of each record and gives the number of records
    /// it affected. Nothing is recorded for a record whose values stay the same.
    ///
    /// # Errors
    ///
    /// [`Db::run`](turevia_db::Db::run) gibi.\
    /// Like [`Db::run`](turevia_db::Db::run).
    pub async fn run(&mut self, write: &Write<W::Scope>) -> Result<u64> {
        let old = match write.before() {
            Some(before) => Some(self.work.read(&before).await?),
            None => None,
        };
        let count = self.work.run(write).await?;
        let Some(old) = old else {
            self.record(write, None)?;
            return Ok(count);
        };
        if count != old.len() as u64 {
            // Kaydı bu arada izsiz bir iş değiştirmiş; eski değer artık doğru değil.
            // Work without a record changed it in the meantime; the old value is no longer right.
            self.failed = Some(Kind::ChangedByOther);
            let text = "the records changed while their audit entries were prepared";
            return Err(Error::new(Kind::ChangedByOther, text));
        }
        for row in &old {
            self.record(write, Some(row))?;
        }
        Ok(count)
    }

    /// Çok sayıda kaydı birlikte ekler; her biri ize ayrı yazılır.\
    /// Adds many records together; each is recorded separately.
    ///
    /// # Errors
    ///
    /// [`Db::insert_all`](turevia_db::Db::insert_all) gibi.\
    /// Like [`Db::insert_all`](turevia_db::Db::insert_all).
    pub async fn insert_all(&mut self, rows: &[Write<W::Scope>]) -> Result<u64> {
        let count = self.work.insert_all(rows).await?;
        for row in rows {
            self.record(row, None)?;
        }
        Ok(count)
    }

    /// Uygulamanın kendi olayını ize yazar.\
    /// Records an event of the app's own.
    pub fn note(&mut self, event: Event) {
        let line = self.line(&event.action, &event.subject, &event.record);
        self.lines.push(line.fields(event.fields, event.person));
    }

    /// Sorgunun bu iş içindeki kayıtları.\
    /// The records of a query within this work.
    ///
    /// # Errors
    ///
    /// [`Db::read`](turevia_db::Db::read) gibi.\
    /// Like [`Db::read`](turevia_db::Db::read).
    pub async fn read(&mut self, select: &Select<W::Scope>) -> Result<Vec<Row>> {
        self.work.read(select).await
    }

    /// Kişinin bütün izdeki kişisel değerlerini siler; bu işte yazılanlar da değersiz kalır. Kimin neyi ne
    /// zaman değiştirdiği durur ve zincir bozulmaz; kişinin yerinde yalnız numarası kalır. Silinen kayıt
    /// sayısını verir.\
    /// Erases the personal values of a person in the whole record; the ones written in this work are left
    /// without values too. Who changed what and when stays and the chain does not break; only the number of
    /// the person is left in their place. It gives the number of entries that were erased.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn forget(&mut self, person: Id) -> Result<u64> {
        let own = PERSON.is(person).and(PERSONAL.is_empty().not());
        let erase = entries::<W::Scope>().update_all(own).set(&PERSONAL, None);
        let count = self.work.run(&erase).await?;
        self.forgotten.push(person);
        Ok(count)
    }

    /// İzi tutulmayan iş: sayaç artırmak gibi önemsiz değişiklikler ve kendi yazdığınız komutlar. Aynı
    /// işin içindedir, birlikte yazılır.\
    /// Work that is not recorded: unimportant changes such as raising a counter, and commands you write
    /// yourself. It is within the same work and is written together with it.
    pub const fn quiet(&mut self) -> &mut W {
        &mut self.work
    }

    /// Değişikliklerin hepsini izleriyle birlikte yazar.\
    /// Writes all the changes together with their record.
    ///
    /// # Errors
    ///
    /// Değişiklik veya izi yazılamazsa; o zaman ikisi de geri alınmıştır.\
    /// If the changes or their record cannot be written; both are undone then.
    pub async fn commit(self) -> Result<()> {
        self.seal().await?.commit().await
    }

    /// İzi yazar ve işi bitirmeden verir. İstek anahtarının yanıtı gibi, aynı işte yazılacak son bir şey
    /// daha varsa kullanılır; iş ancak dönen değerin `commit` çağrısıyla kalıcı olur.\
    /// Writes the record and gives the work back without ending it. It is used if one last thing is still
    /// to be written in the same work, such as the response of a request key; the work lasts only with the
    /// `commit` of what is returned.
    ///
    /// # Errors
    ///
    /// İz yazılamazsa; o zaman değişiklikler de geri alınmıştır.\
    /// If the record cannot be written; the changes are undone too then.
    pub async fn seal(mut self) -> Result<W> {
        if let Some(kind) = self.failed {
            return Err(Error::new(kind, "an earlier step of the work had failed"));
        }
        if self.lines.is_empty() {
            return Ok(self.work);
        }
        let mut rows = Vec::with_capacity(self.lines.len());
        for line in &mut self.lines {
            self.last += 1;
            line.number = self.last;
            if line
                .person
                .is_some_and(|person| self.forgotten.contains(&person))
            {
                line.personal = None;
            }
            let digest = self.chained.then(|| line.digest(&self.digest));
            if let Some(digest) = &digest {
                self.digest.clone_from(digest);
            }
            rows.push(line.write(digest));
        }
        self.work.insert_all(&rows).await?;
        let heads = heads::<W::Scope>();
        let end = heads.update(NAME.is(OWN)).set(&LAST, self.last);
        let digest = self.chained.then_some(self.digest);
        self.work.run(&end.set(&LAST_DIGEST, digest)).await?;
        Ok(self.work)
    }

    fn line(&self, action: &str, subject: &str, record: &str) -> Line {
        Line::new(&self.who, self.clock.now()).what(action, subject, record)
    }

    fn record(&mut self, write: &Write<W::Scope>, before: Option<&Row>) -> Result<()> {
        let change = write.change(before).inspect_err(|error| {
            self.failed = Some(error.kind());
        })?;
        if change.fields.is_empty() && change.kind == ChangeKind::Changed {
            return Ok(());
        }
        let action = match change.kind {
            ChangeKind::Added => "added",
            ChangeKind::Changed => "changed",
            ChangeKind::Deleted => "deleted",
        };
        let line = self.line(action, change.table, &change.record);
        let fields: Vec<Field> = change.fields.into_iter().map(Field::from).collect();
        let fields = if self.values { fields } else { Vec::new() };
        self.lines.push(line.fields(fields, change.person));
        Ok(())
    }
}
