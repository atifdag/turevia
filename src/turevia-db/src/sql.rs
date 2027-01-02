use crate::column::{About, Around};
use crate::{AnyColumn, Bind, Column, Dialect, Error, Id, Keyring, Result, Stored, Type, Value};

/// Kurulan komut: yazısı ve ayrı gönderilen değerleri.\
/// The command being built: its text and the values sent apart from it.
pub(crate) struct Script<'a> {
    pub dialect: &'a dyn Dialect,
    pub text: String,
    pub binds: Vec<Bind>,
    /// Şifreli sütunlar için anahtarlar, tablo ve kurum.\
    /// The keys, the table and the tenant for the sealed columns.
    pub around: Around<'a>,
    /// Komutu yazarken çıkan ilk hata; komut gönderilmez.\
    /// The first error while the command was written; the command is not sent.
    pub failed: Option<Error>,
}

impl<'a> Script<'a> {
    pub fn new(dialect: &'a dyn Dialect, keys: Option<&'a Keyring>) -> Self {
        Self {
            dialect,
            text: String::new(),
            binds: Vec::new(),
            around: Around {
                keys,
                table: "",
                owner: None,
            },
            failed: None,
        }
    }

    pub fn fail(&mut self, error: Error) {
        self.failed.get_or_insert(error);
    }

    pub fn push(&mut self, text: &str) {
        self.text.push_str(text);
    }

    pub fn name(&mut self, name: &str) {
        let name = self.dialect.quote(name);
        self.push(&name);
    }

    /// Değeri ekler ve yazıdaki yerini verir.\
    /// Adds a value and gives its place in the text.
    pub fn place(&mut self, bind: Bind) -> String {
        self.binds.push(bind);
        self.dialect.place(self.binds.len())
    }

    pub fn bind(&mut self, bind: Bind) {
        let place = self.place(bind);
        self.push(&place);
    }

    pub fn list<T>(&mut self, items: &[T], mut write: impl FnMut(&mut Self, &T)) {
        for (at, item) in items.iter().enumerate() {
            if at > 0 {
                self.push(", ");
            }
            write(self, item);
        }
    }
}

#[derive(Debug, Clone)]
enum Piece {
    Text(&'static str),
    Bind(Bind),
    /// Komutun adına çalıştığı kurumun numarası.\
    /// The number of the tenant in whose name the command runs.
    Tenant,
}

/// Kendi yazdığınız komut: birleşik tablo, toplam ve gruplama gibi hazır sorguyla kurulamayan işler
/// içindir. Yazı yalnız kodda duran sabitlerden oluşur; kullanıcıdan gelen değer
/// [`value`](Self::value) ile ayrı verilir ve yazıya karışamaz.\
/// A command you write yourself, for what cannot be built with a ready query, such as joined tables,
/// totals and groups. Its text is made only of constants in the code; a value that came from the user
/// is given apart with [`value`](Self::value) and cannot mix with the text.
///
/// ```
/// use turevia_db::{Column, Sql};
///
/// const CITY: Column<String> = Column::text("city", 60);
/// const COUNT: Column<i64> = Column::new("count");
///
/// let by_city = Sql::new("SELECT city, COUNT(*) AS count FROM customers WHERE city <> ")
///     .value(&CITY, "Ankara")
///     .text(" GROUP BY city ORDER BY city")
///     .gives(&[&CITY, &COUNT]);
/// # let _ = by_city;
/// ```
#[derive(Debug, Clone)]
#[must_use]
pub struct Sql {
    pieces: Vec<Piece>,
    pub(crate) gives: Vec<About>,
    /// Komutta geçen şifreli sütun.\
    /// The sealed column used in the command.
    sealed: Option<&'static str>,
}

impl Sql {
    /// Komutun başı.\
    /// The start of the command.
    pub fn new(text: &'static str) -> Self {
        Self {
            pieces: vec![Piece::Text(text)],
            gives: Vec::new(),
            sealed: None,
        }
    }

    /// Yazının devamı.\
    /// The text that follows.
    pub fn text(mut self, text: &'static str) -> Self {
        self.pieces.push(Piece::Text(text));
        self
    }

    /// Yazının bu yerindeki değer; türünü sütun belirler.\
    /// The value at this place of the text; its type is set by the column.
    pub fn value<T: Stored>(mut self, column: &Column<T>, value: impl Into<T::Plain>) -> Self {
        self.seen(column.about());
        self.pieces.push(Piece::Bind(Bind {
            value: value.into().write(),
            kind: column.about().kind,
        }));
        self
    }

    /// Komutun adına çalıştığı kurumun numarası. Kuruma ait tabloda koşulu erişim ekleyemez, çünkü yazıyı
    /// siz yazarsınız; her tablonun `tenant_id` sütununu bununla karşılaştırın. Bunu taşımayan komutu
    /// [`TenantDb`](crate::TenantDb) çalıştırmaz.\
    /// The number of the tenant in whose name the command runs. For a table that belongs to tenants the
    /// access cannot add the condition because you write the text; compare the `tenant_id` column of
    /// every table with this. [`TenantDb`](crate::TenantDb) does not run a command without it.
    ///
    /// ```
    /// use turevia_db::{Column, Sql};
    ///
    /// const CITY: Column<String> = Column::text("city", 60);
    /// const COUNT: Column<i64> = Column::new("count");
    ///
    /// let by_city = Sql::new("SELECT city, COUNT(*) AS count FROM customers WHERE tenant_id = ")
    ///     .tenant()
    ///     .text(" GROUP BY city ORDER BY city")
    ///     .gives(&[&CITY, &COUNT]);
    /// # let _ = by_city;
    /// ```
    pub fn tenant(mut self) -> Self {
        self.pieces.push(Piece::Tenant);
        self
    }

    /// Kurumun numarasını yerine koyar.\
    /// Puts the number of the tenant in its place.
    pub(crate) fn of(&self, tenant: Id) -> Result<Self> {
        let mut own = self.clone();
        let mut found = false;
        for piece in &mut own.pieces {
            if matches!(piece, Piece::Tenant) {
                found = true;
                let (value, kind) = (Value::Id(tenant), Type::Id);
                *piece = Piece::Bind(Bind { value, kind });
            }
        }
        if found {
            Ok(own)
        } else {
            Err(Error::wrong(
                "the command does not say which tenant it is for",
            ))
        }
    }

    /// Okunan satırın sütunları, komutta yazıldığı sırayla. Yalnız okuyan komutta verilir.\
    /// The columns of a row that is read, in the order they are written in the command. They are given
    /// only for a command that reads.
    pub fn gives(mut self, columns: &[&dyn AnyColumn]) -> Self {
        self.gives = columns.iter().map(|column| column.about()).collect();
        for column in columns {
            self.seen(column.about());
        }
        self
    }

    fn seen(&mut self, column: About) {
        if column.sealed {
            self.sealed = Some(column.name);
        }
    }

    pub(crate) fn write(&self, script: &mut Script<'_>) -> Result<()> {
        // Değerin açılması için tablosu ve kaydı bilinmelidir; elle yazılan komutta ikisi de bilinmez.
        // The table and the record must be known for a value to open; neither is known in a command written
        // by hand.
        if let Some(name) = self.sealed {
            let text = format!("the sealed column {name} is read and written only with a table");
            return Err(Error::wrong(text));
        }
        for piece in &self.pieces {
            match piece {
                Piece::Text(text) => script.push(text),
                Piece::Bind(bind) => script.bind(bind.clone()),
                Piece::Tenant => {
                    return Err(Error::wrong(
                        "the command was not run in the name of a tenant",
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Tam sayı değeri; sayfanın yeri ve boyu gibi.\
/// A whole number value, such as the place and the size of a page.
pub(crate) fn whole(number: u64) -> Bind {
    Bind {
        value: crate::Value::Number(i64::try_from(number).unwrap_or(i64::MAX)),
        kind: Type::Number(0),
    }
}
