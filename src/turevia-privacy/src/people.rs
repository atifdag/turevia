use serde_json::{Map, Value as Json, json};
use turevia_audit::{Event, Trail, Who};
use turevia_db::{Access, Id, Result, Row, Schema, Scope, Table, Value};

/// Kişi verisi taşıyan tablolar. Liste tablo tanımlarından çıkar; kişiyi gösteren sütunu
/// ([`Column::person`](turevia_db::Column::person)) olan hiçbir tablo unutulmaz.\
/// The tables that hold data of persons. The list comes from the table definitions; no table that has a
/// column pointing to a person ([`Column::person`](turevia_db::Column::person)) is forgotten.
///
/// Varsayılan olarak kayıt yerinde kalır, yalnız kişisel değerleri kalkar; böylece fatura gibi saklanması
/// gereken kayıtlar durur. Kaydın bütünüyle silineceği tablolar [`deletes`](Self::deletes) ile söylenir.\
/// By default a record stays and only its personal values are removed; so records that must be kept, such as
/// invoices, stay. The tables whose records are deleted as a whole are told with
/// [`deletes`](Self::deletes).
#[derive(Debug, Clone)]
#[must_use]
pub struct People<S: Scope> {
    tables: Vec<(Table<S>, bool)>,
}

/// Bir kişinin dışa verilen verisi.\
/// The exported data of a person.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Export {
    /// Kişinin numarası.\
    /// The number of the person.
    pub person: Id,
    /// Kişinin verisi bulunan tablolar.\
    /// The tables that hold data of the person.
    pub tables: Vec<ExportTable>,
}

/// Bir tablodaki kayıtlar.\
/// The records in a table.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExportTable {
    /// Tablonun adı.\
    /// The name of the table.
    pub name: &'static str,
    /// Kişinin kayıtları.\
    /// The records of the person.
    pub records: Vec<ExportRecord>,
}

/// Bir kayıttaki kişisel değerler: sütunun adı ve yazısı. Boş değerler yer almaz.\
/// The personal values in a record: the name of the column and its text. Empty values are left out.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExportRecord {
    /// Değerler, tablodaki sıralarıyla.\
    /// The values in the order of the table.
    pub fields: Vec<(&'static str, String)>,
}

/// Silmenin sonucu.\
/// The result of erasing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Erased {
    /// Kişisel değerleri kaldırılan kayıtlar.\
    /// Records whose personal values were removed.
    pub cleared: u64,
    /// Silinen kayıtlar.\
    /// Records that were deleted.
    pub deleted: u64,
    /// Değişiklik izinde kişisel değerleri silinen satırlar.\
    /// Entries in the record of changes whose personal values were erased.
    pub entries: u64,
}

impl Export {
    /// Kişiye verilecek JSON yazısı.\
    /// The JSON text to be given to the person.
    #[must_use]
    pub fn json(&self) -> String {
        let record = |record: &ExportRecord| {
            let fields = record.fields.iter();
            let fields = fields.map(|(name, text)| ((*name).to_owned(), Json::from(text.as_str())));
            Json::Object(fields.collect::<Map<_, _>>())
        };
        let table = |table: &ExportTable| {
            let records: Vec<_> = table.records.iter().map(record).collect();
            (table.name.to_owned(), Json::from(records))
        };
        let tables: Map<_, _> = self.tables.iter().map(table).collect();
        json!({ "person": self.person.to_string(), "tables": tables }).to_string()
    }
}

impl<S: Scope> People<S> {
    /// Tanımdaki kişi tabloları. Kurumlara ait tablolarla kurumsuz tablolar ayrı birer `People` ister.\
    /// The person tables in the definition. Tables that belong to tenants and tables that do not each need a
    /// `People` of their own.
    pub fn of(schema: &Schema) -> Self {
        let tables = Vec::new();
        Self { tables }.and(schema)
    }

    /// Başka bir modülün tablolarını ekler.\
    /// Adds the tables of another module.
    pub fn and(mut self, schema: &Schema) -> Self {
        let all = schema.of_persons().into_iter();
        self.tables.extend(all.map(|table| (table, false)));
        self
    }

    /// Bu tabloda kişinin kayıtları bütünüyle silinir.\
    /// In this table the records of the person are deleted as a whole.
    ///
    /// # Panics
    ///
    /// Tablo listede yoksa durur.\
    /// Stops if the table is not in the list.
    pub fn deletes(mut self, table: &Table<S>) -> Self {
        let name = table.name();
        let found = self.tables.iter_mut().find(|(one, _)| one.name() == name);
        let (_, deletes) = found.unwrap_or_else(|| panic!("{name} tablosunda kişi yok"));
        *deletes = true;
        self
    }

    /// Kişinin bütün verisi. Şifreli değerler açılmış gelir; yazı kişinin kendisine verilir, günlüğe
    /// yazılmaz.\
    /// All the data of the person. Sealed values come opened; the text is given to the person, not written to
    /// the log.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa veya şifreli sütun anahtarsız okunursa.\
    /// If the database cannot be reached or a sealed column is read without keys.
    pub async fn export<A: Access<Scope = S>>(&self, db: &A, person: Id) -> Result<Export> {
        let mut tables = Vec::new();
        for (table, _) in &self.tables {
            let own = table.select().filter(table.of_person(person));
            let rows = db.read(&own).await?;
            let records = rows.iter().map(|row| record(table, row));
            let records: Vec<_> = records.filter(|one| !one.fields.is_empty()).collect();
            if !records.is_empty() {
                let name = table.name();
                tables.push(ExportTable { name, records });
            }
        }
        Ok(Export { person, tables })
    }

    /// Kişinin verisini siler. Tablolar ve değişiklik izi tek işte değişir; biri olmazsa hiçbiri olmaz. İze
    /// yalnız kimin hangi numaralı kişiyi sildiği yazılır. Kişinin verisi kalmadıysa iz de yazılmaz.\
    /// Erases the data of the person. The tables and the record of changes are changed in one piece of work;
    /// if one fails none happens. Only who erased the person with which number is written to the record.
    /// If no data of the person is left, nothing is recorded either.
    ///
    /// Alınmış yedeklerdeki veri silinmez; yedekler süresi dolunca atılır.\
    /// Data in backups that were taken before is not erased; backups are thrown away when their time is up.
    ///
    /// # Errors
    ///
    /// Silinecek kaydı başka kayıtlar kullanıyorsa veya veritabanına ulaşılamazsa.\
    /// If other records use a record to be deleted or the database cannot be reached.
    pub async fn erase<A: Access<Scope = S>>(
        &self,
        db: &A,
        trail: &Trail,
        who: &Who,
        person: Id,
    ) -> Result<Erased> {
        let mut work = trail.begin(db, who).await?;
        let mut done = Erased::default();
        // Gösteren tablo gösterilenden sonra gelir; silme sondan başlar.
        // A table that points to another one comes after it; erasing starts from the end.
        for (table, deletes) in self.tables.iter().rev() {
            let own = table.of_person(person);
            if *deletes {
                done.deleted += work.run(&table.delete_all(own)).await?;
                continue;
            }
            for row in work.read(&table.select().filter(own)).await? {
                if let Some(write) = table.without_person(&row) {
                    done.cleared += work.run(&write).await?;
                }
            }
        }
        done.entries = work.forget(person).await?;
        if done != Erased::default() {
            work.note(Event::new("person_erased").about("", person.to_string()));
        }
        work.commit().await?;
        Ok(done)
    }
}

fn record<S: Scope>(table: &Table<S>, row: &Row) -> ExportRecord {
    let personal = table.columns().filter(|column| column.is_personal());
    let fields = personal.filter_map(|column| {
        let value = row.value(column.id())?;
        let text = match value {
            // Ham bilginin okunur bir yazısı yoktur; onaltılık yazılır.
            // Raw data has no readable text; it is written in hexadecimal.
            Value::Bytes(bytes) => bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
            value => value.written(column.kind()),
        };
        (!text.is_empty()).then(|| (column.id(), text))
    });
    ExportRecord {
        fields: fields.collect(),
    }
}
