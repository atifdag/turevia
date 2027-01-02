//! Uydurma bir uygulamanın ayarları. Gerçek uygulamada değerler sunucuda durur.
//! The settings of a made-up app. In a real app the values are on the server.

use turevia_form::{Field, Form};
use turevia_locale::Locale;
use turevia_screens::SettingGroup;
use turevia_settings::{Current, Secret, Setting, Settings, Told};

use crate::GalleryTexts;

/// Faturanın son ödeme gününe kadar geçen gün.
/// The days until the last payment day of an invoice.
pub const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);

/// Faturanın para birimi.
/// The currency of an invoice.
pub const CURRENCY: Setting<String> =
    Setting::choice("invoice.currency", &["TRY", "EUR", "USD"], "TRY");

/// Fatura numarasının başı.
/// The start of the invoice number.
pub const PREFIX: Setting<String> = Setting::text("invoice.prefix", "FTR", 5);

/// Ödeme hatırlatması gönderilsin mi?
/// Should a payment reminder be sent?
pub const REMIND: Setting<bool> = Setting::flag("mail.remind", true);

/// E-posta sunucusunun parolası. Değeri hiçbir ekranda görünmez.
/// The password of the mail server. Its value is not seen on any screen.
pub const PASSWORD: Setting<Secret> = Setting::secret("mail.password", 60);

/// Ayarların ilk hâli: sistem yöneticisinin gördüğü varsayılan değerler.
/// The first state of the settings: the default values the system administrator sees.
#[must_use]
pub fn rules() -> Settings {
    Settings::new(&[&DUE_DAYS, &CURRENCY, &PREFIX, &REMIND, &PASSWORD])
}

/// Ayar ekranının bölümleri, yazılarıyla.
/// The parts of the settings screen with their texts.
#[must_use]
pub fn rule_groups(current: &Current, locale: &Locale) -> Vec<SettingGroup> {
    current.groups(locale, |told| rule_text(told, locale).map(str::to_owned))
}

/// Ayar değişikliklerinin iz listesindeki yazıları.
/// The texts of the changes of settings in the list of changes.
#[must_use]
pub fn rule_history(told: turevia_audit::Told<'_>, locale: &Locale) -> Option<String> {
    let tell = |told: Told<'_>| rule_text(told, locale).map(str::to_owned);
    rules().history_text(told, locale, tell)
}

/// Ayarın başlığı; sınır penceresinde de yazar.
/// The title of a setting; it is written in the limit window too.
#[must_use]
pub fn rule_title(name: &str, locale: &Locale) -> &'static str {
    rule_text(Told::Setting(name), locale).unwrap_or_default()
}

fn rule_text(told: Told<'_>, locale: &Locale) -> Option<&'static str> {
    let texts = GalleryTexts::of(locale);
    Some(match told {
        Told::Module("invoice") => texts.invoice,
        Told::Module("mail") => texts.mail,
        Told::Setting("invoice.due_days") => texts.rule_due,
        Told::Setting("invoice.currency") => texts.rule_currency,
        Told::Setting("invoice.prefix") => texts.rule_prefix,
        Told::Setting("mail.remind") => texts.rule_remind,
        Told::Setting("mail.password") => texts.rule_password,
        Told::Help("invoice.due_days") => texts.rule_due_help,
        Told::Help("invoice.prefix") => texts.rule_prefix_help,
        Told::Help("mail.remind") => texts.rule_remind_help,
        _ => return None,
    })
}

/// Sınır penceresindeki alanların adları.
/// The names of the fields in the limit window.
#[must_use]
pub fn limit_fields(form: &Form) -> Vec<&'static str> {
    form.fields().map(Field::name).collect()
}

/// Sınır penceresindeki alanın başlığı.
/// The title of a field in the limit window.
#[must_use]
pub fn limit_label(field: &str, locale: &Locale) -> String {
    Current::limit_label(field, locale)
}

/// Sınır penceresindeki seçenekler.
/// The options in the limit window.
#[must_use]
pub fn limit_options() -> Vec<(String, String)> {
    let all = ["TRY", "EUR", "USD"].into_iter();
    all.map(|id| (id.to_owned(), id.to_owned())).collect()
}
