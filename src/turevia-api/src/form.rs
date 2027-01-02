use serde_json::{Map, Value as Json, json};
use turevia_form::{File, FileState, Form, Kind as FieldKind, Value};
use turevia_locale::Locale;
use turevia_validation::{Code, Error, Fault, Kind};

/// Formun değerlerini sunucuya gidecek yazıya çevirir. Parola gibi gizli alanlar da yazılır; yazıyı
/// yalnız şifreli bağlantıyla gönderin. Dosyanın adı ve boyutu yazılır, içeriği yazılmaz.\
/// Turns the values of a form into the text that goes to the server. Secret fields such as a password
/// are in it too; send the text only over an encrypted connection. The name and size of a file are
/// written, not its content.
///
/// ```
/// use turevia_api::{read_form, write_form};
/// use turevia_form::{Field, Form};
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, MoneyRule};
///
/// // Ekran ile sunucu aynı tanımı kullanır.
/// // The screen and the server use the same definition.
/// fn customer(locale: Locale) -> Form {
///     let limit = MoneyRule::new(turevia_locale::Currency::LIRA);
///     Form::new(locale, [Field::text("name").required(), Field::money("limit", limit)])
/// }
///
/// let mut form = customer(Locale::TURKISH);
/// form.write("name", "Ada");
/// form.write("limit", "1.250,50");
/// let values = read_form(&write_form(&form), customer).unwrap();
/// assert_eq!(values.number("limit"), Some(125_050));
///
/// let fault = read_form(r#"{"fields": {"limit": 5}}"#, customer).unwrap_err();
/// assert_eq!(fault.fields[0].0, "name");
/// assert_eq!(fault.fields[0].1.code, Code::Required);
/// ```
#[must_use]
pub fn write_form(form: &Form) -> String {
    let fields = form.fields().filter_map(|field| {
        let name = field.name();
        // Uygulamanın kendi kuralı yazıyı yeniden okur; saklanan değerin türü bilinmez.
        // The app's own rule reads the text again; the type of its stored value is not known.
        let value = match field.kind() {
            FieldKind::Own(_) => Some(form.text(name).into()).filter(|text| text != ""),
            _ => form.value(name).map(|value| write_value(&value)),
        };
        Some((name.to_owned(), value?))
    });
    let fields: Map<_, _> = fields.collect();
    json!({ "locale": form.locale().id, "fields": fields }).to_string()
}

fn write_value(value: &Value) -> Json {
    match value {
        Value::Text(text) | Value::Choice(text) => text.as_str().into(),
        Value::Number(number) => (*number).into(),
        Value::Date(day) => day.to_string().into(),
        Value::Time(time) => time.to_string().into(),
        Value::DateTime(moment) => moment.to_string().into(),
        Value::Flag(on) => (*on).into(),
        Value::Choices(all) => json!(all),
        Value::Files(all) => {
            let all = all.iter();
            all.map(|file| json!({ "name": file.name, "size": file.size }))
                .collect()
        }
        _ => Json::Null,
    }
}

/// Sunucuda formu okur ve ekranda çalışan bütün kuralları yeniden çalıştırır. `form`, ekranın
/// kullandığı tanımı verilen dilde kurar. Tanımda olmayan alan atlanır.\
/// Reads the form on the server and runs all the rules that run on the screen again. `form` builds the
/// definition the screen uses in the given language. A field that is not in the definition is skipped.
///
/// # Errors
///
/// Yazı bir form değilse veya kabul edilmeyen alan varsa. Hatalar alanların adını taşır; ekran
/// yanıtı [`read_fault`](crate::read_fault) ile okuyup `form.receive` ile alanların altına yazar.\
/// If the text is not a form or a field is not accepted. The errors carry the names of the fields; the
/// screen reads the response with [`read_fault`](crate::read_fault) and writes them below the fields
/// with `form.receive`.
pub fn read_form(
    text: &str,
    form: impl FnOnce(Locale) -> Form,
) -> Result<turevia_form::Values, Fault> {
    let all = serde_json::from_str::<Json>(text).unwrap_or_default();
    let Some(fields) = all["fields"].as_object() else {
        return Err(Fault::new(Kind::InvalidInput).field("form", Error::new(Code::NotAccepted)));
    };
    let locale = Locale::choose(all["locale"].as_str().unwrap_or_default());
    let mut form = form(locale);
    let values: Vec<_> = form
        .fields()
        .filter_map(|field| {
            let value = fields.get(field.name()).filter(|value| !value.is_null())?;
            Some((field.name().to_owned(), read_value(field.kind(), value)))
        })
        .collect();
    form.take(values)
}

fn read_value(kind: &FieldKind, value: &Json) -> Option<Value> {
    match kind {
        FieldKind::Number(_) | FieldKind::Money(_) | FieldKind::Slider(_) => {
            value.as_i64().map(Value::Number)
        }
        FieldKind::Date(_) => value.as_str()?.parse().ok().map(Value::Date),
        FieldKind::Time(_) => value.as_str()?.parse().ok().map(Value::Time),
        FieldKind::DateTime(_) => value.as_str()?.parse().ok().map(Value::DateTime),
        FieldKind::Checkbox => value.as_bool().map(Value::Flag),
        FieldKind::Choice => Some(Value::Choice(value.as_str()?.to_owned())),
        FieldKind::Choices(_) => {
            let all = value.as_array()?.iter();
            let all = all.map(|one| one.as_str().map(str::to_owned));
            all.collect::<Option<_>>().map(Value::Choices)
        }
        FieldKind::Files(..) => {
            let all = value.as_array()?.iter().map(|one| {
                Some(File {
                    id: 0,
                    name: one["name"].as_str()?.to_owned(),
                    size: one["size"].as_u64()?,
                    state: FileState::Done,
                })
            });
            all.collect::<Option<_>>().map(Value::Files)
        }
        _ => Some(Value::Text(value.as_str()?.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use turevia_form::{Field, Slider};
    use turevia_locale::{Currency, Date, DateTime, Time};
    use turevia_validation::{
        CountRule, DateRule, DateTimeRule, EmailRule, FileRule, MoneyRule, NumberRule, TextRule,
        TimeRule,
    };

    use super::*;

    fn form(locale: Locale) -> Form {
        Form::new(
            locale,
            [
                Field::text("name").required(),
                Field::password("password", TextRule::new().min(8)),
                Field::phone("phone"),
                Field::number("weight", NumberRule::new(3)),
                Field::money("limit", MoneyRule::new(Currency::EURO).min(0)),
                Field::date("born", DateRule::new()),
                Field::time("opens", TimeRule::new()),
                Field::date_time("seen", DateTimeRule::new()),
                Field::checkbox("terms").required(),
                Field::choice("city"),
                Field::choices("tags", CountRule::new().max(2)),
                Field::files(
                    "papers",
                    FileRule::new().kinds(&["pdf"]),
                    CountRule::new().max(2),
                ),
                Field::slider("level", Slider::new(0, 10)),
                Field::own("work", EmailRule),
            ],
        )
        .check("city", |values| {
            (values.choice("city") == values.text("name")).then_some(Code::NotAccepted)
        })
    }

    /// Neden: bir türün değeri yolda değişirse kullanıcının yazdığından başka bir şey saklanır. Nasıl:
    /// her tür alan üç dilde doldurulur, yazılır ve sunucudaki değerler ekrandakilerle
    /// karşılaştırılır.\
    /// Why: if the value of a kind changes on the way, something other than what the user typed is
    /// stored. How: each kind of field is filled in three languages and written, and the values on the
    /// server are compared with those on the screen.
    #[test]
    fn the_server_reads_what_the_screen_has() {
        let day = Date::new(2026, 2, 28).unwrap();
        let time = Time::new(23, 5).unwrap();
        for locale in Locale::ALL {
            let mut form = form(locale);
            form.write("name", "Çağrı \"Ö\"");
            form.write("password", "  gizli parola ");
            form.write("phone", "0312 000 00 00");
            form.set("weight", 1_234_567);
            form.set("limit", 99_050);
            form.set("born", day);
            form.set("opens", time);
            form.set("seen", DateTime::new(day, time));
            form.tick("terms", true);
            form.choose("city", Some("konya"));
            form.choose_all("tags", ["a", "b"]);
            form.add_file("papers", "a.pdf", 12);
            form.slide("level", 7);
            form.write("work", "ada@example.com");
            let screen = form.values();
            let server = read_form(&write_form(&form), super::tests::form).unwrap();
            for (name, value) in screen.iter() {
                if name == "papers" {
                    let files = server.files(name).unwrap();
                    assert_eq!((files[0].name.as_str(), files[0].size), ("a.pdf", 12));
                } else {
                    assert_eq!(server.get(name), value, "{name}");
                }
            }
        }
    }

    /// Neden: tarayıcıyı atlayan istek kuralları da atlar. Nasıl: her alana kuralına veya türüne
    /// uymayan değer gönderilir, hepsinin hatasının birlikte ve kendi adıyla döndüğüne bakılır.\
    /// Why: a request that skips the browser skips the rules too. How: each field is sent a value that
    /// does not fit its rule or its type, and it is checked that the errors of all come back together,
    /// each with its own name.
    #[test]
    fn a_request_that_skips_the_screen_is_checked_too() {
        let text = json!({ "locale": "xx", "fields": {
            "name": 5,
            "password": "kısa",
            "phone": "12",
            "weight": "1",
            "limit": -1,
            "born": "2026-02-30",
            "opens": "25:00",
            "seen": [],
            "terms": false,
            "city": ["konya"],
            "tags": ["a", "b", "c"],
            "papers": [{ "name": "a.exe", "size": 1 }],
            "level": 11,
            "work": "ada",
            "unknown": 1,
        }});
        let fault = read_form(&text.to_string(), form).unwrap_err();
        let found: Vec<_> = fault
            .fields
            .iter()
            .map(|(name, error)| (name.as_str(), error.code))
            .collect();
        let wrong = Code::NotAccepted;
        assert_eq!(
            found,
            [
                ("name", wrong),
                ("password", Code::TooShort),
                ("phone", Code::InvalidPhone),
                ("weight", wrong),
                ("limit", Code::TooSmall),
                ("born", wrong),
                ("opens", wrong),
                ("seen", wrong),
                ("terms", Code::Required),
                ("city", wrong),
                ("tags", Code::TooMany),
                ("papers", Code::WrongFileType),
                ("level", Code::TooLarge),
                ("work", Code::InvalidEmail),
            ]
        );
        for broken in ["", "[]", r#"{"fields":[]}"#] {
            assert_eq!(read_form(broken, form).unwrap_err().fields[0].0, "form");
        }
        // Birkaç alana bakan kural da çalışır.
        // A rule that looks at several fields runs too.
        let text = r#"{"fields":{"name":"konya","terms":true,"city":"konya"}}"#;
        let fault = read_form(text, form).unwrap_err();
        assert_eq!(fault.fields.len(), 1);
        assert_eq!(fault.fields[0].0, "city");
    }
}
