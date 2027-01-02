use std::fmt;
use std::str::FromStr;

use turevia_db::{Access, Result};

use crate::Trail;
use crate::entry::Line;
use crate::table::{DIGEST, LAST, LAST_DIGEST, NAME, NUMBER, OWN, entries, heads};

/// Bir seferde okunan kayıt.\
/// How many entries are read at a time.
const PART: u64 = 500;

/// İzin bir andaki sonu. Veritabanının dışında, örneğin başka bir bilgisayarda saklanırsa bütün izi baştan
/// yazan kişi de yakalanır. `41:9f86…` biçiminde yazılır.\
/// The end of the record at one moment. If it is kept outside the database, for example on another
/// computer, a person who rewrites the whole record is caught too. It is written like `41:9f86…`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    number: i64,
    digest: String,
}

impl Mark {
    /// Son kaydın numarası; iz boşsa 0.\
    /// The number of the last entry; 0 if the record is empty.
    #[must_use]
    pub const fn number(&self) -> i64 {
        self.number
    }
}

impl fmt::Display for Mark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.number, self.digest)
    }
}

/// Okunamayan nokta.\
/// A mark that cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseMarkError;

impl fmt::Display for ParseMarkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a mark looks like 41:9f86…")
    }
}

impl std::error::Error for ParseMarkError {}

impl FromStr for Mark {
    type Err = ParseMarkError;

    fn from_str(text: &str) -> Result<Self, ParseMarkError> {
        let (number, digest) = text.trim().split_once(':').ok_or(ParseMarkError)?;
        let hex = digest.bytes().all(|sign| sign.is_ascii_hexdigit());
        if !(hex && matches!(digest.len(), 0 | 64)) {
            return Err(ParseMarkError);
        }
        let number = number.parse().map_err(|_| ParseMarkError)?;
        let digest = digest.to_ascii_lowercase();
        Ok(Self { number, digest })
    }
}

/// Denetimin sonucu.\
/// The result of a check.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub enum Checked {
    /// İz bütün; sonu verilir.\
    /// The record is whole; its end is given.
    Whole(Mark),
    /// İz bozuk.\
    /// The record is broken.
    Broken(Broken),
}

/// İzin nerede ve nasıl bozulduğu.\
/// Where and how the record is broken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Broken {
    /// Bu numaralı kayıt yok.\
    /// There is no entry with this number.
    Missing(i64),
    /// Bu numaralı kayıt, yazıldığı gibi değil.\
    /// The entry with this number is not as it was written.
    Changed(i64),
    /// Dışarıda saklanan nokta bu izle uyuşmuyor; iz baştan yazılmış veya eski bir yedeğe dönülmüş.\
    /// The mark kept outside does not fit this record; it was written again from the start or an old
    /// backup was brought back.
    Rewritten(i64),
}

impl fmt::Display for Broken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(number) => write!(f, "entry {number} is missing"),
            Self::Changed(number) => write!(f, "entry {number} was changed"),
            Self::Rewritten(number) => write!(f, "the mark at entry {number} does not fit"),
        }
    }
}

impl Trail {
    /// İzi baştan sona okur; silinen veya değiştirilen kaydı bulur. `kept`, daha önce dışarıda saklanan
    /// noktadır. Denetim sürerken yeni kayıtlar yazılabilir.\
    /// Reads the record from start to end and finds an entry that was deleted or changed. `kept` is a mark
    /// kept outside earlier. New entries can be written while the check goes on.
    ///
    /// Özetin gizli bir anahtarı yoktur: veritabanına yazabilen ve bu kodu bilen kişi bütün izi yeniden
    /// hesaplayabilir. Onu ancak dışarıda saklanan nokta yakalar.\
    /// The digest has no secret key: a person who can write to the database and knows this code can
    /// compute the whole record again. Only a mark kept outside catches them.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa. Bozuk iz hata değil, sonuçtur.\
    /// If the database cannot be reached. A broken record is a result, not an error.
    pub async fn check<A: Access>(&self, db: &A, kept: Option<&Mark>) -> Result<Checked> {
        let head = heads::<A::Scope>().select().filter(NAME.is(OWN));
        let head = db.first(&head).await?;
        let (last, end) = head.map_or((0, None), |head| (head.get(&LAST), head.get(&LAST_DIGEST)));
        let broken = |how| Ok(Checked::Broken(how));
        let seed = db.owner().map(|id| id.to_string()).unwrap_or_default();
        let (mut number, mut before) = (0, None::<String>);
        let fits = |number: i64, digest: Option<&String>| {
            let other = kept.filter(|kept| kept.number == number);
            other.is_none_or(|kept| kept.digest == *digest.map_or("", String::as_str))
        };
        loop {
            let part = entries::<A::Scope>().select().up(&NUMBER);
            let part = part.filter(NUMBER.more(number)).first(PART);
            let rows = db.read(&part).await?;
            for row in &rows {
                let line = Line::read(row);
                if line.number != number + 1 {
                    return broken(Broken::Missing(number + 1));
                }
                number = line.number;
                let digest = row.get(&DIGEST);
                let right = match &digest {
                    Some(digest) => *digest == line.digest(before.as_ref().unwrap_or(&seed)),
                    // Özet sonradan açılabilir ama bir kez başlayınca kesilmez.
                    // Digests can be turned on later, but once they start they do not stop.
                    None => before.is_none(),
                };
                // Denetim başladıktan sonra yazılan kaydın sonu bilinmez; yalnız kendisine bakılır.
                // The end is not known for an entry written after the check started; only the entry
                // itself is looked at.
                if !right || !line.is_personal_whole() || (number == last && digest != end) {
                    return broken(Broken::Changed(number));
                }
                if !fits(number, digest.as_ref()) {
                    return broken(Broken::Rewritten(number));
                }
                before = digest;
            }
            if (rows.len() as u64) < PART {
                break;
            }
        }
        if number < last {
            return broken(Broken::Missing(number + 1));
        }
        if let Some(kept) = kept.filter(|kept| kept.number > number) {
            return broken(Broken::Rewritten(kept.number));
        }
        let digest = before.unwrap_or_default();
        Ok(Checked::Whole(Mark { number, digest }))
    }
}
