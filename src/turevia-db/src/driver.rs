use std::pin::Pin;

use crate::{Bind, Result, Type, Value};

/// Veritabanı paketinin beklenen işi.\
/// Work that is waited for from a database package.
pub type Wait<'a, T> = Pin<Box<dyn Future<Output = Result<T>> + Send + 'a>>;

/// Veritabanının dilinde ötekilerden ayrılan yerler. Yeni bir veritabanı paketi bunu,
/// [`Driver`] ve [`Connection`] türlerini yazar; gerisi ortaktır.\
/// The places where the language of a database differs from the others. A new database package writes
/// this, [`Driver`] and [`Connection`]; the rest is shared.
pub trait Dialect: Send + Sync {
    /// Tablo veya sütun adının tırnaklı yazımı.\
    /// A table or column name in quotes.
    fn quote(&self, name: &str) -> String {
        format!("\"{name}\"")
    }

    /// 1'den sayılan değerin yazıdaki yeri: `$1`.\
    /// The place in the text of a value, counted from 1: `$1`.
    fn place(&self, number: usize) -> String;

    /// Sütunun türü.\
    /// The type of a column.
    fn column(&self, kind: Type) -> String;

    /// Evet ve hayırın tablo tanımındaki yazımı.\
    /// How yes and no are written in the definition of a table.
    fn flag(&self, yes: bool) -> &'static str {
        if yes { "1" } else { "0" }
    }

    /// Sayının tablo tanımındaki yazımı; iki basamaklı 1250 değeri `12.50` olur.\
    /// How a number is written in the definition of a table; 1250 with two decimals becomes `12.50`.
    fn number(&self, number: i64, kind: Type) -> String {
        let Type::Number(decimals @ 1..) = kind else {
            return number.to_string();
        };
        let decimals = usize::from(decimals);
        let digits = format!("{:0width$}", number.unsigned_abs(), width = decimals + 1);
        let (whole, rest) = digits.split_at(digits.len() - decimals);
        let minus = if number < 0 { "-" } else { "" };
        format!("{minus}{whole}.{rest}")
    }

    /// Metnin tablo tanımındaki yazımı.\
    /// How a text is written in the definition of a table.
    fn text(&self, text: &str) -> String {
        format!("'{}'", text.replace('\'', "''"))
    }

    /// Aranan yazının metindeki yeri; yoksa 0, başındaysa 1.\
    /// The place of the searched text; 0 if it is not there, 1 if it is at the start.
    fn find(&self, text: &str, sought: &str) -> String;

    /// Sıralama; `optional` ise boşlar her iki yönde sondadır.\
    /// The order; if `optional`, empty ones are last in both directions.
    fn order(&self, column: &str, down: bool, optional: bool) -> String {
        let way = if down { " DESC" } else { "" };
        let last = if optional { " NULLS LAST" } else { "" };
        format!("{column}{way}{last}")
    }

    /// Atlanacak ve alınacak kayıt sayısı.\
    /// How many records to skip and to take.
    fn part(&self, skip: &str, take: &str) -> String {
        format!("LIMIT {take} OFFSET {skip}")
    }

    /// Kayıtları 64 bit sayıyla sayan deyim.\
    /// The expression that counts records with a 64-bit number.
    fn count(&self) -> String {
        "COUNT(*)".to_owned()
    }

    /// Tablo tanımının kapanan ayracından sonra gelen yazı.\
    /// The text after the closing bracket of the definition of a table.
    fn after_table(&self) -> &'static str {
        ""
    }

    /// Tabloya sütun ekleyen deyimin başı.\
    /// The start of the statement that adds a column to a table.
    fn add_column(&self) -> &'static str {
        "ADD COLUMN"
    }

    /// Boş kalabilen yeni sütunun varsayılan değerini eski kayıtlara da yazdıran ek.\
    /// What makes the default value of a new column that can be empty written to old records too.
    fn fill_old(&self) -> &'static str {
        ""
    }

    /// Sütunu tablodan çıkaran komutlar. `rules`, sütunun varsayılan değer ve bağ kurallarının
    /// adlarıdır.\
    /// The commands that take a column out of a table. `rules` are the names of the rules of the column
    /// for its default value and its link.
    fn drop_column(&self, table: &str, column: &str, _rules: &[String]) -> Vec<String> {
        vec![format!("ALTER TABLE {table} DROP COLUMN {column}")]
    }

    /// Dizini kaldıran komut.\
    /// The command that removes an index.
    fn drop_index(&self, _table: &str, index: &str) -> String {
        format!("DROP INDEX {index}")
    }

    /// Tek olma kuralı boş değerleri de sayıyorsa onları dışarıda bırakan koşul.\
    /// A condition that leaves empty values out, if the rule of being unique counts them too.
    fn unique_except(&self, _optional: &[String]) -> Option<String> {
        None
    }

    /// Adı verilen tablodan kaç tane olduğunu söyleyen komut; adın yeri `place`tir.\
    /// The command that tells how many tables have the given name; the place of the name is `place`.
    fn tables(&self, place: &str) -> String;

    /// Bir komutla gönderilebilen en çok değer sayısı.\
    /// The largest number of values that can be sent with a command.
    fn most_binds(&self) -> usize;
}

/// Açık bir bağlantı. Aynı anda tek komut çalıştırır.\
/// An open connection. It runs a single command at a time.
///
/// Beklenen iş yarıda bırakılırsa bağlantı yeniden kullanılmaz, kapatılır.\
/// If work that is waited for is dropped halfway, the connection is not used again but closed.
pub trait Connection: Send {
    /// Komutu çalıştırır, etkilenen kayıt sayısını verir.\
    /// Runs a command and gives the number of records it affected.
    fn run<'a>(&'a mut self, text: &'a str, binds: &'a [Bind]) -> Wait<'a, u64>;

    /// Komutu çalıştırır, satırlarını verilen türlerle okur.\
    /// Runs a command and reads its rows with the given types.
    fn read<'a>(
        &'a mut self,
        text: &'a str,
        binds: &'a [Bind],
        kinds: &'a [Type],
    ) -> Wait<'a, Vec<Vec<Value>>>;

    /// Birlikte yapılan işi başlatır.\
    /// Starts work done together.
    fn begin(&mut self) -> Wait<'_, ()>;

    /// Birlikte yapılan işi yazar.\
    /// Writes the work done together.
    fn commit(&mut self) -> Wait<'_, ()>;

    /// Birlikte yapılan işi geri alır.\
    /// Undoes the work done together.
    fn rollback(&mut self) -> Wait<'_, ()>;

    /// Bu adla tek başına çalışma hakkını beklemeden ister; başkasındaysa `false`. Bağlantı kapanınca
    /// hak kendiliğinden düşer.\
    /// Asks without waiting for the right to work alone under this name; `false` if another has it.
    /// The right is given up by itself when the connection closes.
    fn lock<'a>(&'a mut self, name: &'a str) -> Wait<'a, bool>;

    /// Hakkı geri verir.\
    /// Gives the right back.
    fn unlock<'a>(&'a mut self, name: &'a str) -> Wait<'a, ()>;

    /// Bağlantı kullanılamaz durumda mı?\
    /// Is the connection no longer usable?
    fn is_broken(&self) -> bool;
}

/// Veritabanına bağlantı açan parça.\
/// The part that opens connections to a database.
pub trait Driver: Send + Sync + 'static {
    /// Veritabanının dili.\
    /// The language of the database.
    fn dialect(&self) -> &dyn Dialect;

    /// Yeni bağlantı açar.\
    /// Opens a new connection.
    fn connect(&self) -> Wait<'_, Box<dyn Connection>>;

    /// Aynı anda açık olabilecek bağlantıların sınırı; veritabanının kendisi sınırlıyorsa verilir.\
    /// The limit of connections that can be open at the same time; given if the database itself limits
    /// them.
    fn most_connections(&self) -> Option<usize> {
        None
    }
}
