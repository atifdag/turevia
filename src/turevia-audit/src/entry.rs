use sha2::{Digest, Sha256};
use turevia_data::{Cell, Row as Shown};
use turevia_db::{FieldChange, Id, Row, Scope, Stamp, Type, Value, Write, Zone};

use crate::table::{
    ACTION, AT, DIGEST, FIELDS, NUMBER, PERSON, PERSONAL, PERSONAL_DIGEST, RECORD, REQUEST,
    SUBJECT, WHO, WHO_KIND, entries,
};
use crate::{Field, Who, WhoKind, field};

/// Uzun bir metnin ize yazılan en çok harfi; ekli bir belge izi şişirmesin.\
/// The most letters of a long text written to the record, so that an attached document does not swell it.
const LONGEST: usize = 2000;

/// Kayıt sütununa sığan harf; sondaki “…” için bir harf kalır.\
/// The letters that fit the record column; one is left for the “…” at the end.
const RECORD_LENGTH: usize = 199;

/// İzin bir kaydı.\
/// An entry in the record of changes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Entry {
    /// Sıra numarası.\
    /// Its number.
    pub number: i64,
    /// Ne zaman olduğu.\
    /// When it happened.
    pub at: Stamp,
    /// Kimin yaptığı.\
    /// Who did it.
    pub who: Who,
    /// Ne olduğu: `added`, `changed`, `deleted`, `support_opened`,
    /// `person_erased` veya uygulamanın kendi olayı.\
    /// What happened: `added`, `changed`, `deleted`, `support_opened`,
    /// `person_erased` or an event of the app's own.
    pub action: String,
    /// Hangi tabloda.\
    /// In which table.
    pub subject: String,
    /// Hangi kayıtta.\
    /// In which record.
    pub record: String,
    /// Neyin neyden neye değiştiği; değerler yazılmıyorsa boştur.\
    /// What changed from what to what; empty if values are not written.
    pub fields: Vec<Field>,
}

impl From<FieldChange> for Field {
    fn from(change: FieldChange) -> Self {
        // Ham bilginin okunur bir yazısı yoktur; yalnız değiştiği yazılır.
        // Raw data has no readable text; only the fact that it changed is written.
        let secret = change.secret || change.kind == Type::Bytes;
        let text = |value: &Value| {
            let given = !secret && *value != Value::Empty;
            given.then(|| shown(&value.written(change.kind), LONGEST))
        };
        Self {
            name: change.name.to_owned(),
            secret,
            personal: change.personal && !secret,
            before: text(&change.before),
            after: text(&change.after),
        }
    }
}

fn shown(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

impl From<&Row> for Entry {
    /// İzin [`Trail::entries`](crate::Trail::entries) ile okunan kaydı.\
    /// The entry read with [`Trail::entries`](crate::Trail::entries).
    fn from(row: &Row) -> Self {
        let mut fields = field::read(row.get(&FIELDS).as_deref().unwrap_or_default());
        if let Some(personal) = row.get(&PERSONAL) {
            field::join(&mut fields, &personal);
        }
        Self {
            number: row.get(&NUMBER),
            at: row.get(&AT),
            who: Who {
                kind: WhoKind::of(&row.get(&WHO_KIND)),
                id: row.get(&WHO),
                request: row.get(&REQUEST),
            },
            action: row.get(&ACTION),
            subject: row.get(&SUBJECT),
            record: row.get(&RECORD),
            fields,
        }
    }
}

impl Entry {
    /// Ekrandaki listenin satırı; [`History`](crate::History) okur. Zaman, verilen bölgenin saatiyle yazar.
    /// Kişi ve kayıt numaralarıyla gider; adları [`name_rows`](crate::name_rows) ekler.\
    /// A row of the list on the screen; [`History`](crate::History) reads it. The time is written in the
    /// clock of the given region. The person and the record go with their numbers;
    /// [`name_rows`](crate::name_rows) adds the names.
    #[must_use]
    pub fn row(&self, zone: Zone) -> Shown {
        let named = |id: &str| Cell::choice(id, "");
        let at = zone.date_time(self.at).map_or(Cell::Empty, Cell::DateTime);
        Shown::new(
            self.number.to_string(),
            [
                at,
                named(&self.who.id),
                named(&self.action),
                named(&self.subject),
                named(&self.record),
                Cell::Text(self.who.kind.id().to_owned()),
                Cell::Text(field::write(&self.fields)),
            ],
        )
    }
}

/// Tabloya yazılan kayıt. Özet bu yazılar üzerinden alınır; okunan kayıt da aynı yazıları verir.\
/// The entry as it is written to the table. The digest is taken over these texts; an entry that is read
/// gives the same texts.
pub(crate) struct Line {
    pub(crate) number: i64,
    pub(crate) at: Stamp,
    pub(crate) who_kind: String,
    pub(crate) who: String,
    pub(crate) request: Option<String>,
    pub(crate) action: String,
    pub(crate) subject: String,
    pub(crate) record: String,
    pub(crate) fields: Option<String>,
    pub(crate) person: Option<Id>,
    pub(crate) personal: Option<String>,
    pub(crate) personal_digest: Option<String>,
}

impl Line {
    pub(crate) fn new(who: &Who, at: Stamp) -> Self {
        // Veritabanı sondaki boşlukları yazmaz; özet de onları saymamalıdır.
        // The database does not write spaces at the end; the digest must not count them either.
        let trimmed = |text: &str| text.trim_end_matches(' ').to_owned();
        Self {
            number: 0,
            at,
            who_kind: who.kind.id().to_owned(),
            who: trimmed(&who.id),
            request: who.request.as_deref().map(trimmed),
            action: String::new(),
            subject: String::new(),
            record: String::new(),
            fields: None,
            person: None,
            personal: None,
            personal_digest: None,
        }
    }

    /// Ne olduğunu ekler.\
    /// Adds what happened.
    pub(crate) fn what(mut self, action: &str, subject: &str, record: &str) -> Self {
        let trimmed = |text: &str| text.trim_end_matches(' ').to_owned();
        self.action = trimmed(action);
        self.subject = trimmed(subject);
        // Anahtarı çok uzun olan kaydın izi, başındaki harflerle yazılır.
        // For a record with a very long key, only the first letters of the key are written.
        self.record = trimmed(&shown(record, RECORD_LENGTH));
        self
    }

    pub(crate) fn fields(mut self, mut fields: Vec<Field>, person: Option<Id>) -> Self {
        self.person = person;
        self.personal = field::split(&mut fields);
        self.personal_digest = self.personal.as_deref().map(digest);
        if !fields.is_empty() {
            self.fields = Some(field::write(&fields));
        }
        self
    }

    pub(crate) fn read(row: &Row) -> Self {
        Self {
            number: row.get(&NUMBER),
            at: row.get(&AT),
            who_kind: row.get(&WHO_KIND),
            who: row.get(&WHO),
            request: row.get(&REQUEST),
            action: row.get(&ACTION),
            subject: row.get(&SUBJECT),
            record: row.get(&RECORD),
            fields: row.get(&FIELDS),
            person: row.get(&PERSON),
            personal: row.get(&PERSONAL),
            personal_digest: row.get(&PERSONAL_DIGEST),
        }
    }

    pub(crate) fn write<S: Scope>(&self, digest: Option<String>) -> Write<S> {
        entries::<S>()
            .insert()
            .set(&NUMBER, self.number)
            .set(&AT, self.at)
            .set(&WHO_KIND, self.who_kind.clone())
            .set(&WHO, self.who.clone())
            .set(&REQUEST, self.request.clone())
            .set(&ACTION, self.action.clone())
            .set(&SUBJECT, self.subject.clone())
            .set(&RECORD, self.record.clone())
            .set(&FIELDS, self.fields.clone())
            .set(&PERSON, self.person)
            .set(&PERSONAL, self.personal.clone())
            .set(&PERSONAL_DIGEST, self.personal_digest.clone())
            .set(&DIGEST, digest)
    }

    /// Bu kaydın ve kendinden önceki kaydın özeti. Her parçanın uzunluğu da katılır; yoksa bir harfin
    /// alan değiştirmesi aynı özeti verirdi.\
    /// The digest of this entry and the one before it. The length of each part is included too; otherwise
    /// a letter moving from one field to another would give the same digest.
    pub(crate) fn digest(&self, before: &str) -> String {
        let (number, at) = (self.number.to_string(), self.at.0.to_string());
        let mut parts = vec![
            Some(before),
            Some(&number),
            Some(&at),
            Some(&self.who_kind),
            Some(&self.who),
            self.request.as_deref(),
            Some(&self.action),
            Some(&self.subject),
            Some(&self.record),
            self.fields.as_deref(),
        ];
        let person = self.person.map(|person| person.to_string());
        if person.is_some() || self.personal_digest.is_some() {
            parts.extend([person.as_deref(), self.personal_digest.as_deref()]);
        }
        let mut all = Sha256::new();
        for part in parts {
            let length = part.map_or(u64::MAX, |part| part.len() as u64);
            all.update(length.to_be_bytes());
            all.update(part.unwrap_or_default());
        }
        hex(&all.finalize())
    }

    /// Kişisel değerler silinmediyse özetlerine uyuyor mu?\
    /// Do the personal values fit their digest, if they were not erased?
    pub(crate) fn is_personal_whole(&self) -> bool {
        let Some(personal) = &self.personal else {
            return true;
        };
        self.personal_digest.as_deref() == Some(digest(personal).as_str())
    }
}

fn digest(text: &str) -> String {
    hex(&Sha256::digest(text))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
