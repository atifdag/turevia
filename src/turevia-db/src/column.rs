use std::marker::PhantomData;

use turevia_locale::{Locale, search};
use turevia_validation::{Code, Limit};

use crate::filter::{Inner, Node, Sign};
use crate::seal::Place;
use crate::table::Plan;
use crate::{
    Bind, Error, Filter, Id, Keyring, Result, Scope, Shape, Stored, Table, TenantTable, Type, Value,
};

/// Bir sütunun tanımı: adı, türü ve davranışı. Tablonun tek tanımı bunlardan oluşur; sorgular ve
/// okunan kayıtlar da aynı tanımı kullanır.\
/// The definition of a column: its name, its type and how it behaves. The single definition of a
/// table is made of these; queries and the records that are read use the same definition.
///
/// Sütun boş kalabiliyorsa türü `Option` olur.\
/// If the column can stay empty its type is an `Option`.
///
/// ```
/// use turevia_db::{Column, Id};
/// use turevia_locale::{Date, Locale};
///
/// const ID: Column<Id> = Column::new("id");
/// const NAME: Column<String> = Column::text("name", 120).searched().sorted(Locale::TURKISH);
/// const BALANCE: Column<i64> = Column::decimal("balance", 2);
/// const JOINED: Column<Option<Date>> = Column::new("joined");
/// # let _ = (ID, NAME, BALANCE, JOINED);
/// ```
#[derive(Debug)]
pub struct Column<T> {
    about: About,
    kind: PhantomData<fn() -> T>,
}

/// Sonradan eklenen zorunlu sütunun eski kayıtlardaki değeri.\
/// The value of a required column added later, in the old records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fixed {
    /// Evet veya hayır.\
    /// Yes or no.
    Flag(bool),
    /// Sayı; kesirli sütunda en küçük birimle.\
    /// A number; in the smallest unit in a column with decimals.
    Number(i64),
    /// Metin.\
    /// Text.
    Text(&'static str),
}

impl Fixed {
    pub(crate) fn value(self) -> Value {
        match self {
            Self::Flag(flag) => Value::Flag(flag),
            Self::Number(number) => Value::Number(number),
            Self::Text(text) => Value::Text(text.to_owned()),
        }
    }
}

/// Sütunun türden bağımsız tanımı.\
/// The definition of a column without its Rust type.
#[derive(Debug, Clone, Copy)]
pub struct About {
    pub(crate) name: &'static str,
    pub(crate) kind: Type,
    pub(crate) optional: bool,
    pub(crate) default: Option<Fixed>,
    pub(crate) unique: bool,
    pub(crate) version: bool,
    pub(crate) secret: bool,
    /// Değeri veritabanında şifreli durur.\
    /// Its value is encrypted in the database.
    pub(crate) sealed: bool,
    /// Şifreli değerin özetinin eklendiği sürüm.\
    /// The version the digest of the sealed value was added in.
    pub(crate) matched: Option<u32>,
    /// Değeri bir kişiye aittir.\
    /// Its value belongs to a person.
    pub(crate) personal: bool,
    /// Kaydın hangi kişinin olduğunu söyler.\
    /// Tells which person the record belongs to.
    pub(crate) person: bool,
    pub(crate) link: Option<&'static Plan>,
    /// Aramanın ve sıralamanın eklendiği sürüm; 0, sütunla birlikte demektir.\
    /// The version search and sorting were added in; 0 means together with the column.
    pub(crate) searched: Option<u32>,
    pub(crate) sorted: Option<(Locale, u32)>,
    pub(crate) since: u32,
    pub(crate) until: Option<u32>,
}

/// Sıralama sütununda yer tutan harf sayısı; kalan harfler sırayı değiştirmez.\
/// How many letters have a place in the sorting column; the rest do not change the order.
const SORTED: usize = 100;

impl About {
    pub(crate) fn search_name(&self) -> String {
        format!("{}_search", self.name)
    }

    pub(crate) fn sort_name(&self) -> String {
        format!("{}_sort", self.name)
    }

    pub(crate) fn match_name(&self) -> String {
        format!("{}_match", self.name)
    }

    /// Veritabanındaki türü; şifreli değer ham bilgidir.\
    /// Its type in the database; a sealed value is raw data.
    pub(crate) const fn stored(&self) -> Type {
        if self.sealed { Type::Bytes } else { self.kind }
    }

    /// Değeri yazılmadan önce denetler. Üç veritabanı uzun metni, sondaki boşluğu ve takvimin dışını
    /// ayrı ele alır; burada tek kural vardır.\
    /// Checks a value before it is written. The three databases treat a long text, a space at the end
    /// and what is outside the calendar differently; there is one rule here.
    pub(crate) fn checked(&self, value: Value) -> Result<Bind> {
        let value = match value {
            Value::Text(mut text) => {
                // Yalnız şifrelenen değeri veritabanı karşılaştırmaz; parolanın sonundaki boşluk korunur.
                // The database never compares a value that is only encrypted; the space at the end of a
                // password is kept.
                if !self.sealed || self.matched.is_some() {
                    text.truncate(text.trim_end_matches(' ').len());
                }
                if text.contains('\0') {
                    let error = turevia_validation::Error::new(Code::NotAccepted);
                    return Err(Error::refused(self.name, error));
                }
                if let Type::Text(most) = self.kind
                    && text.chars().count() > usize::from(most)
                {
                    let limit = Limit::Length(most.into());
                    let error = turevia_validation::Error::with_limit(Code::TooLong, limit);
                    return Err(Error::refused(self.name, error));
                }
                Value::Text(text)
            }
            Value::Empty if !self.optional => {
                let error = turevia_validation::Error::new(Code::Required);
                return Err(Error::refused(self.name, error));
            }
            value => value,
        };
        Ok(Bind {
            value,
            kind: self.kind,
        })
    }

    /// Veritabanına giden değer; sütun şifreliyse şifrelenmiş hâli.\
    /// The value that goes to the database; the encrypted one if the column is sealed.
    pub(crate) fn ready(&self, bind: Bind, around: &Around<'_>, record: &[Value]) -> Result<Bind> {
        if !self.sealed || bind.value == Value::Empty {
            let kind = self.stored();
            return Ok(Bind { kind, ..bind });
        }
        let value = around
            .keys()?
            .seal(&around.place(self, record), &bind.value)?;
        Ok(Bind {
            value: Value::Bytes(value),
            kind: Type::Bytes,
        })
    }

    /// Aranan ve sıralanan sütunun yanında tutulan yazılar ve şifreli değerin özeti.\
    /// The texts kept next to a searched and a sorted column, and the digest of a sealed value.
    pub(crate) fn beside(&self, value: &Value, around: &Around<'_>) -> Result<Vec<(String, Bind)>> {
        let mut all = Vec::new();
        if self.matched.is_some() {
            let value = if *value == Value::Empty {
                Value::Empty
            } else {
                let all = around.digests(self.name, value)?;
                all.into_iter().next().map_or(Value::Empty, Value::Text)
            };
            let kind = Self::MATCH_TYPE;
            all.push((self.match_name(), Bind { value, kind }));
        }
        let mut add = |name: String, kind, make: &dyn Fn(&str) -> String| {
            let value = match value {
                Value::Text(text) => Value::Text(make(text)),
                _ => Value::Empty,
            };
            all.push((name, Bind { value, kind }));
        };
        if self.searched.is_some() {
            add(self.search_name(), Type::LongText, &search::folded);
        }
        if let Some((locale, _)) = self.sorted {
            let first = |text: &str| {
                let first: String = text.trim().chars().take(SORTED).collect();
                locale.sort_key(&first).text()
            };
            add(self.sort_name(), Self::SORT_TYPE, &first);
        }
        Ok(all)
    }

    pub(crate) fn compare(&self, sign: Sign, value: Value) -> Filter {
        let kind = self.kind;
        if self.sealed {
            let not = match sign {
                Sign::Is => false,
                Sign::IsNot => true,
                _ => panic!("şifreli `{}` sütununda büyük küçük aranmaz", self.name),
            };
            return self.matching(not, vec![value]);
        }
        Filter(Node::Compare(
            self.name.to_owned(),
            sign,
            Bind { value, kind },
        ))
    }

    /// Değerlerden birine eşit veya, `not` ise hiçbirine eşit değil.\
    /// Equal to one of the values or, if `not`, to none of them.
    pub(crate) fn one_of(&self, values: Vec<Value>) -> Filter {
        if self.sealed {
            return self.matching(false, values);
        }
        let kind = self.kind;
        let binds = values.into_iter().map(|value| Bind { value, kind });
        Filter(Node::OneOf(self.name.to_owned(), binds.collect()))
    }

    /// Değere eşit.\
    /// Equal to the value.
    pub(crate) fn one_value(&self, value: Value) -> Filter {
        self.compare(Sign::Is, value)
    }

    fn matching(&self, not: bool, values: Vec<Value>) -> Filter {
        assert!(
            self.matched.is_some(),
            "şifreli `{}` sütununda aramak için `matched` gerekir",
            self.name
        );
        Filter(Node::Match(self.name, not, values))
    }

    pub(crate) const MATCH_TYPE: Type = Type::Text(64);

    pub(crate) const SORT_TYPE: Type = Type::Text(4 * SORTED as u16);

    pub(crate) const fn lives(&self, version: u32) -> bool {
        self.since <= version
            && match self.until {
                Some(until) => version < until,
                None => true,
            }
    }
}

/// Şifrelenen değerin çevresi: anahtarlar, tablo ve kurum.\
/// What is around a value being encrypted: the keys, the table and the tenant.
pub(crate) struct Around<'a> {
    pub keys: Option<&'a Keyring>,
    pub table: &'static str,
    pub owner: Option<Id>,
}

impl Around<'_> {
    pub(crate) fn keys(&self) -> Result<&Keyring> {
        self.keys.ok_or_else(|| {
            let text = format!(
                "{} has sealed columns but the database was opened without keys",
                self.table
            );
            Error::wrong(text)
        })
    }

    pub(crate) fn place<'a>(&'a self, column: &About, record: &'a [Value]) -> Place<'a> {
        Place {
            table: self.table,
            column: column.name,
            owner: self.owner,
            record,
        }
    }

    pub(crate) fn digests(&self, column: &str, value: &Value) -> Result<Vec<String>> {
        self.keys()?.digests(self.table, column, self.owner, value)
    }
}

const fn named(name: &str) -> bool {
    let signs = name.as_bytes();
    let mut at = 0;
    while at < signs.len() {
        let sign = signs[at];
        if !(sign.is_ascii_lowercase() || (at > 0 && (sign.is_ascii_digit() || sign == b'_'))) {
            return false;
        }
        at += 1;
    }
    at > 0 && at <= 40
}

pub(crate) const fn check_name(name: &str) {
    assert!(
        named(name),
        "ad küçük harfle başlar; harf, rakam ve `_` taşır, en çok 40 işarettir"
    );
}

impl<T: Stored> Column<T> {
    const fn with(name: &'static str, kind: Type) -> Self {
        check_name(name);
        Self {
            about: About {
                name,
                kind,
                optional: T::OPTIONAL,
                default: None,
                unique: false,
                version: false,
                secret: false,
                sealed: false,
                matched: None,
                personal: false,
                person: false,
                link: None,
                searched: None,
                sorted: None,
                since: 0,
                until: None,
            },
            kind: PhantomData,
        }
    }

    /// Türü Rust türünden belli olan sütun: evet veya hayır, tam sayı, gün, saat, an, kayıt numarası
    /// ve ham bilgi.\
    /// A column whose type is known from the Rust type: yes or no, a whole number, a day, a time, a
    /// moment, a record number and raw data.
    ///
    /// # Panics
    ///
    /// Ad kurala uymuyorsa veya tür metinse durur; metin için [`text`](Self::text) kullanılır.\
    /// Stops if the name does not follow the rule or the type is text; [`text`](Self::text) is used
    /// for text.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        let kind = match T::SHAPE {
            Shape::Flag => Type::Flag,
            Shape::Number => Type::Number(0),
            Shape::Text => panic!("metin sütununun uzunluğu `text` ile verilir"),
            Shape::Date => Type::Date,
            Shape::Time => Type::Time,
            Shape::DateTime => Type::DateTime,
            Shape::Stamp => Type::Stamp,
            Shape::Id => Type::Id,
            Shape::Bytes => Type::Bytes,
        };
        Self::with(name, kind)
    }

    /// En çok `most` harflik metin. Sonundaki boşluklar yazılmaz.\
    /// Text of at most `most` letters. The spaces at its end are not written.
    ///
    /// # Panics
    ///
    /// Tür metin değilse veya uzunluk 1 ile 2000 arasında değilse durur.\
    /// Stops if the type is not text or the length is not between 1 and 2000.
    #[must_use]
    pub const fn text(name: &'static str, most: u16) -> Self {
        assert!(matches!(T::SHAPE, Shape::Text), "sütunun türü metin değil");
        assert!(
            most >= 1 && most <= 2000,
            "uzunluk 1 ile 2000 arasında olur"
        );
        Self::with(name, Type::Text(most))
    }

    /// Uzunluğu sınırsız metin. Sıralanamaz ve tek olamaz.\
    /// Text without a length limit. It cannot be sorted or unique.
    ///
    /// # Panics
    ///
    /// Tür metin değilse durur.\
    /// Stops if the type is not text.
    #[must_use]
    pub const fn long_text(name: &'static str) -> Self {
        assert!(matches!(T::SHAPE, Shape::Text), "sütunun türü metin değil");
        Self::with(name, Type::LongText)
    }

    /// Kesirli sayı; tutar ve ölçü bununla tutulur. Değer en küçük birimle verilir: iki basamakta
    /// 12,50 sayısı 1250 olur, veritabanında 12.50 görünür.\
    /// A number with decimals; amounts and measures are kept with it. The value is given in the
    /// smallest unit: with two decimals 12.50 becomes 1250 and the database shows 12.50.
    ///
    /// # Panics
    ///
    /// Tür sayı değilse veya basamak 1 ile 9 arasında değilse durur.\
    /// Stops if the type is not a number or the decimals are not between 1 and 9.
    #[must_use]
    pub const fn decimal(name: &'static str, decimals: u8) -> Self {
        assert!(matches!(T::SHAPE, Shape::Number), "sütunun türü sayı değil");
        assert!(
            decimals >= 1 && decimals <= 9,
            "basamak 1 ile 9 arasında olur"
        );
        Self::with(name, Type::Number(decimals))
    }

    /// Sütunda arama yapılır. Yanında, dört “i” harfini ve büyük küçük harfi ayırmayan ikinci bir
    /// sütun tutulur.\
    /// The column is searched. A second column that does not tell the four “i” letters and capitals
    /// apart is kept next to it.
    #[must_use]
    pub const fn searched(mut self) -> Self {
        self.about.searched = Some(0);
        self
    }

    /// Aramayı, sütun eklendikten sonraki bir sürümde açar; eski kayıtlar o sürüme geçerken doldurulur.\
    /// Turns search on in a version after the column was added; the old records are filled while
    /// moving to that version.
    #[must_use]
    pub const fn searched_since(mut self, version: u32) -> Self {
        self.about.searched = Some(version);
        self
    }

    /// Liste bu sütuna göre dilin alfabesiyle sıralanır. Yanında sıralama için ikinci bir sütun
    /// tutulur; verilmezse metin harf koduna göre sıralanır ve “Ç” sona düşer.\
    /// The list is sorted by this column with the alphabet of the language. A second column is kept
    /// next to it for sorting; if it is not given, the text is sorted by letter code and “Ç” falls to
    /// the end.
    #[must_use]
    pub const fn sorted(mut self, locale: Locale) -> Self {
        self.about.sorted = Some((locale, 0));
        self
    }

    /// Alfabeyle sıralamayı, sütun eklendikten sonraki bir sürümde açar.\
    /// Turns sorting by the alphabet on in a version after the column was added.
    #[must_use]
    pub const fn sorted_since(mut self, locale: Locale, version: u32) -> Self {
        self.about.sorted = Some((locale, version));
        self
    }

    /// Aynı değer iki kayıtta bulunamaz. Boş değer sayılmaz.\
    /// Two records cannot hold the same value. An empty value does not count.
    #[must_use]
    pub const fn unique(mut self) -> Self {
        self.about.unique = true;
        self
    }

    /// Değeri gizlidir; değişiklik izine yalnız değiştiği yazılır, neyden neye değiştiği yazılmaz.
    /// Parolanın özeti gibi sütunlarda kullanılır. Değer veritabanında açık durur; şifreli durması için
    /// [`sealed`](Self::sealed) kullanılır.\
    /// Its value is secret; the record of changes only says that it changed, not from what to what. It is
    /// used for columns such as a password digest. The value is not encrypted in the database;
    /// [`sealed`](Self::sealed) is used for that.
    #[must_use]
    pub const fn secret(mut self) -> Self {
        self.about.secret = true;
        self
    }

    /// Değeri veritabanında şifreli durur ve okunurken açılır. Kimlik numarası ve sağlık bilgisi gibi
    /// sütunlarda kullanılır. Değer [`secret`](Self::secret) de sayılır; değişiklik izinde görünmez.
    /// Veritabanı [`Db::with_keys`](crate::Db::with_keys) ile açılmalıdır.\
    /// Its value is encrypted in the database and opened while it is read. It is used for columns such as an
    /// identity number and health information. The value counts as [`secret`](Self::secret) too; it does not
    /// show in the record of changes. The database must be opened with
    /// [`Db::with_keys`](crate::Db::with_keys).
    ///
    /// Şifreli sütuna göre sıralanamaz ve içinde yazı aranamaz. Tam değer
    /// [`matched`](Self::matched) ile aranır. Değer kaydın anahtarına bağlıdır; bu yüzden değişiklik kaydı
    /// anahtarıyla göstermelidir ve kaydın anahtarı değiştirilemez.\
    /// It cannot be sorted by and text cannot be looked for inside it. The whole value is looked for with
    /// [`matched`](Self::matched). The value is bound to the key of the record; so a change must point to the
    /// record by its key, and the key of the record cannot be changed.
    #[must_use]
    pub const fn sealed(mut self) -> Self {
        self.about.sealed = true;
        self.about.secret = true;
        self
    }

    /// Şifreli sütunda tam değer aranabilir ve değer tek olabilir. Bunun için yanında, anahtarla hesaplanan
    /// bir özet tutulur. Özetten değer bulunamaz; yalnız iki kaydın aynı değeri taşıdığı anlaşılır.\
    /// The whole value can be looked for in a sealed column and the value can be unique. For this a digest
    /// made with the key is kept next to it. The value cannot be found from the digest; it only shows that
    /// two records hold the same value.
    ///
    /// ```
    /// use turevia_db::{Column, Id, Table};
    ///
    /// const ID: Column<Id> = Column::new("id");
    /// const IDENTITY: Column<String> = Column::text("identity", 11).sealed().matched().unique();
    /// const PEOPLE: Table = Table::new("people", &[&ID, &IDENTITY]);
    ///
    /// let found = PEOPLE.select().filter(IDENTITY.is("12345678901"));
    /// # let _ = found;
    /// ```
    #[must_use]
    pub const fn matched(self) -> Self {
        self.matched_since(0)
    }

    /// Aramayı, sütun eklendikten sonraki bir sürümde açar; eski kayıtların özeti o sürüme geçerken
    /// hesaplanır.\
    /// Turns looking for the whole value on in a version after the column was added; the digests of the old
    /// records are made while moving to that version.
    #[must_use]
    pub const fn matched_since(mut self, version: u32) -> Self {
        self.about.matched = Some(version);
        self
    }

    /// Değeri bir kişiye aittir: ad, telefon, adres gibi. Kişinin verisi bu işarete göre dışa verilir ve
    /// silinir. Tabloda kişiyi gösteren bir [`person`](Self::person) sütunu da bulunmalıdır.\
    /// Its value belongs to a person, such as a name, a phone number or an address. The data of a person is
    /// exported and erased by this mark. The table must also have a [`person`](Self::person) column that
    /// points to the person.
    ///
    /// # Panics
    ///
    /// Sütun boş kalamıyorsa ve metin değilse durur; silinen değerin yerine yazacak bir şey olmazdı.\
    /// Stops if the column cannot stay empty and is not text; there would be nothing to write in place of the
    /// erased value.
    #[must_use]
    pub const fn personal(mut self) -> Self {
        assert!(
            T::OPTIONAL || matches!(T::SHAPE, Shape::Text),
            "kişisel sütun boş kalabilmeli veya metin olmalı"
        );
        self.about.personal = true;
        self
    }

    /// Kaydın hangi kişinin olduğunu söyleyen sütun: kişinin kendi tablosunda anahtar, ona bağlı tablolarda
    /// bağ. Kişinin verisi bu sütunla bulunur.\
    /// The column that tells which person the record belongs to: the key in the person's own table, the link
    /// in the tables tied to it. The data of a person is found with this column.
    ///
    /// ```
    /// use turevia_db::{Column, Id, Table};
    ///
    /// const ID: Column<Id> = Column::new("id").person();
    /// const NAME: Column<String> = Column::text("name", 120).personal();
    /// const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME]);
    ///
    /// const NUMBER: Column<Id> = Column::new("id");
    /// const CUSTOMER: Column<Id> = Column::new("customer").links(&CUSTOMERS).person();
    /// const STREET: Column<String> = Column::text("street", 200).personal();
    /// const ADDRESSES: Table = Table::new("addresses", &[&NUMBER, &CUSTOMER, &STREET]);
    /// # let _ = ADDRESSES;
    /// ```
    ///
    /// # Panics
    ///
    /// Sütun [`Id`] değilse durur.\
    /// Stops if the column is not an [`Id`].
    #[must_use]
    pub const fn person(mut self) -> Self {
        assert!(
            matches!(T::SHAPE, Shape::Id),
            "kişi sütununun türü `Id` olur"
        );
        self.about.person = true;
        self
    }

    /// Öteki tablonun bir kaydını gösterir; değer o tablonun anahtarıdır. Olmayan kayıt yazılamaz,
    /// gösterilen kayıt silinemez.\
    /// Points to a record of the other table; the value is the key of that table. A record that does
    /// not exist cannot be written and a record that is pointed to cannot be deleted.
    ///
    /// Tablo kendini gösteriyorsa (üst birim gibi) sütun ve tablo `const` yerine `static` yazılır.\
    /// If a table points to itself (a parent unit, for example), the column and the table are written as
    /// `static` instead of `const`.
    ///
    /// ```
    /// use turevia_db::{Column, Id, Table};
    ///
    /// const ID: Column<Id> = Column::new("id");
    /// static ABOVE: Column<Option<Id>> = Column::new("above").links(&UNITS);
    /// static UNITS: Table = Table::new("units", &[&ID, &ABOVE]);
    /// # let _ = &UNITS;
    /// ```
    #[must_use]
    pub const fn links(mut self, table: &'static Table) -> Self {
        self.about.link = Some(&table.plan);
        self
    }

    /// Aynı kurumun öteki tablosundaki bir kaydı gösterir. Başka kurumun kaydı, hiç olmayan kayıtla aynı
    /// “bulunamadı” hatasını verir. Öteki tablonun anahtarı [`Id`](crate::Id) olmalıdır.\
    /// Points to a record in another table of the same tenant. A record of another tenant gives the same
    /// “not found” error as one that does not exist. The key of the other table must be an
    /// [`Id`](crate::Id).
    ///
    /// ```
    /// use turevia_db::{Column, Id, TenantTable};
    ///
    /// const ID: Column<Id> = Column::new("id");
    /// const CUSTOMERS: TenantTable = TenantTable::new("customers", &[&ID]);
    /// const CUSTOMER: Column<Id> = Column::new("customer").links_tenant(&CUSTOMERS);
    /// const ORDERS: TenantTable = TenantTable::new("orders", &[&ID, &CUSTOMER]);
    /// # let _ = ORDERS;
    /// ```
    #[must_use]
    pub const fn links_tenant(mut self, table: &'static TenantTable) -> Self {
        self.about.link = Some(&table.plan);
        self
    }

    /// Değer verilmeden eklenen kayıtta ve sütun sonradan eklendiyse eski kayıtlarda bulunan değer.\
    /// The value in a record added without one and, if the column was added later, in the old
    /// records.
    ///
    /// # Panics
    ///
    /// Değer sütunun türüne uymuyorsa durur.\
    /// Stops if the value does not fit the type of the column.
    #[must_use]
    pub const fn default(mut self, value: Fixed) -> Self {
        let fits = matches!(
            (T::SHAPE, value),
            (Shape::Flag, Fixed::Flag(_))
                | (Shape::Number, Fixed::Number(_))
                | (Shape::Text, Fixed::Text(_))
        );
        assert!(fits, "varsayılan değer sütunun türüne uymuyor");
        self.about.default = Some(value);
        self
    }

    /// Sütunun tabloya eklendiği sürüm.\
    /// The version the column was added to the table in.
    #[must_use]
    pub const fn since(mut self, version: u32) -> Self {
        self.about.since = version;
        self
    }

    /// Sütunun tablodan çıkarıldığı sürüm. Tanım, eski sürümlerden geçiş için kodda durur.\
    /// The version the column was taken out of the table in. The definition stays in the code for
    /// moving from the old versions.
    #[must_use]
    pub const fn until(mut self, version: u32) -> Self {
        self.about.until = Some(version);
        self
    }

    /// Sütunun adı.\
    /// The name of the column.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.about.name
    }

    /// Koşulda karşılaştırılan değer. Uzunluk denetlenmez; sığmayan değer hiçbir kayda eşit olmaz.\
    /// The value compared in a condition. Its length is not checked; a value that does not fit is not
    /// equal to any record.
    fn plain(&self, value: impl Into<T::Plain>) -> Bind {
        let value = match T::Plain::write(value.into()) {
            Value::Text(text) => Value::Text(text.trim_end_matches(' ').replace('\0', "\u{FFFD}")),
            value => value,
        };
        Bind {
            value,
            kind: self.about.kind,
        }
    }

    fn compare(&self, sign: Sign, value: impl Into<T::Plain>) -> Filter {
        self.about.compare(sign, self.plain(value).value)
    }

    /// Değere eşit.\
    /// Equal to the value.
    pub fn is(&self, value: impl Into<T::Plain>) -> Filter {
        self.compare(Sign::Is, value)
    }

    /// Değerden farklı; boş kayıtlar da gelir.\
    /// Different from the value; empty records come too.
    pub fn is_not(&self, value: impl Into<T::Plain>) -> Filter {
        let other = self.compare(Sign::IsNot, value);
        if T::OPTIONAL {
            other.or(Filter(Node::Empty(self.about.name.to_owned())))
        } else {
            other
        }
    }

    /// Değerden küçük veya önce.\
    /// Less than the value, or before it.
    pub fn less(&self, value: impl Into<T::Plain>) -> Filter {
        self.compare(Sign::Less, value)
    }

    /// Değerden büyük veya sonra.\
    /// More than the value, or after it.
    pub fn more(&self, value: impl Into<T::Plain>) -> Filter {
        self.compare(Sign::More, value)
    }

    /// Değere eşit veya büyük.\
    /// Equal to the value or more.
    pub fn at_least(&self, value: impl Into<T::Plain>) -> Filter {
        self.compare(Sign::AtLeast, value)
    }

    /// Değere eşit veya küçük.\
    /// Equal to the value or less.
    pub fn at_most(&self, value: impl Into<T::Plain>) -> Filter {
        self.compare(Sign::AtMost, value)
    }

    /// Değerlerden biri; liste boşsa hiçbir kayıt gelmez.\
    /// One of the values; if the list is empty no record comes.
    pub fn is_one_of<V: Into<T::Plain>>(&self, values: impl IntoIterator<Item = V>) -> Filter {
        let values = values.into_iter().map(|value| self.plain(value).value);
        self.about.one_of(values.collect())
    }

    /// Değer, başka bir tablonun koşula uyan kayıtlarından birinde geçiyor. İki tablo da ya kurumların ya da
    /// ortak olmalıdır; karışırsa sorgu çalışmaz.\
    /// The value occurs in one of the records of another table that fit the condition. Both tables must belong
    /// to tenants or both must be common; a query that mixes them does not run.
    ///
    /// ```
    /// use turevia_db::{Column, Id, Table};
    ///
    /// const ID: Column<Id> = Column::new("id");
    /// const CITY: Column<String> = Column::text("city", 60);
    /// const CUSTOMERS: Table = Table::new("customers", &[&ID, &CITY]);
    ///
    /// const ORDER: Column<Id> = Column::new("id");
    /// const CUSTOMER: Column<Id> = Column::new("customer");
    /// const ORDERS: Table = Table::new("orders", &[&ORDER, &CUSTOMER]);
    ///
    /// // Konya'daki müşterilerin siparişleri.
    /// // The orders of the customers in Konya.
    /// let orders = ORDERS.select().filter(CUSTOMER.is_in(&CUSTOMERS, &ID, CITY.is("Konya")));
    /// # let _ = orders;
    /// ```
    ///
    /// # Panics
    ///
    /// Sütunlardan biri şifreliyse durur; şifreli değer iki tabloda aynı görünmez.\
    /// Stops if one of the columns is sealed; an encrypted value does not look the same in two tables.
    pub fn is_in<U, S>(&self, table: &Table<S>, column: &Column<U>, filter: Filter) -> Filter
    where
        U: Stored<Plain = T::Plain>,
        S: Scope,
    {
        for one in [&self.about, &column.about] {
            assert!(
                !one.sealed,
                "şifreli `{}` sütunu karşılaştırılmaz",
                one.name
            );
        }
        let inner = Inner {
            table: table.plan,
            column: column.about.name,
            filter,
        };
        Filter(Node::Within(self.about.name.to_owned(), Box::new(inner)))
    }

    /// Boş.\
    /// Empty.
    pub fn is_empty(&self) -> Filter {
        Filter(Node::Empty(self.about.name.to_owned()))
    }

    /// Yazı geçiyor. Aranan sütunda ([`searched`](Self::searched)) büyük küçük harf ve dört “i”
    /// ayrılmaz, öteki sütunda yazı aynen aranır. Boş yazı bütün kayıtları getirir.\
    /// The text occurs. In a searched column ([`searched`](Self::searched)) capitals and the four “i”
    /// letters are not told apart, in another column the text is looked for as it is. An empty text
    /// brings all records.
    ///
    /// # Panics
    ///
    /// Sütun metin değilse durur.\
    /// Stops if the column is not text.
    pub fn holds(&self, text: &str) -> Filter {
        self.found(text, false)
    }

    /// Yazıyla başlıyor; karşılaştırma [`holds`](Self::holds) gibidir.\
    /// Starts with the text; it is compared like [`holds`](Self::holds).
    ///
    /// # Panics
    ///
    /// Sütun metin değilse durur.\
    /// Stops if the column is not text.
    pub fn starts_with(&self, text: &str) -> Filter {
        self.found(text, true)
    }

    fn found(&self, text: &str, first: bool) -> Filter {
        assert!(matches!(T::SHAPE, Shape::Text), "yalnız metinde aranır");
        self.about.find(text, first)
    }
}

impl About {
    pub(crate) fn find(&self, text: &str, first: bool) -> Filter {
        assert!(
            !self.sealed,
            "şifreli `{}` sütununun içinde aranmaz",
            self.name
        );
        let text = text.trim().replace('\0', "\u{FFFD}");
        if text.is_empty() {
            return Filter::all([]);
        }
        let (name, text) = if self.searched.is_some() {
            (self.search_name(), search::folded(&text))
        } else {
            (self.name.to_owned(), text)
        };
        let bind = Bind {
            value: Value::Text(text),
            kind: Type::LongText,
        };
        Filter(Node::Find(name, bind, first))
    }
}

impl Column<i64> {
    /// Kaydın kaçıncı yazımı olduğunu sayan sütun. Kayıt eklenince 1 olur, her değişiklikte bir artar.
    /// Değişiklik [`Write::version`](crate::Write::version) ile yapılırsa, kaydı bu sırada başkası
    /// değiştirdiyse yazılmaz.\
    /// A column that counts how many times the record was written. It is 1 when the record is added
    /// and goes up by one with every change. If a change is made with
    /// [`Write::version`](crate::Write::version), it is not written when someone else changed the
    /// record in the meantime.
    #[must_use]
    pub const fn version(name: &'static str) -> Self {
        let mut all = Self::with(name, Type::Number(0));
        all.about.version = true;
        all.about.default = Some(Fixed::Number(1));
        all
    }
}

pub(crate) mod sealed {
    pub trait Sealed {}
    impl<T: crate::Stored> Sealed for super::Column<T> {}
}

/// Türü ne olursa olsun bir sütun; [`Table::new`] listesinde kullanılır.\
/// A column whatever its type is; it is used in the list of [`Table::new`].
pub trait AnyColumn: Sync + sealed::Sealed {
    /// Veritabanındaki adı.\
    /// Its name in the database.
    fn id(&self) -> &'static str {
        self.about().name
    }

    /// Veritabanındaki türü.\
    /// Its type in the database.
    fn kind(&self) -> Type {
        self.about().kind
    }

    /// Değeri veritabanında şifreli mi durur?\
    /// Is its value encrypted in the database?
    fn is_sealed(&self) -> bool {
        self.about().sealed
    }

    /// Değeri bir kişiye mi aittir?\
    /// Does its value belong to a person?
    fn is_personal(&self) -> bool {
        self.about().personal
    }

    #[doc(hidden)]
    fn about(&self) -> About;
}

impl<T: Stored> AnyColumn for Column<T> {
    fn about(&self) -> About {
        self.about
    }
}
