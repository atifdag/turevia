//! Uydurma verinin sınaması.\
//! Tests of the made-up data.

use turevia_locale::{Currency, Date, Locale};
use turevia_testing::Samples;
use turevia_validation::{
    EmailRule, IbanRule, IdentityNumberRule, PhoneRule, PlateRule, PostalCodeRule, Rule,
    TaxNumberRule, TextRule,
};

/// Neden: kurallardan geçmeyen örnek veri, sınamayı uygulamanın hatası yokken düşürür. Nasıl: üç dilde
/// yüzlerce değer üretilir ve formun kullandığı kurallarla okunur; saklanan biçim değişmemelidir.\
/// Why: sample data that does not pass the rules fails a test when the app has no fault. How: hundreds
/// of values are made in three languages and read with the rules the form uses; the stored form must
/// not change.
#[test]
fn made_up_values_pass_the_rules() {
    for locale in Locale::ALL {
        let mut samples = Samples::new(1, locale);
        let same = |rule: &dyn Fn(&str) -> Option<String>, text: String| {
            assert_eq!(rule(&text).as_deref(), Some(text.as_str()), "{text}");
        };
        for _ in 0..300 {
            let person = samples.person();
            same(
                &|text| TextRule::new().read(&locale, text).ok()?,
                person.name,
            );
            same(&|text| EmailRule.read(&locale, text).ok()?, person.email);
            same(&|text| PhoneRule.read(&locale, text).ok()?, person.phone);
            same(&|text| IbanRule.read(&locale, text).ok()?, samples.iban());
            let number = samples.identity_number();
            same(&|text| IdentityNumberRule.read(&locale, text).ok()?, number);
            let number = samples.tax_number();
            same(
                &|text| TaxNumberRule::new().read(&locale, text).ok()?,
                number,
            );
            same(&|text| PlateRule.read(&locale, text).ok()?, samples.plate());
            if locale == Locale::TURKISH {
                same(
                    &|text| PostalCodeRule.read(&locale, text).ok()?,
                    samples.postal_code(),
                );
            }
        }
    }
}

/// Neden: aynı başlangıç değeri aynı veriyi vermezse düşen sınama yeniden kurulamaz; iki kişi aynı
/// adresi alırsa tek olması gereken sütun hata verir. Nasıl: iki üretici yan yana koşulur, çok sayıda
/// kişinin adresleri ve uçlar içinde kalan sayılar denetlenir.\
/// Why: if the same starting value does not give the same data a failed test cannot be made again; if
/// two people get the same address a column that must be unique gives an error. How: two makers run
/// side by side, the addresses of many people and numbers that must stay within their ends are checked.
#[test]
fn the_same_start_gives_the_same_data() {
    let (mut one, mut two) = (
        Samples::new(42, Locale::ARABIC),
        Samples::new(42, Locale::ARABIC),
    );
    let day = |year| Date::new(year, 1, 1).expect("gün geçerli");
    let mut emails = std::collections::HashSet::new();
    for _ in 0..500 {
        let person = one.person();
        assert_eq!(person, two.person());
        assert!(emails.insert(person.email));
        assert_eq!(one.organization(), two.organization());
        assert_eq!(one.address(), two.address());
        assert_eq!(one.note(2), two.note(2));
        let date = one.date_time(day(2025), day(2026));
        assert_eq!(date, two.date_time(day(2025), day(2026)));
        assert!(date.date.year() == 2025 || date.date == day(2026));
        let money = one.money(150, 90_000, Currency::LIRA);
        assert_eq!(money, two.money(150, 90_000, Currency::LIRA));
        assert!((150..=90_000).contains(&money.value));
    }
    let all: Vec<i64> = (0..200).map(|_| one.number(-1, 1)).collect();
    assert!([-1, 0, 1].iter().all(|number| all.contains(number)));
    assert_eq!(one.number(i64::MAX, i64::MAX), i64::MAX);
    one.number(i64::MIN, i64::MAX);
}
