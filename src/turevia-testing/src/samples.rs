use turevia_locale::{Currency, DateTime};
use turevia_locale::{Date, Locale, Money, Time};

use crate::names::{Names, of};

/// Uydurma bir kişi.\
/// A made-up person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    /// Adı ve soyadı.\
    /// The first and last name.
    pub name: String,
    /// Kimseye ulaşmayan e-posta adresi; `example.com` bunun için ayrılmıştır.\
    /// An email address that reaches nobody; `example.com` is kept for this.
    pub email: String,
    /// Ülke koduyla telefon.\
    /// The phone number with the country code.
    pub phone: String,
    /// Doğum tarihi; kişi 18 yaşından büyüktür.\
    /// The date of birth; the person is over 18.
    pub born: Date,
}

/// Gerçekçi ama uydurma veri üretir. Aynı başlangıç değeri her çalışmada ve her bilgisayarda aynı
/// veriyi verir; değerler Turevia'nın kurallarından geçer.\
/// Makes realistic but made-up data. The same starting value gives the same data in every run and on
/// every computer; the values pass the rules of Turevia.
///
/// Numaraların denetim haneleri doğrudur, bu yüzden biri rastlantıyla gerçek bir numaraya denk
/// gelebilir. Üretilen telefona ileti, üretilen hesaba para göndermeyin.\
/// The check digits of the numbers are right, so one can match a real number by chance. Do not send
/// messages to the phones or money to the accounts it makes.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_testing::Samples;
///
/// let mut samples = Samples::new(7, Locale::TURKISH);
/// let people: Vec<_> = (0..3).map(|_| samples.person()).collect();
/// assert_eq!(Samples::new(7, Locale::TURKISH).person(), people[0]);
/// assert!(people[0].email.ends_with("@example.com"));
/// ```
#[derive(Debug, Clone)]
pub struct Samples {
    state: u64,
    locale: Locale,
    /// Kaçıncı kişi; aynı ad iki kez gelse de adresi ayrılsın diye e-postaya eklenir.\
    /// Which person it is; it is added to the email so that the address differs even if the same name
    /// comes twice.
    people: u32,
}

impl Samples {
    /// Başlangıç değeri ve sözlerin dili.\
    /// The starting value and the language of the words.
    #[must_use]
    pub const fn new(start: u64, locale: Locale) -> Self {
        Self {
            state: start,
            locale,
            people: 0,
        }
    }

    fn names(&self) -> &'static Names {
        of(&self.locale)
    }

    /// Sıradaki sayı (SplitMix64).\
    /// The next number (SplitMix64).
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut all = self.state;
        all = (all ^ (all >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        all = (all ^ (all >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        all ^ (all >> 31)
    }

    /// İki uç arasında, uçlar içinde bir sayı.\
    /// A number between two ends, the ends included.
    ///
    /// # Panics
    ///
    /// `least`, `most` değerinden büyükse durur.\
    /// Stops if `least` is larger than `most`.
    pub fn number(&mut self, least: i64, most: i64) -> i64 {
        assert!(least <= most, "{least} > {most}");
        let width = i128::from(most) - i128::from(least) + 1;
        let at = (i128::from(self.next()) * width) >> 64;
        i64::try_from(i128::from(least) + at).unwrap_or(least)
    }

    /// Yüzde `percent` olasılıkla evet.\
    /// Yes with a chance of `percent` out of a hundred.
    pub fn chance(&mut self, percent: u8) -> bool {
        self.number(1, 100) <= percent.into()
    }

    /// Listeden biri.\
    /// One of a list.
    ///
    /// # Panics
    ///
    /// Liste boşsa durur.\
    /// Stops if the list is empty.
    pub fn one<'a, T>(&mut self, all: &'a [T]) -> &'a T {
        assert!(!all.is_empty(), "liste boş");
        let last = i64::try_from(all.len() - 1).unwrap_or(i64::MAX);
        &all[usize::try_from(self.number(0, last)).unwrap_or(0)]
    }

    fn digits(&mut self, count: usize) -> String {
        let digit = |_| char::from(b'0' + u8::try_from(self.number(0, 9)).unwrap_or(0));
        (0..count).map(digit).collect()
    }

    /// Ad ve soyadı.\
    /// A first and last name.
    pub fn name(&mut self) -> String {
        let names = self.names();
        format!("{} {}", self.one(names.first), self.one(names.last))
    }

    /// Adı, e-postası, telefonu ve doğum tarihiyle bir kişi.\
    /// A person with a name, an email, a phone and a date of birth.
    pub fn person(&mut self) -> Person {
        let name = self.name();
        self.people += 1;
        let plain = latin(&name);
        let start = if plain.is_empty() { "person" } else { &plain };
        Person {
            email: format!("{start}{}@example.com", self.people),
            phone: self.phone(),
            born: self.date(day(1950, 1, 1), day(2007, 12, 31)),
            name,
        }
    }

    /// Kuruluş adı.\
    /// The name of an organization.
    pub fn organization(&mut self) -> String {
        let names = self.names();
        let (firm, work) = (self.one(names.firms), self.one(names.works));
        let kind = self.one(names.kinds);
        if self.locale.id == "ar" {
            return format!("شركة {firm} {work} {kind}");
        }
        format!("{firm} {work} {kind}")
    }

    /// Ülke koduyla telefon numarası.\
    /// A phone number with the country code.
    pub fn phone(&mut self) -> String {
        let (start, rest) = self.names().phone;
        format!("{start}{}", self.digits(rest))
    }

    /// Şehir.\
    /// A city.
    pub fn city(&mut self) -> String {
        let cities = self.names().cities;
        self.one(cities).0.to_owned()
    }

    /// Sokak, numara, posta kodu ve şehirle açık adres.\
    /// A full address with a street, a number, a postal code and a city.
    pub fn address(&mut self) -> String {
        let names = self.names();
        let (city, start) = *self.one(names.cities);
        let (street, number) = (self.one(names.streets), self.number(1, 180));
        let code = format!("{start}{}", self.digits(3));
        match self.locale.id {
            "tr" => format!("{street} No: {number}, {code} {city}"),
            "ar" => format!("{number} {street}، {city} {code}"),
            _ => format!("{number} {street}, {city} {code}"),
        }
    }

    /// Posta kodu: beş hane, başı bir şehrindir.\
    /// A postal code: five digits whose start belongs to a city.
    pub fn postal_code(&mut self) -> String {
        let cities = self.names().cities;
        let start = self.one(cities).1;
        format!("{start}{}", self.digits(3))
    }

    /// Denetim hanesi doğru IBAN; banka kodu sıfırdır, böyle bir banka yoktur.\
    /// An IBAN with the right check digits; the bank code is zero and there is no such bank.
    pub fn iban(&mut self) -> String {
        let (country, start, rest) = self.names().iban;
        let account = format!("{start}{}", self.digits(rest));
        let letters = country.bytes().map(|one| (one - b'A' + 10).to_string());
        let all: String = account
            .chars()
            .chain(letters.collect::<String>().chars())
            .collect();
        let over = format!("{all}00")
            .bytes()
            .fold(0, |over, digit| (over * 10 + u32::from(digit - b'0')) % 97);
        format!("{country}{:02}{account}", 98 - over)
    }

    /// Denetim haneleri doğru T.C. kimlik numarası.\
    /// A Turkish identity number with the right check digits.
    pub fn identity_number(&mut self) -> String {
        // Sabit baş, gerçek bir numaraya denk gelme olasılığını düşürür; sıfıra indirmez.
        // The fixed start makes matching a real number less likely; it does not rule it out.
        let text = format!("10000{}", self.digits(4));
        let digits: Vec<u32> = text.bytes().map(|one| u32::from(one - b'0')).collect();
        let odd: u32 = digits.iter().step_by(2).sum();
        let even: u32 = digits.iter().skip(1).step_by(2).sum();
        let tenth = (odd * 7 + 10 * 9 - even) % 10;
        let last = (digits.iter().sum::<u32>() + tenth) % 10;
        format!("{text}{tenth}{last}")
    }

    /// Denetim hanesi doğru vergi numarası.\
    /// A Turkish tax number with the right check digit.
    pub fn tax_number(&mut self) -> String {
        let text = format!("000{}", self.digits(6));
        let places = (1..=9_u32).rev().zip(text.bytes());
        let sum: u32 = places
            .map(
                |(place, digit)| match (u32::from(digit - b'0') + place) % 10 {
                    9 => 9,
                    moved => (moved << place) % 9,
                },
            )
            .sum();
        format!("{text}{}", (10 - sum % 10) % 10)
    }

    /// Türkiye plakası.\
    /// A Turkish number plate.
    pub fn plate(&mut self) -> String {
        const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPRSTUVYZ";
        let province = self.number(1, 81);
        let (one, two) = (*self.one(LETTERS), *self.one(LETTERS));
        let number = self.number(100, 9_999);
        format!(
            "{province:02}{}{}{number}",
            char::from(one),
            char::from(two)
        )
    }

    /// İki uç arasında bir tutar; en küçük birimle verilir ve kuruşu çoğu kez yuvarlaktır.\
    /// An amount between two ends; they are given in the smallest unit, and the cents are mostly
    /// round.
    pub fn money(&mut self, least: i64, most: i64, currency: Currency) -> Money {
        let exact = self.number(least, most);
        let round = exact / 100 * 100;
        let value = if self.chance(70) && round >= least {
            round
        } else {
            exact
        };
        Money::new(value, currency)
    }

    /// İki gün arasında, uçlar içinde bir gün.\
    /// A day between two days, both included.
    ///
    /// # Panics
    ///
    /// `first`, `last` gününden sonraysa durur.\
    /// Stops if `first` is after `last`.
    pub fn date(&mut self, first: Date, last: Date) -> Date {
        let days = self.number(0, i64::from(last.number() - first.number()));
        let day = i32::try_from(days)
            .ok()
            .and_then(|days| first.add_days(days));
        day.unwrap_or(first)
    }

    /// İki gün arasında, mesai saatinde bir an.\
    /// A moment in working hours between two days.
    ///
    /// # Panics
    ///
    /// `first`, `last` gününden sonraysa durur.\
    /// Stops if `first` is after `last`.
    pub fn date_time(&mut self, first: Date, last: Date) -> DateTime {
        let date = self.date(first, last);
        let (hour, quarter) = (self.number(8, 17), self.number(0, 3));
        let hour = u8::try_from(hour).unwrap_or(8);
        let minute = u8::try_from(quarter * 15).unwrap_or(0);
        DateTime::new(date, Time::new(hour, minute).expect("saat geçerli"))
    }

    /// Ürün adı.\
    /// The name of a product.
    pub fn product(&mut self) -> String {
        let all = self.names().products;
        (*self.one(all)).to_owned()
    }

    /// Bu kadar cümlelik not.\
    /// A note of this many sentences.
    pub fn note(&mut self, sentences: usize) -> String {
        let all = self.names().sentences;
        let all: Vec<&str> = (0..sentences).map(|_| *self.one(all)).collect();
        all.join(" ")
    }
}

fn day(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("gün geçerli")
}

/// Adın e-postaya yazılan hâli: Türkçe harfler yakın Latin harfine döner, ötekiler atılır.\
/// The form of a name in an email: Turkish letters turn into the nearest Latin letter, others are left
/// out.
fn latin(name: &str) -> String {
    let letters = name.chars().filter_map(|letter| match letter {
        'ç' | 'Ç' => Some('c'),
        'ğ' | 'Ğ' => Some('g'),
        'ı' | 'I' | 'İ' => Some('i'),
        'ö' | 'Ö' => Some('o'),
        'ş' | 'Ş' => Some('s'),
        'ü' | 'Ü' => Some('u'),
        ' ' => Some('.'),
        _ => letter
            .is_ascii_alphabetic()
            .then(|| letter.to_ascii_lowercase()),
    });
    letters.collect::<String>().trim_matches('.').to_owned()
}
