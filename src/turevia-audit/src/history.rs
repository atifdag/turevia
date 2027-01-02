use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use turevia_data::{Cell, Column, Filter, Row, Table};
use turevia_locale::{Date, DateTime, Locale, fill};
use turevia_messages::Words;
use turevia_screens::{Moment, device_name};
use turevia_theme::{Icon, Tone};

use crate::{Field, WhoKind, field};

/// Listenin satırındaki değerlerin yeri; [`History::table`] sütunları bu sıradadır.\
/// The places of the values in a row of the list; the columns of [`History::table`] are in this order.
const AT: usize = 0;
const WHO: usize = 1;
const ACTION: usize = 2;
const SUBJECT: usize = 3;
const RECORD: usize = 4;
const KIND: usize = 5;
const FIELDS: usize = 6;

/// `turevia-account` paketinin hesap tablosu.\
/// The table of accounts of the `turevia-account` package.
const ACCOUNTS: &str = "turevia_accounts";

/// Ekranda adı yazılacak şey. İz yalnız kısa adları ve numaraları tutar; okunur yazıyı uygulama verir.\
/// Something whose name is written on the screen. The record keeps only short names and numbers; the app
/// gives the readable text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Told<'a> {
    /// Kullanıcının numarası.\
    /// The number of a user.
    User(&'a str),
    /// Destek veren kişinin numarası.\
    /// The number of a person who gives support.
    Support(&'a str),
    /// Kendiliğinden çalışan işin adı.\
    /// The name of a job that runs by itself.
    Job(&'a str),
    /// Uygulamanın kendi olayı, örneğin “raporu indirdi”.\
    /// An event of the app's own, for example “downloaded the report”.
    Action(&'a str),
    /// Tablo; ekranda bölümün adı yazar.\
    /// A table; the name of the section is written on the screen.
    Subject(&'a str),
    /// Tablodaki kayıt.\
    /// A record in a table.
    Record {
        /// Tablo.\
        /// The table.
        subject: &'a str,
        /// Kaydın numarası.\
        /// The number of the record.
        id: &'a str,
    },
    /// Değişen alanın başlığı.\
    /// The title of a field that changed.
    Field {
        /// Tablo.\
        /// The table.
        subject: &'a str,
        /// Sütun.\
        /// The column.
        name: &'a str,
    },
    /// Değişen alanın değeri. Yazı verilmezse gün, saat ve evet-hayır değeri kullanıcının diliyle, ötekiler
    /// olduğu gibi yazar.\
    /// The value of a field that changed. If no text is given, a day, a time and a yes-no value are written
    /// in the language of the user and the others as they are.
    Value {
        /// Tablo.\
        /// The table.
        subject: &'a str,
        /// Kaydın numarası.\
        /// The number of the record.
        id: &'a str,
        /// Sütun.\
        /// The column.
        name: &'a str,
        /// İzde duran değer.\
        /// The value in the record.
        value: &'a str,
    },
}

type Tell = dyn Fn(Told<'_>, &Locale) -> Option<String> + Send + Sync;

/// İzin ekrandaki listesi: kişiye, işe, bölüme, kayda ve zamana göre süzülür; her satırda değişen
/// alanların eski ve yeni değeri yazar. Liste sunucudan bölüm bölüm gelir, ekranın akış parçası çizer.\
/// The list of the record of changes on the screen: it is filtered by person, action, section, record and
/// time, and each row shows the old and new values of the fields that changed. The list comes from the
/// server part by part and the timeline of the screen draws it.
///
/// Yazıları veren işlev bir şeyin adını bilmiyorsa `None` verir; o zaman hazır yazı, o da yoksa kısa ad
/// görünür.\
/// The function that gives the texts returns `None` if it does not know the name of something; then the
/// ready text is seen, and if there is none, the short name.
///
/// ```
/// use turevia_audit::{History, Told};
/// use turevia_data::{Cell, Row};
/// use turevia_locale::Locale;
///
/// let history = History::new(|told, _| {
///     let text = match told {
///         Told::Subject("customers") => "Customers",
///         Told::Field { name: "city", .. } => "City",
///         _ => return None,
///     };
///     Some(text.to_owned())
/// });
///
/// // Satır sunucudan gelir; burada elle yazıldı.
/// // The row comes from the server; here it is written by hand.
/// let row = Row::new(
///     "8",
///     [
///         Cell::DateTime("2027-01-02T10:28".parse().unwrap()),
///         Cell::choice("user-7", "Ada Brook"),
///         Cell::choice("changed", ""),
///         Cell::choice("customers", ""),
///         Cell::choice("42", "North Ltd."),
///         Cell::from("user"),
///         Cell::from(r#"[{"name":"city","before":"York","after":"Leeds"}]"#),
///     ],
/// );
/// let moments = history.moments(&[row], &Locale::ENGLISH);
/// assert_eq!(moments[0].title, "changed a record in Customers");
/// assert_eq!(moments[0].changes[0].label, "City");
/// assert_eq!(moments[0].changes[0].after, "Leeds");
/// ```
#[derive(Clone)]
pub struct History {
    tell: Arc<Tell>,
    subjects: &'static [&'static str],
    actions: &'static [&'static str],
}

impl fmt::Debug for History {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("History")
    }
}

impl History {
    /// `tell` kısa adların ekrandaki yazısını verir.\
    /// `tell` gives the texts of the short names on the screen.
    #[must_use]
    pub fn new(tell: impl Fn(Told<'_>, &Locale) -> Option<String> + Send + Sync + 'static) -> Self {
        Self {
            tell: Arc::new(tell),
            subjects: &[],
            actions: &[],
        }
    }

    /// Filtrede her zaman duran bölümler. Verilmezse yalnız o anda listede olanlar seçilebilir.\
    /// The sections that are always in the filter. If not given, only the ones in the list at the moment can
    /// be chosen.
    #[must_use]
    pub const fn subjects(mut self, subjects: &'static [&'static str]) -> Self {
        self.subjects = subjects;
        self
    }

    /// Uygulamanın filtrede duran kendi olayları; ekleme, değiştirme ve silme kendiliğinden bulunur.\
    /// The app's own events in the filter; adding, changing and deleting are there by themselves.
    #[must_use]
    pub const fn actions(mut self, actions: &'static [&'static str]) -> Self {
        self.actions = actions;
        self
    }

    /// Listenin durumunu tutan tablo. Sunucu ve ekran aynı tanımı kullanır.\
    /// The table that keeps the state of the list. The server and the screen use the same definition.
    #[must_use]
    pub fn table() -> Table {
        let columns = [
            Column::date_time("at").filtered(),
            Column::choice("who").filtered(),
            Column::choice("action").filtered(),
            Column::choice("subject").filtered(),
            Column::choice("record").filtered(),
            Column::text("kind"),
            Column::text("fields"),
        ];
        Table::new(columns.map(Column::unsorted)).with_sizes([25])
    }

    /// Yalnız bir kaydın geçmişini gösteren tablo. Başkasının kaydını gizlemek ekranın işi değildir;
    /// sunucu da listeyi aynı kayda daraltmalıdır.\
    /// A table that shows only the history of one record. Hiding the records of others is not the work of
    /// the screen; the server must narrow the list to the same record too.
    #[must_use]
    pub fn of_record(subject: &str, id: &str) -> Table {
        let mut table = Self::table();
        table.set_filter("subject", Filter::OneOf(vec![subject.to_owned()]));
        table.set_filter("record", Filter::OneOf(vec![id.to_owned()]));
        table
    }

    /// Akışta basılan kaydın tablosu ve numarası. Kaydı açmak için veya listeyi
    /// [`of_record`](Self::of_record) ile daraltmak için kullanılır.\
    /// The table and the number of the record pressed in the timeline. It is used for opening the record or
    /// for narrowing the list with [`of_record`](Self::of_record).
    ///
    /// ```
    /// use turevia_audit::History;
    ///
    /// assert_eq!(History::pressed("customers/42"), ("customers", "42"));
    /// ```
    #[must_use]
    pub fn pressed(id: &str) -> (&str, &str) {
        id.split_once('/').unwrap_or(("", id))
    }

    /// Filtrenin başlığı.\
    /// The title of a filter.
    #[must_use]
    pub fn heading(column: &str, locale: &Locale) -> String {
        let words = Words::of(locale);
        let text = match column {
            "at" => words.when,
            "who" => words.who,
            "action" => words.action,
            "subject" => words.subject,
            "record" => words.record,
            _ => "",
        };
        text.to_owned()
    }

    /// Filtrenin seçenekleri: kısa adı ve yazısı. Kişiler ve kayıtlar, `rows` içinde geçenlerdir; `table`
    /// içinde seçili olan da kalır.\
    /// The options of a filter: the short name and the text. The people and the records are the ones in
    /// `rows`; what is chosen in `table` stays too.
    #[must_use]
    pub fn options(
        &self,
        column: &str,
        table: &Table,
        rows: &[Row],
        locale: &Locale,
    ) -> Vec<(String, String)> {
        let (place, ready): (usize, Vec<&str>) = match column {
            "who" => (WHO, Vec::new()),
            "action" => {
                let own = self.actions.iter().copied();
                (
                    ACTION,
                    ["added", "changed", "deleted"]
                        .into_iter()
                        .chain(own)
                        .collect(),
                )
            }
            "subject" => (SUBJECT, self.subjects.to_vec()),
            "record" => (RECORD, Vec::new()),
            _ => return Vec::new(),
        };
        let mut all: Vec<(String, String)> = Vec::new();
        let mut add = |id: &str, label: String| {
            if !id.is_empty() && all.iter().all(|(one, _)| one != id) {
                all.push((id.to_owned(), label));
            }
        };
        for id in ready {
            add(id, self.option(place, id, locale));
        }
        for row in rows {
            let (id, _) = choice(row, place);
            let label = match place {
                WHO => self.who(row, locale),
                RECORD => self.record(row, locale),
                _ => self.option(place, id, locale),
            };
            add(id, label);
        }
        if let Some(Filter::OneOf(chosen)) = table.filter(column) {
            for id in chosen {
                add(id, self.option(place, id, locale));
            }
        }
        all
    }

    fn option(&self, place: usize, id: &str, locale: &Locale) -> String {
        let words = Words::of(locale);
        let told = match place {
            WHO => Told::User(id),
            SUBJECT => Told::Subject(id),
            ACTION => {
                let ready = match id {
                    "added" => words.action_added,
                    "changed" => words.action_changed,
                    "deleted" => words.action_deleted,
                    "support_opened" => words.action_support,
                    "person_erased" => words.action_erased,
                    _ => match account_event(id, words) {
                        Some((text, _, _)) => text,
                        None => return self.or_id(Told::Action(id), id, locale),
                    },
                };
                return ready.to_owned();
            }
            _ => return id.to_owned(),
        };
        self.or_id(told, id, locale)
    }

    fn or_id(&self, told: Told<'_>, id: &str, locale: &Locale) -> String {
        let words = Words::of(locale);
        (self.tell)(told, locale).unwrap_or_else(|| {
            let ready = match told {
                Told::Subject(ACCOUNTS) => words.accounts,
                Told::Subject("turevia_account_links") => words.invites,
                Told::Field { subject, name } if of_account(subject) => {
                    account_field(name, words).unwrap_or(id)
                }
                _ => id,
            };
            ready.to_owned()
        })
    }

    fn who(&self, row: &Row, locale: &Locale) -> String {
        let (id, label) = choice(row, WHO);
        let kind = WhoKind::of(text(row, KIND));
        let told = match kind {
            WhoKind::User => Told::User(id),
            WhoKind::Job => Told::Job(id),
            WhoKind::Support => Told::Support(id),
        };
        let words = Words::of(locale);
        let name = if label.is_empty() {
            (self.tell)(told, locale)
        } else {
            Some(label.to_owned())
        };
        // Giriş denemesini yapanın kim olduğu bilinmez.
        // It is not known who tried to sign in.
        let unknown = told == Told::Job("sign_in");
        let name = name.or_else(|| unknown.then(|| words.not_signed_in.to_owned()));
        let named = |text, name: &str| fill(text, locale, &[("name", name.into())]);
        match (kind, name) {
            (WhoKind::Support, name) => named(words.support_person, name.as_deref().unwrap_or(id)),
            (WhoKind::Job, None) => named(words.background_job, id),
            (_, name) => name.unwrap_or_else(|| id.to_owned()),
        }
    }

    fn record(&self, row: &Row, locale: &Locale) -> String {
        let ((subject, _), (id, label)) = (choice(row, SUBJECT), choice(row, RECORD));
        if label.is_empty() {
            self.or_id(Told::Record { subject, id }, id, locale)
        } else {
            label.to_owned()
        }
    }

    /// Satırların akıştaki karşılığı.\
    /// The rows as records of the timeline.
    #[must_use]
    pub fn moments(&self, rows: &[Row], locale: &Locale) -> Vec<Moment> {
        rows.iter()
            .filter_map(|row| self.moment(row, locale))
            .collect()
    }

    fn moment(&self, row: &Row, locale: &Locale) -> Option<Moment> {
        let Some(Cell::DateTime(at)) = row.cells.get(AT) else {
            return None;
        };
        let words = Words::of(locale);
        let ((action, _), (subject, _)) = (choice(row, ACTION), choice(row, SUBJECT));
        let section = self.or_id(Told::Subject(subject), subject, locale);
        let did = |text| fill(text, locale, &[("subject", section.as_str().into())]);
        let (icon, tone, title) = match action {
            "added" => (Icon::Add, Tone::Success, did(words.did_add)),
            "changed" => (Icon::Edit, Tone::Warning, did(words.did_change)),
            "deleted" => (Icon::Delete, Tone::Danger, did(words.did_delete)),
            "support_opened" => (Icon::Shield, Tone::Info, words.did_support.to_owned()),
            "person_erased" => (Icon::Delete, Tone::Danger, words.did_erase.to_owned()),
            _ => match account_event(action, words) {
                Some((title, icon, tone)) => (icon, tone, title.to_owned()),
                None => {
                    let title = self.or_id(Told::Action(action), action, locale);
                    (Icon::Info, Tone::Info, title)
                }
            },
        };
        let mut moment = Moment::new(icon, title, *at).tone(tone);
        let who = self.who(row, locale);
        if !who.is_empty() {
            moment = moment.person(who);
        }
        let (id, _) = choice(row, RECORD);
        if !id.is_empty() {
            moment = moment.record(format!("{subject}/{id}"), self.record(row, locale));
        }
        for one in field::read(text(row, FIELDS)) {
            let name = &one.name;
            let label = self.or_id(Told::Field { subject, name }, name, locale);
            let (before, after) = self.values(&one, action, (subject, id), locale);
            moment = moment.change(label, before, after);
        }
        Some(moment)
    }

    /// Alanın eski ve yeni değerinin yazısı.\
    /// The texts of the old and the new value of a field.
    fn values(
        &self,
        field: &Field,
        action: &str,
        (subject, id): (&str, &str),
        locale: &Locale,
    ) -> (String, String) {
        let words = Words::of(locale);
        if field.secret {
            return (String::new(), words.hidden_value.to_owned());
        }
        if field.personal && field.before.is_none() && field.after.is_none() {
            return (String::new(), words.erased_value.to_owned());
        }
        let shown = |value: &Option<String>| {
            let Some(value) = value else {
                return words.empty.to_owned();
            };
            let name = &field.name;
            let told = Told::Value {
                subject,
                id,
                name,
                value,
            };
            let ready = || {
                let ready = of_account(subject).then(|| account_value(name, value, words));
                ready.flatten().unwrap_or_else(|| local(value, locale))
            };
            (self.tell)(told, locale).unwrap_or_else(ready)
        };
        // Eklenen kaydın ve olayın eski değeri yoktur; yalnız değişende “boştu” demenin anlamı vardır.
        // A record that was added and an event have no old value; saying “it was empty” makes sense only
        // for a change.
        let before = match action {
            "changed" | "deleted" => shown(&field.before),
            _ => String::new(),
        };
        (before, shown(&field.after))
    }
}

/// Ada bakmadan anlaşılan değerleri kullanıcının diliyle yazar. Sayı olduğu gibi kalır; müşteri numarası
/// da tutar da sayıdır ve ikisi ayrı yazılır.\
/// Writes the values that are understood without their names in the language of the user. A number stays as
/// it is; a customer number and an amount are both numbers and are written differently.
fn local(value: &str, locale: &Locale) -> String {
    let words = Words::of(locale);
    match value {
        "true" => return words.yes.to_owned(),
        "false" => return words.no.to_owned(),
        _ => {}
    }
    if let Ok(moment) = value.parse::<DateTime>() {
        return locale.format_date_time(moment);
    }
    if let Ok(day) = value.parse::<Date>() {
        return locale.dates.format(day);
    }
    value.to_owned()
}

fn choice(row: &Row, place: usize) -> (&str, &str) {
    match row.cells.get(place) {
        Some(Cell::Choice(id, label)) => (id, label),
        _ => ("", ""),
    }
}

fn text(row: &Row, place: usize) -> &str {
    match row.cells.get(place) {
        Some(Cell::Text(text)) => text,
        _ => "",
    }
}

fn ids(rows: &[Row], place: usize) -> impl Iterator<Item = &str> {
    rows.iter()
        .map(move |row| choice(row, place).0)
        .filter(|id| !id.is_empty())
}

/// `turevia-account` paketinin yazdığı olayların yazısı, simgesi ve rengi.\
/// The text, the icon and the color of the events written by the `turevia-account` package.
fn account_event(action: &str, words: &Words) -> Option<(&'static str, Icon, Tone)> {
    Some(match action {
        "signed_in" => (words.event_signed_in, Icon::User, Tone::Info),
        "sign_in_failed" => (words.event_sign_in_failed, Icon::Warning, Tone::Warning),
        "sessions_closed" => (words.event_sessions_closed, Icon::SignOut, Tone::Info),
        "password_reset_asked" => (words.event_reset_asked, Icon::Lock, Tone::Info),
        "second_step_added" => (words.event_second_added, Icon::Shield, Tone::Success),
        "second_step_removed" => (words.event_second_removed, Icon::Shield, Tone::Warning),
        "invited" => (words.event_invited, Icon::Mail, Tone::Info),
        "invite_withdrawn" => (words.event_invite_withdrawn, Icon::Mail, Tone::Warning),
        "invite_accepted" => (words.event_invite_accepted, Icon::Mail, Tone::Success),
        "identity_added" => (words.event_identity_added, Icon::User, Tone::Success),
        "identity_removed" => (words.event_identity_removed, Icon::User, Tone::Warning),
        _ => return None,
    })
}

/// Bölüm `turevia-account` paketinin mi?\
/// Is the section of the `turevia-account` package?
fn of_account(subject: &str) -> bool {
    matches!(subject, ACCOUNTS | "turevia_account_links")
}

/// Hesap olaylarındaki alanın adı.\
/// The name of a field in an event of an account.
fn account_field(name: &str, words: &Words) -> Option<&'static str> {
    Some(match name {
        "method" => words.field_method,
        "way" => words.field_way,
        "device" => words.field_device,
        "address" => words.field_address,
        "tenant" => words.field_tenant,
        "service" => words.field_service,
        "reason" => words.field_reason,
        "count" => words.field_count,
        "is_open" => words.field_open,
        "is_system" => words.field_system,
        "email" => words.email,
        "name" => words.full_name,
        "language" => words.language,
        "password" => words.password,
        _ => return None,
    })
}

/// Hesap olaylarındaki değerin yazısı: giriş yolu, kapanma nedeni ve cihazın okunur adı.\
/// The text of a value in an event of an account: the way to sign in, why it was closed and the readable name of
/// the device.
fn account_value(name: &str, value: &str, words: &Words) -> Option<String> {
    let text = match (name, value) {
        ("device", _) => {
            let name = device_name(value);
            return Some(if name.is_empty() {
                words.unknown_device.to_owned()
            } else {
                name
            });
        }
        ("method", "password") => words.password,
        ("method", "external") => words.way_external,
        ("method" | "way", "authenticator") => words.way_app,
        ("method" | "way", "sms") => words.way_sms,
        ("method" | "way", "email") => words.email,
        ("reason", "signed_out") => words.reason_signed_out,
        ("reason", "closed") => words.reason_closed,
        ("reason", "key_used_twice") => words.reason_used_twice,
        ("reason", "password_changed") => words.reason_password_changed,
        ("reason", "account_closed") => words.reason_account_closed,
        ("reason", "account_ended") => words.reason_account_ended,
        ("reason", "membership_ended") => words.reason_membership_ended,
        ("reason", "rules_changed") => words.reason_rules_changed,
        ("reason", "service_closed") => words.reason_service_closed,
        _ => return None,
    };
    Some(text.to_owned())
}

/// Satırlarda geçen kişilerin numaraları: değiştirenler ve değişen hesaplar. Sunucu adlarını tek sorguyla okur
/// ve [`name_rows`] ile yazar.\
/// The numbers of the people in the rows: the ones who changed something and the accounts that changed. The server
/// reads their names with one query and writes them with [`name_rows`].
#[must_use]
pub fn people_in(rows: &[Row]) -> BTreeSet<&str> {
    ids(rows, WHO).chain(records_in(rows, ACCOUNTS)).collect()
}

/// Satırlarda geçen, verilen tablodaki kayıtların numaraları.\
/// The numbers of the records in the rows that are in the given table.
#[must_use]
pub fn records_in<'a>(rows: &'a [Row], subject: &str) -> BTreeSet<&'a str> {
    let own = rows.iter().filter(|row| choice(row, SUBJECT).0 == subject);
    own.map(|row| choice(row, RECORD).0)
        .filter(|id| !id.is_empty())
        .collect()
}

/// Kişilerin ve kayıtların adını satırlara yazar; ekran numara yerine adı gösterir. Adı bilinmeyen için
/// `None` verilir.\
/// Writes the names of the people and the records into the rows; the screen shows the name instead of the
/// number. `None` is given for one whose name is not known.
///
/// ```
/// use turevia_audit::{Told, name_rows};
///
/// # fn name(rows: &mut [turevia_data::Row]) {
/// name_rows(rows, |told| match told {
///     Told::User("user-7") => Some("Ada Brook".to_owned()),
///     Told::Record { subject: "customers", id: "42" } => Some("North Ltd.".to_owned()),
///     _ => None,
/// });
/// # }
/// ```
pub fn name_rows(rows: &mut [Row], tell: impl Fn(Told<'_>) -> Option<String>) {
    for row in rows {
        let (who, subject, record) = (
            choice(row, WHO).0,
            choice(row, SUBJECT).0,
            choice(row, RECORD).0,
        );
        let who = match WhoKind::of(text(row, KIND)) {
            WhoKind::User => tell(Told::User(who)),
            WhoKind::Support => tell(Told::Support(who)),
            WhoKind::Job => tell(Told::Job(who)),
        };
        // Değişen kayıt hesapsa adı kişinin adıdır.
        // If the record that changed is an account, its name is the name of the person.
        let person = (subject == ACCOUNTS).then_some(Told::User(record));
        let record = tell(Told::Record {
            subject,
            id: record,
        });
        let record = record.or_else(|| person.and_then(&tell));
        for (place, name) in [(WHO, who), (RECORD, record)] {
            if let (Some(name), Some(Cell::Choice(_, label))) = (name, row.cells.get_mut(place)) {
                *label = name;
            }
        }
    }
}
