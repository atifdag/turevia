use turevia_audit::Told as Kept;
use turevia_form::{Field, Form, Value, Values};
use turevia_locale::{Locale, fill};
use turevia_messages::Words;
use turevia_screens::{SettingGroup, SettingLine};
use turevia_validation::{Code, CountRule, NumberRule};

use crate::current::One;
use crate::setting::{About, Bound, Held, Shape};
use crate::{Changes, Current, Settings, Source};

/// Sınır formundaki alanlar.\
/// The fields of the limit form.
const CLOSED: &str = "closed";
const LEAST: &str = "least";
const MOST: &str = "most";
const OPEN: &str = "open";

/// Ayar ekranında adı yazılacak şey; okunur yazıyı uygulama verir.\
/// Something whose name is written on the settings screen; the app gives the readable text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Told<'a> {
    /// Modül: ayarın adının ilk noktaya kadarki bölümü.\
    /// A module: the part of the name of the setting up to the first dot.
    Module(&'a str),
    /// Ayarın başlığı.\
    /// The title of a setting.
    Setting(&'a str),
    /// Ayarın açıklaması; istenmiyorsa `None` verilir.\
    /// The explanation of a setting; `None` is given if it is not wanted.
    Help(&'a str),
    /// Ayarın bir seçeneği.\
    /// An option of a setting.
    Choice {
        /// Ayarın adı.\
        /// The name of the setting.
        setting: &'a str,
        /// Seçenek.\
        /// The option.
        id: &'a str,
    },
}

fn or_id(tell: &impl Fn(Told<'_>) -> Option<String>, told: Told<'_>, id: &str) -> String {
    tell(told).unwrap_or_else(|| id.to_owned())
}

impl One {
    fn line(
        &self,
        tenant: bool,
        locale: &Locale,
        tell: &impl Fn(Told<'_>) -> Option<String>,
    ) -> SettingLine {
        let (words, name) = (Words::of(locale), self.about.name);
        let named = |id: &str| or_id(tell, Told::Choice { setting: name, id }, id);
        let options = self.options(tenant);
        let mut line = SettingLine::new(name, or_id(tell, Told::Setting(name), name))
            .options(
                options
                    .into_iter()
                    .map(|id| (id.to_owned(), named(id)))
                    .collect(),
            )
            .source(match self.source() {
                Source::Default => words.from_default,
                Source::System => words.from_system,
                Source::Tenant => words.from_tenant,
            });
        line.help = tell(Told::Help(name));
        if self.about.shape.is_secret() {
            let (saved, missing) = (words.secret_saved, words.secret_missing);
            if self.source() == Source::Default {
                line.source = missing.to_owned();
            } else {
                let help = line.help.iter().map(String::as_str);
                line.help = Some(help.chain([saved]).collect::<Vec<_>>().join(" "));
            }
        }
        line.back = match (self.source(), tenant) {
            (Source::Tenant, _) => Some(words.back_to_system.to_owned()),
            (Source::System, false) if self.about.shape.is_secret() => {
                Some(words.remove.to_owned())
            }
            (Source::System, false) => Some(words.back_to_default.to_owned()),
            _ => None,
        };
        // Sistemin kendi ayarı kurumlara hiç açılmaz; ona sınır da çizilmez.
        // A setting of the system itself is never open to the tenants, so no limit is set for it either.
        if !tenant && !self.about.system {
            let text = |bound| bound_text(&self.about, bound, locale, named);
            line.limit = Some(self.bound.as_ref().map(text).unwrap_or_default());
        }
        line
    }
}

/// Sınırın ekrandaki yazısı.\
/// The text of the limit on the screen.
fn bound_text(
    about: &About,
    bound: &Bound,
    locale: &Locale,
    named: impl Fn(&str) -> String,
) -> String {
    let words = Words::of(locale);
    let number = |value: i64| {
        let decimals = match about.shape {
            Shape::Number { decimals, .. } => decimals,
            _ => 0,
        };
        locale.numbers.format(value, decimals)
    };
    match bound {
        Bound::Fixed => words.closed_to_tenants.to_owned(),
        Bound::Range(least, most) => {
            let (least, most) = (number(*least), number(*most));
            let values = [
                ("least", least.as_str().into()),
                ("most", most.as_str().into()),
            ];
            fill(words.tenants_between, locale, &values)
        }
        Bound::Only(open) => {
            let open: Vec<_> = open.iter().map(|id| named(id)).collect();
            let open = open.join(", ");
            let values = [("options", open.as_str().into())];
            fill(words.tenants_only, locale, &values)
        }
    }
}

/// Ayarların izde duran tabloları.\
/// The tables of the settings in the record of changes.
const TABLES: [&str; 2] = ["turevia_settings", "turevia_tenant_settings"];

impl Settings {
    /// Ayar değişikliklerinin iz listesindeki yazıları: bölümün ve ayarın adı, değerin ve sınırın okunur
    /// hâli. Ayarlarla ilgisi olmayan için `None` verir; uygulama kendi yazısını arar.\
    /// The texts of the changes of settings in the list of the record of changes: the names of the section
    /// and the setting and the readable form of the value and the limit. It gives `None` for what has nothing
    /// to do with the settings, and the app looks for its own text.
    ///
    /// ```
    /// use turevia_audit::Told as Kept;
    /// use turevia_locale::Locale;
    /// use turevia_settings::{Setting, Settings, Told};
    ///
    /// const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);
    ///
    /// let settings = Settings::new(&[&DUE_DAYS]);
    /// let text = |told| settings.history_text(told, &Locale::ENGLISH, |told| match told {
    ///     Told::Setting("invoice.due_days") => Some("Due days".to_owned()),
    ///     _ => None,
    /// });
    /// let (subject, id) = ("turevia_settings", "invoice.due_days");
    /// assert_eq!(text(Kept::Record { subject, id }).as_deref(), Some("Due days"));
    /// assert_eq!(text(Kept::Subject("customers")), None);
    /// ```
    #[must_use]
    pub fn history_text(
        &self,
        told: Kept<'_>,
        locale: &Locale,
        tell: impl Fn(Told<'_>) -> Option<String>,
    ) -> Option<String> {
        let words = Words::of(locale);
        let (subject, text) = match told {
            Kept::Subject(subject) => (subject, Some(words.settings.to_owned())),
            Kept::Record { subject, id } => (subject, tell(Told::Setting(id))),
            Kept::Field { subject, name } => {
                let text = match name {
                    "value" | "secret" => Some(words.value.to_owned()),
                    "limits" => Some(words.tenant_limit.to_owned()),
                    _ => None,
                };
                (subject, text)
            }
            Kept::Value {
                subject,
                id,
                name,
                value,
            } => {
                let about = self.abouts().find(|about| about.name == id)?;
                let named = |one: &str| {
                    let told = Told::Choice {
                        setting: id,
                        id: one,
                    };
                    or_id(&tell, told, one)
                };
                let text = match (name, about.shape) {
                    ("limits", _) => {
                        let bound = Bound::read(value);
                        Some(bound_text(&about, &bound, locale, named))
                    }
                    (_, Shape::Choice { .. }) => Some(named(value)),
                    (_, Shape::Number { decimals, .. }) => match about.shape.read(value) {
                        Some(Held::Number(number)) => Some(locale.numbers.format(number, decimals)),
                        _ => None,
                    },
                    _ => None,
                };
                (subject, text)
            }
            _ => return None,
        };
        text.filter(|_| TABLES.contains(&subject))
    }
}

impl Current {
    /// Ayar ekranının bölümleri. Ayar, adının ilk noktaya kadarki bölümüne göre yerleşir; değiştirilemeyen
    /// ayar görünmez. Yazıları `tell` verir, bilmediğine `None` der ve o zaman kısa ad görünür.\
    /// The parts of the settings screen. A setting is placed by the part of its name up to the first dot;
    /// one that cannot be changed is not seen. `tell` gives the texts and says `None` for what it does not
    /// know; the short name is seen then.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_settings::{Setting, Settings, Told};
    ///
    /// const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);
    ///
    /// let now = Settings::new(&[&DUE_DAYS]).defaults();
    /// let groups = now.groups(&Locale::ENGLISH, |told| {
    ///     let text = match told {
    ///         Told::Module("invoice") => "Invoice",
    ///         Told::Setting("invoice.due_days") => "Due days",
    ///         _ => return None,
    ///     };
    ///     Some(text.to_owned())
    /// });
    /// assert_eq!(groups[0].title, "Invoice");
    /// assert_eq!(groups[0].settings[0].source, "Default value");
    /// ```
    #[must_use]
    pub fn groups(
        &self,
        locale: &Locale,
        tell: impl Fn(Told<'_>) -> Option<String>,
    ) -> Vec<SettingGroup> {
        let mut all: Vec<(&str, SettingGroup)> = Vec::new();
        for one in self.all.iter().filter(|one| one.is_open(self.tenant)) {
            let module = one
                .about
                .name
                .split_once('.')
                .map_or("", |(module, _)| module);
            let line = one.line(self.tenant, locale, &tell);
            if let Some((_, group)) = all.iter_mut().find(|(name, _)| *name == module) {
                group.settings.push(line);
                continue;
            }
            let title = if module.is_empty() {
                Words::of(locale).general.to_owned()
            } else {
                or_id(&tell, Told::Module(module), module)
            };
            let settings = vec![line];
            all.push((module, SettingGroup { title, settings }));
        }
        all.into_iter().map(|(_, group)| group).collect()
    }

    /// Sistem yöneticisinin bir ayara kurumlar için sınır çizdiği form. Kurumun değerlerinde, tanımsız ayarda
    /// ve yalnız sistemin olan ayarda `None`. Alanların adları `closed`, `least`, `most` ve `open` olur;
    /// başlıklarını [`limit_label`](Self::limit_label) verir.\
    /// The form where the system administrator sets a limit for the tenants on a setting. `None` in the values
    /// of a tenant, for an unknown setting and for one that belongs only to the system. The names of the
    /// fields are `closed`, `least`, `most` and `open`; [`limit_label`](Self::limit_label) gives their
    /// titles.
    #[must_use]
    pub fn limit_form(&self, name: &str, locale: Locale) -> Option<Form> {
        let one = self.limited(name)?;
        let closed = Field::checkbox(CLOSED);
        let mut form = match one.about.shape {
            Shape::Number {
                decimals, min, max, ..
            } => {
                let mut rule = NumberRule::new(decimals);
                if min != i64::MIN {
                    rule = rule.min(min);
                }
                if max != i64::MAX {
                    rule = rule.max(max);
                }
                let ends = [Field::number(LEAST, rule), Field::number(MOST, rule)];
                let form = Form::new(locale, [closed].into_iter().chain(ends));
                form.check(MOST, |values| {
                    let (least, most) = (values.number(LEAST)?, values.number(MOST)?);
                    (least > most).then_some(Code::NotAccepted)
                })
            }
            Shape::Choice { .. } => {
                let open = Field::choices(OPEN, CountRule::new());
                Form::new(locale, [closed, open])
            }
            _ => Form::new(locale, [closed]),
        };
        match &one.bound {
            None => {}
            Some(Bound::Fixed) => form.set(CLOSED, Value::Flag(true)),
            Some(Bound::Range(least, most)) => {
                form.set(LEAST, Value::Number(*least));
                form.set(MOST, Value::Number(*most));
            }
            Some(Bound::Only(open)) => form.set(OPEN, Value::Choices(open.clone())),
        }
        Some(form)
    }

    fn limited(&self, name: &str) -> Option<&One> {
        let open = self
            .all
            .iter()
            .filter(|one| !self.tenant && !one.about.system);
        open.into_iter().find(|one| one.about.name == name)
    }

    /// Sınır formundaki alanın başlığı.\
    /// The title of a field in the limit form.
    #[must_use]
    pub fn limit_label(field: &str, locale: &Locale) -> String {
        let words = Words::of(locale);
        let text = match field {
            CLOSED => words.closed_to_tenants,
            LEAST => words.at_least,
            MOST => words.at_most,
            OPEN => words.open_options,
            _ => "",
        };
        text.to_owned()
    }

    /// Sınır formundaki değerlerden çıkan değişiklik. Hiçbir sınır verilmemişse çizilmiş sınır kalkar. Sınır
    /// çizilemeyen ayarda `None`.\
    /// The change made from the values in the limit form. If no limit is given the one that was set is taken
    /// away. `None` for a setting no limit can be set for.
    #[must_use]
    pub fn limits(&self, name: &str, values: &Values) -> Option<Changes> {
        let one = self.limited(name)?;
        let bound = match one.about.shape {
            _ if values.flag(CLOSED) => Some(Bound::Fixed),
            Shape::Number { min, max, .. } => {
                let (least, most) = (values.number(LEAST), values.number(MOST));
                let given = least.is_some() || most.is_some();
                given.then(|| Bound::Range(least.unwrap_or(min), most.unwrap_or(max)))
            }
            Shape::Choice { options, .. } => {
                let chosen = values.choices(OPEN).unwrap_or_default();
                let open = options
                    .iter()
                    .filter(|one| chosen.iter().any(|other| other == *one));
                let open: Vec<_> = open.map(|&one| one.to_owned()).collect();
                let some = !open.is_empty() && open.len() < options.len();
                some.then_some(Bound::Only(open))
            }
            _ => None,
        };
        let mut changes = Changes::new();
        if bound != one.bound {
            changes.bound(one.about.name, bound);
        }
        Some(changes)
    }

    /// Yalnız bir alanı formda bu değerlere getirir; kaydedilmemiş öteki alanlar olduğu gibi kalır. Kendi
    /// değeri bırakılınca çağrılır.\
    /// Brings only one field of the form to these values; the other fields that are not saved stay as they
    /// are. It is called when the own value is let go of.
    pub fn refresh(&self, form: &mut Form, name: &str) {
        let open = self.all.iter().filter(|one| one.is_open(self.tenant));
        for one in open.filter(|one| one.about.name == name) {
            match one.value() {
                Some(value) => form.set(name, value),
                None => form.clear(name),
            }
        }
    }

    /// Gizli ayarların kutularını boşaltır; kaydedilen parola ekranda kalmaz. Kayıt bittikten sonra
    /// çağrılır.\
    /// Empties the boxes of the secret settings; a saved password does not stay on the screen. It is called
    /// after saving has finished.
    pub fn clear_secrets(&self, form: &mut Form) {
        for one in self.all.iter().filter(|one| one.is_open(self.tenant)) {
            if one.about.shape.is_secret() {
                form.clear(one.about.name);
            }
        }
    }
}
