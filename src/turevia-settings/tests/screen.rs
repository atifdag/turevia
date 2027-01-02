//! Ayar ekranının veritabanı olmadan sınaması.\
//! Tests of the settings screen without a database.

use turevia_audit::Told as Kept;
use turevia_form::{Submit, Value, Values};
use turevia_locale::Locale;
use turevia_settings::{Changes, Current, Setting, Settings, Source, Told};
use turevia_validation::Code;

const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);
const CURRENCY: Setting<String> =
    Setting::choice("invoice.currency", &["TRY", "EUR", "USD"], "TRY");
const REMIND: Setting<bool> = Setting::flag("mail.remind", true);
const SERVER: Setting<String> = Setting::text("mail.server", "localhost", 60).system();

fn settings() -> Settings {
    Settings::new(&[&DUE_DAYS, &REMIND, &CURRENCY, &SERVER])
}

fn tell(told: Told<'_>) -> Option<String> {
    let text = match told {
        Told::Module("invoice") => "Fatura",
        Told::Choice { id: "TRY", .. } => "Türk lirası",
        _ => return None,
    };
    Some(text.to_owned())
}

fn filled(now: &Current, name: &str, values: &[(&str, Value)]) -> Values {
    let mut form = now
        .limit_form(name, Locale::TURKISH)
        .expect("sınır çizilir");
    for (field, value) in values {
        form.set(field, value.clone());
    }
    match form.submit() {
        Submit::Ready(values) => values,
        other => panic!("form geçerli olmalı: {other:?}"),
    }
}

/// Neden: yönetici değerin nereden geldiğini ve sınırı yanlış görürse yanlış ayarı değiştirir. Nasıl:
/// sistemin değeri değişir, iki ayara sınır çizilir ve ekranın satırlarındaki yazılara bakılır; sonra değer
/// bırakılır ve sınırlar kaldırılır.\
/// Why: an administrator who sees a wrong source or limit changes the wrong setting. How: a value of the
/// system changes, limits are set on two settings and the texts in the rows of the screen are looked at;
/// then the value is let go of and the limits are taken away.
#[test]
fn rows_tell_the_source_and_the_limit() {
    let locale = Locale::TURKISH;
    let now = settings().defaults();
    let now = now
        .change(&Changes::new().set(&DUE_DAYS, 45))
        .expect("uyar");
    let ends = [("least", Value::Number(10)), ("most", Value::Number(60))];
    let limits = now.limits(DUE_DAYS.name(), &filled(&now, DUE_DAYS.name(), &ends));
    let now = now.change(&limits.expect("sınır")).expect("uyar");
    let open = Value::Choices(vec!["TRY".to_owned(), "EUR".to_owned()]);
    let limits = now.limits(
        CURRENCY.name(),
        &filled(&now, CURRENCY.name(), &[("open", open)]),
    );
    let now = now.change(&limits.expect("sınır")).expect("uyar");

    let groups = now.groups(&locale, tell);
    let titles: Vec<_> = groups.iter().map(|one| one.title.as_str()).collect();
    assert_eq!(titles, ["Fatura", "mail"]);
    let [due, currency] = groups[0].settings.as_slice() else {
        panic!("iki fatura ayarı beklenir");
    };
    assert_eq!(due.source, "Sistemin değeri");
    assert_eq!(due.back.as_deref(), Some("Varsayılana dön"));
    assert_eq!(due.limit.as_deref(), Some("Kurumlarda 10 ile 60 arası"));
    assert_eq!(
        (currency.source.as_str(), &currency.back),
        ("Varsayılan değer", &None)
    );
    assert_eq!(
        currency.limit.as_deref(),
        Some("Kurumlarda: Türk lirası, EUR")
    );
    assert_eq!(currency.options.len(), 3);
    assert_eq!(groups[1].settings[1].limit, None);
    assert!(now.limit_form(SERVER.name(), locale).is_none());

    let now = now
        .change(&settings().reset(DUE_DAYS.name()).expect("bilinir"))
        .expect("uyar");
    assert_eq!(
        (now.get(&DUE_DAYS), now.source(&DUE_DAYS)),
        (30, Source::Default)
    );
    let closed = [("closed", Value::Flag(true))];
    let limits = now.limits(REMIND.name(), &filled(&now, REMIND.name(), &closed));
    let now = now.change(&limits.expect("sınır")).expect("uyar");
    assert_eq!(
        now.groups(&locale, tell)[1].settings[0].limit.as_deref(),
        Some("Kurumlar değiştiremez")
    );
    // Sınır formu boşaltılınca sınır kalkar.
    // When the limit form is emptied the limit is taken away.
    let mut form = now
        .limit_form(DUE_DAYS.name(), locale)
        .expect("sınır çizilir");
    form.clear("least");
    form.clear("most");
    let limits = now.limits(DUE_DAYS.name(), &form.values()).expect("sınır");
    let now = now.change(&limits).expect("uyar");
    assert_eq!(
        now.groups(&locale, tell)[0].settings[0].limit.as_deref(),
        Some("")
    );
}

/// Neden: sistemin kendi değeri kurumlara çizdiği sınırın dışında kalırsa değeri olmayan kurum kuralsız
/// kalır; kurumun ekranı da kapalı ayarı göstermemelidir. Nasıl: dar bir sınır denenir; kurumun değerleri
/// sunucunun gönderdiği yazıdan okunur ve bir ayar bırakılır, formda yazılmış öteki alana bakılır.\
/// Why: if the value of the system itself is outside the limit it sets, a tenant without a value is left
/// without a rule; the screen of a tenant must not show a closed setting either. How: a narrow limit is
/// tried; the values of a tenant are read from the text the server sends, one setting is let go of and the
/// other field typed in the form is looked at.
#[test]
fn a_tenant_keeps_to_the_limit_of_the_system() {
    let now = settings().defaults();
    let narrow = now.change(&Changes::new().limit(&DUE_DAYS, 40, 60));
    let (name, error) = narrow.expect_err("30 gün sınırın altında");
    assert_eq!((name, error.code), (DUE_DAYS.name(), Code::TooSmall));

    let sent = r#"{"tenant":true,"settings":[
        {"name":"invoice.due_days","system":"45","tenant":"60","limit":"range:10,60"},
        {"name":"invoice.currency","system":null,"tenant":"USD","limit":"only:TRY,EUR"},
        {"name":"mail.remind","system":null,"tenant":null,"limit":"fixed"}]}"#;
    let now = settings().current(sent).expect("okunur");
    assert_eq!(
        (now.get(&DUE_DAYS), now.source(&DUE_DAYS)),
        (60, Source::Tenant)
    );
    assert_eq!(now.source(&CURRENCY), Source::Default);
    let groups = now.groups(&Locale::ENGLISH, tell);
    assert_eq!((groups.len(), groups[0].settings.len()), (1, 2));
    assert_eq!(
        groups[0].settings[0].back.as_deref(),
        Some("Go back to the system value")
    );
    assert_eq!(groups[0].settings[0].limit, None);
    assert!(now.change(&Changes::new().set(&REMIND, false)).is_err());

    let mut form = now.form(Locale::ENGLISH);
    form.set("invoice.currency", Value::Choice("EUR".to_owned()));
    let back = settings().reset("invoice.due_days").expect("bilinir");
    now.change(&back)
        .expect("uyar")
        .refresh(&mut form, "invoice.due_days");
    assert_eq!(form.value("invoice.due_days"), Some(Value::Number(45)));
    assert!(form.is_chosen("invoice.currency", "EUR"));
}

/// Neden: izde sınır, makinenin okuduğu yazıyla durur; yönetici onu listede okuyamaz. Nasıl: izdeki sınır ve
/// değerler verilir, çıkan cümlelere bakılır; başka tablonun aynı adlı alanı karışmamalıdır.\
/// Why: a limit is kept in the record as a text the machine reads; an administrator cannot read it in the
/// list. How: a limit and values from the record are given and the sentences are looked at; a field of the
/// same name in another table must not be mixed up.
#[test]
fn changes_of_settings_are_readable_in_the_list() {
    let text = |subject, id, name, value| {
        let told = Kept::Value {
            subject,
            id,
            name,
            value,
        };
        settings().history_text(told, &Locale::TURKISH, tell)
    };
    let own = "turevia_settings";
    let due = DUE_DAYS.name();
    let seen = [
        text(own, due, "limits", "range:10,60"),
        text("turevia_tenant_settings", CURRENCY.name(), "value", "TRY"),
        text("prices", due, "value", "45"),
    ];
    let expected = [
        Some("Kurumlarda 10 ile 60 arası".to_owned()),
        Some("Türk lirası".to_owned()),
        None,
    ];
    assert_eq!(seen, expected);
}
