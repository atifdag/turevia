//! Örnek form: bütün alan türleri, üç adım ve seçenekler.
//! The example form: every kind of field, three steps and the options.

use turevia_form::{Field, Form, Slider, Value, Values};
use turevia_locale::{Currency, Date, Locale, Weekday};
use turevia_messages::{CalendarWords, Words};
use turevia_validation::{
    Code, CountRule, DateRule, DateTimeRule, Error, FileRule, MoneyRule, NumberRule,
    OneTimeCodeRule, TextRule, TimeRule,
};

use crate::{GalleryTexts, LANGUAGES};

/// Formun adımlarındaki alanlar.
/// The fields in the steps of the form.
pub const STEPS: [&[&str]; 3] = [
    &[
        "name", "email", "phone", "identity", "code", "password", "again", "birthday", "city",
        "contact",
    ],
    &[
        "meeting",
        "wake",
        "wage",
        "iban",
        "years",
        "level",
        "days",
        "languages",
        "teams",
    ],
    &["color", "note", "papers", "news", "terms"],
];

/// Örnek formun boş hâli.
/// The example form, empty.
#[must_use]
pub fn sample_form(locale: Locale) -> Form {
    let password = TextRule::new().min(8).max(64);
    let papers = FileRule::new()
        .max_size(5 * 1024 * 1024)
        .kinds(&["pdf", "png"]);
    let first = Date::new(1900, 1, 1).expect("takvimde olan bir gün");
    Form::new(
        locale,
        [
            Field::text_with("name", TextRule::new().min(3).max(60)).required(),
            Field::email("email").required(),
            Field::phone("phone"),
            Field::identity_number("identity"),
            Field::one_time_code("code", OneTimeCodeRule::new()),
            Field::password("password", password).required(),
            Field::password("again", password).required(),
            Field::date("birthday", DateRule::new().first(first)),
            Field::choice("city").required(),
            Field::choice("contact"),
            Field::date_time("meeting", DateTimeRule::new()),
            Field::time("wake", TimeRule::new()),
            Field::money("wage", MoneyRule::new(Currency::LIRA).min(0)),
            Field::iban("iban"),
            Field::number("years", NumberRule::new(1).min(0).max(600)),
            Field::slider("level", Slider::new(0, 100).step(10)),
            Field::choices("days", CountRule::new().min(2)),
            Field::choices("languages", CountRule::new()),
            Field::choices("teams", CountRule::new()),
            Field::color("color"),
            Field::long_text("note", TextRule::new().max(500)),
            Field::files("papers", papers, CountRule::new().max(3)),
            Field::checkbox("news"),
            Field::checkbox("terms").required(),
        ],
    )
    .check("again", |values| {
        let same = values.text("password") == values.text("again");
        (!same).then_some(Code::Custom("passwords_differ"))
    })
    .steps(STEPS.map(|step| step.iter().copied()))
}

/// Uygulamanın kendi hata kodunun cümlesi.
/// The sentence for the app's own error code.
#[must_use]
pub fn explain(error: Error, locale: &Locale) -> Option<String> {
    let texts = GalleryTexts::of(locale);
    let text = match error.code {
        Code::Custom("passwords_differ") => texts.passwords_differ,
        crate::NAME_TAKEN => texts.name_taken,
        _ => return None,
    };
    Some(text.to_owned())
}

/// Alanın etiketi.
/// The label of the field.
#[must_use]
pub fn field_label(name: &str, locale: &Locale) -> &'static str {
    let texts = GalleryTexts::of(locale);
    match name {
        "name" => Words::of(locale).full_name,
        "email" => Words::of(locale).email,
        "phone" => texts.phone,
        "identity" => texts.identity,
        "code" => Words::of(locale).second_step,
        "password" => Words::of(locale).password,
        "again" => texts.password_again,
        "birthday" => texts.birthday,
        "city" => texts.city,
        "contact" => texts.contact,
        "meeting" => texts.meeting,
        "wake" => texts.wake,
        "wage" => texts.wage,
        "iban" => texts.iban,
        "years" => texts.years,
        "level" => texts.level,
        "days" => texts.days,
        "languages" => texts.languages,
        "teams" => texts.teams,
        "color" => texts.color,
        "note" => Words::of(locale).note,
        "papers" => texts.documents,
        "news" => texts.news,
        "terms" => texts.terms,
        _ => "",
    }
}

/// Alanın açıklaması.
/// The explanation of the field.
#[must_use]
pub fn field_help(name: &str, locale: &Locale) -> Option<&'static str> {
    let texts = GalleryTexts::of(locale);
    match name {
        "phone" => Some(texts.phone_help),
        "password" => Some(texts.password_help),
        "papers" => Some(texts.papers_help),
        _ => None,
    }
}

/// Şehirler; adları her dilde aynı yazılır.
/// Cities; their names are written the same in every language.
const CITIES: [&str; 16] = [
    "Adana",
    "Ankara",
    "Antalya",
    "Bursa",
    "Diyarbakır",
    "Erzurum",
    "Eskişehir",
    "Gaziantep",
    "Iğdır",
    "Isparta",
    "İstanbul",
    "İzmir",
    "Kayseri",
    "Konya",
    "Şanlıurfa",
    "Trabzon",
];

/// Seçim alanının seçenekleri: kısa adı ve yazısı.
/// The options of a choice field: the short name and its text.
#[must_use]
pub fn field_options(name: &str, locale: &Locale) -> Vec<(String, String)> {
    let texts = GalleryTexts::of(locale);
    let pairs: Vec<(&str, &str)> = match name {
        "city" => CITIES.map(|city| (city, city)).to_vec(),
        "contact" => vec![("email", Words::of(locale).email), ("phone", texts.phone)],
        "languages" => LANGUAGES.map(|(one, name)| (one.id, name)).to_vec(),
        "teams" => vec![
            ("design", texts.team_design),
            ("support", texts.support),
            ("sales", texts.team_sales),
            ("software", texts.team_software),
        ],
        "days" => {
            let ids = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
            let names = Weekday::ALL.map(|day| CalendarWords::of(locale).day(day));
            ids.into_iter().zip(names).collect()
        }
        _ => Vec::new(),
    };
    let owned = |(id, label): (&str, &str)| (id.to_owned(), label.to_owned());
    pairs.into_iter().map(owned).collect()
}

/// Gönderilen değerlerin özeti: etiketler ve dilin yazımıyla değerler. Parola ve kod yazılmaz.
/// A summary of the values sent: the labels and the values as the language writes them. The
/// password and the code are not written.
#[must_use]
pub fn summary(values: &Values, locale: &Locale) -> Vec<(String, String)> {
    let shown = values
        .iter()
        .filter(|(name, _)| !matches!(*name, "code" | "password" | "again" | "news" | "terms"));
    shown
        .map(|(name, value)| {
            let label = field_label(name, locale).to_owned();
            (
                label,
                value.map_or_else(String::new, |value| written(name, value, locale)),
            )
        })
        .collect()
}

fn written(name: &str, value: &Value, locale: &Locale) -> String {
    let options = field_options(name, locale);
    let label = |id: &String| {
        let found = options.iter().find(|(one, _)| one == id);
        found.map_or(id.clone(), |(_, label)| label.clone())
    };
    match value {
        Value::Text(text) => text.clone(),
        Value::Number(number) => match name {
            "wage" => Currency::LIRA.format(*number, locale.numbers),
            "years" => locale.numbers.format(*number, 1),
            _ => locale.numbers.format(*number, 0),
        },
        Value::Date(date) => locale.dates.format(*date),
        Value::Time(time) => locale.times.format(*time),
        Value::DateTime(moment) => locale.format_date_time(*moment),
        Value::Choice(one) => label(one),
        Value::Choices(all) => all.iter().map(label).collect::<Vec<_>>().join(", "),
        Value::Files(files) => {
            let names: Vec<_> = files.iter().map(|file| file.name.clone()).collect();
            names.join(", ")
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: örnek formdaki her alanın etiketinin ve seçim alanlarının seçeneklerinin olması.
    /// Niçin: dört uygulama aynı formu çizer; unutulan etiket hepsinde boş kalır. Nasıl: bütün
    /// alanlar gezilir.
    /// What: every field of the example form has a label and every choice has options. Why: four
    /// applications draw the same form, and a forgotten label would be empty in all of them. How:
    /// all the fields are walked.
    #[test]
    fn every_field_has_a_label_and_every_choice_has_options() {
        let locale = Locale::TURKISH;
        let form = sample_form(locale);
        for field in form.fields() {
            let name = field.name();
            assert!(!field_label(name, &locale).is_empty(), "{name}");
            let kind = format!("{:?}", field.kind());
            let choice = kind.starts_with("Choice");
            assert_eq!(!field_options(name, &locale).is_empty(), choice, "{name}");
        }
    }
}
