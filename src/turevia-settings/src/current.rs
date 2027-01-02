use serde_json::{Value as Json, json};
#[cfg(feature = "database")]
use turevia_form::Values;
use turevia_form::{Field, Form, Value};
use turevia_locale::Locale;
use turevia_validation::{NumberRule, TextRule};

#[cfg(feature = "database")]
use crate::Changes;
use crate::setting::{About, Bound, Held, Shape, bounds};
use crate::{AnySetting, Kept, Setting, Settings};

/// Değerin nereden geldiği.\
/// Where a value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Koddaki varsayılan.\
    /// The default in the code.
    Default,
    /// Sistemin değeri.\
    /// The value of the system.
    System,
    /// Kurumun kendi değeri.\
    /// The tenant's own value.
    Tenant,
}

impl Source {
    const fn id(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::System => "system",
            Self::Tenant => "tenant",
        }
    }
}

/// Ayarların bir andaki değerleri. [`Settings`] verir; okunduktan sonra değişmez.\
/// The values of the settings at one moment. [`Settings`] gives it; it does not change after it was read.
#[derive(Debug, Clone)]
pub struct Current {
    pub(crate) all: Vec<One>,
    /// Bir kurumun değerleri mi, sistemin mi?\
    /// Are these the values of a tenant or of the system?
    pub(crate) tenant: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct One {
    pub(crate) about: About,
    pub(crate) held: Held,
    pub(crate) source: Source,
    pub(crate) bound: Option<Bound>,
}

impl One {
    /// Değeri bulur: kurumun değeri, yoksa sistemin değeri, o da yoksa koddaki varsayılan. Sınırın dışında
    /// kalmış değer atlanır.\
    /// Finds the value: the one of the tenant, otherwise the one of the system, otherwise the default in
    /// the code. A value left outside the limit is skipped.
    pub(crate) fn find(
        about: About,
        system: Option<&str>,
        bound: Option<Bound>,
        tenant: Option<&str>,
    ) -> Self {
        let fits = |text: &str, bound| {
            let held = about.shape.read(text)?;
            about.shape.check(&held, bound).ok()?;
            Some(held)
        };
        let closed = about.system || bound == Some(Bound::Fixed);
        let own = tenant.filter(|_| !closed);
        let own = own.and_then(|text| Some((fits(text, bound.as_ref())?, Source::Tenant)));
        let shared = || Some((fits(system?, None)?, Source::System));
        let (held, source) = own
            .or_else(shared)
            .unwrap_or_else(|| (about.shape.default(), Source::Default));
        Self {
            about,
            held,
            source,
            bound,
        }
    }

    fn is_open(&self, tenant: bool) -> bool {
        !tenant || !(self.about.system || self.bound == Some(Bound::Fixed))
    }

    fn options(&self, tenant: bool) -> Vec<&'static str> {
        let Shape::Choice { options, .. } = self.about.shape else {
            return Vec::new();
        };
        let open = |one: &&&str| match &self.bound {
            Some(Bound::Only(open)) if tenant => open.iter().any(|other| other == **one),
            _ => true,
        };
        options.iter().filter(open).copied().collect()
    }

    fn field(&self, tenant: bool) -> Field {
        let name = self.about.name;
        match self.about.shape {
            Shape::Flag(_) => Field::checkbox(name),
            Shape::Number {
                decimals, min, max, ..
            } => {
                let bound = self.bound.as_ref().filter(|_| tenant);
                let (least, most) = bounds((min, max), bound);
                let rule = NumberRule::new(decimals);
                let rule = if least == i64::MIN {
                    rule
                } else {
                    rule.min(least)
                };
                let rule = if most == i64::MAX {
                    rule
                } else {
                    rule.max(most)
                };
                Field::number(name, rule).required()
            }
            Shape::Text { most, .. } => Field::text_with(name, TextRule::new().max(most.into())),
            Shape::Choice { .. } => Field::choice(name).required(),
        }
    }

    fn value(&self) -> Option<Value> {
        Some(match (&self.held, self.about.shape) {
            (Held::Flag(flag), _) => Value::Flag(*flag),
            (Held::Number(number), _) => Value::Number(*number),
            (Held::Text(text), Shape::Choice { .. }) => Value::Choice(text.clone()),
            (Held::Text(text), _) if text.is_empty() => return None,
            (Held::Text(text), _) => Value::Text(text.clone()),
        })
    }
}

impl Current {
    fn one(&self, name: &str) -> &One {
        let one = self.all.iter().find(|one| one.about.name == name);
        one.unwrap_or_else(|| panic!("{name} ayarı listede tanımlı değil"))
    }

    /// Ayarın değeri.\
    /// The value of a setting.
    ///
    /// # Panics
    ///
    /// Ayar [`Settings`] listesinde yoksa durur; kodun hatasıdır.\
    /// Stops if the setting is not in the [`Settings`] list; it is an error of the code.
    #[must_use]
    pub fn get<T: Kept>(&self, setting: &Setting<T>) -> T {
        let held = T::give(&self.one(setting.name()).held);
        held.unwrap_or_else(|| panic!("{} ayarı listede başka türde", setting.name()))
    }

    /// Değerin nereden geldiği; ekranda “sistemin değeri” demek için kullanılır.\
    /// Where the value comes from; it is used for saying “value of the system” on the screen.
    ///
    /// # Panics
    ///
    /// [`get`](Self::get) gibi.\
    /// Like [`get`](Self::get).
    #[must_use]
    pub fn source(&self, setting: &dyn AnySetting) -> Source {
        self.one(setting.about().name).source
    }

    /// Seçilebilecek seçenekler; sistem bazılarını kapattıysa yalnız kalanlar.\
    /// The options that can be chosen; only the remaining ones if the system closed some of them.
    ///
    /// # Panics
    ///
    /// [`get`](Self::get) gibi.\
    /// Like [`get`](Self::get).
    #[must_use]
    pub fn options(&self, setting: &Setting<String>) -> Vec<&'static str> {
        self.one(setting.name()).options(self.tenant)
    }

    /// Ayarların formu: alanlar, sınırlar ve şimdiki değerler tanımdan gelir. Değiştirilemeyen ayar formda
    /// bulunmaz. Alanların başlıklarını uygulama, ayarın adına göre verir.\
    /// The form of the settings: the fields, the limits and the present values come from the definitions. A
    /// setting that cannot be changed is not in the form. The app gives the titles of the fields by the name
    /// of the setting.
    #[must_use]
    pub fn form(&self, locale: Locale) -> Form {
        let open = || self.all.iter().filter(|one| one.is_open(self.tenant));
        let mut form = Form::new(locale, open().map(|one| one.field(self.tenant)));
        for one in open() {
            if let Some(value) = one.value() {
                form.set(one.about.name, value);
            }
        }
        form
    }

    /// Ekrana gönderilecek yazı; [`Settings::current`] geri okur.\
    /// The text to send to the screen; [`Settings::current`] reads it back.
    #[must_use]
    pub fn write(&self) -> String {
        let one = |one: &One| {
            json!({
                "name": one.about.name,
                "value": one.about.shape.write(&one.held),
                "source": one.source.id(),
                "limit": one.bound.as_ref().map(Bound::text),
            })
        };
        let all: Vec<_> = self.all.iter().map(one).collect();
        json!({ "tenant": self.tenant, "settings": all }).to_string()
    }
}

#[cfg(feature = "database")]
impl Current {
    /// Formdaki değerlerden yalnız değişenler. Değişmeyen ayar yazılmaz; sistemin değeri sonradan
    /// değişirse kurumda da değişir.\
    /// Only those of the values in the form that changed. A setting that did not change is not written; if
    /// the value of the system changes later it changes in the tenant too.
    pub fn changes(&self, values: &Values) -> Changes {
        let mut changes = Changes::new();
        for one in self.all.iter().filter(|one| one.is_open(self.tenant)) {
            let name = one.about.name;
            if values.iter().all(|(other, _)| other != name) {
                continue;
            }
            let held = match values.get(name) {
                Some(Value::Flag(flag)) => Held::Flag(*flag),
                Some(Value::Number(number)) => Held::Number(*number),
                Some(Value::Text(text) | Value::Choice(text)) => Held::Text(text.clone()),
                None if matches!(one.about.shape, Shape::Flag(_)) => Held::Flag(false),
                None if matches!(one.about.shape, Shape::Text { .. }) => Held::Text(String::new()),
                _ => continue,
            };
            if held != one.held {
                changes.put(name, Some(held));
            }
        }
        changes
    }
}

impl Settings {
    /// Sunucunun [`Current::write`] ile gönderdiği değerler; yazı bozuksa `None`.\
    /// The values the server sent with [`Current::write`]; `None` if the text is broken.
    #[must_use]
    pub fn current(&self, text: &str) -> Option<Current> {
        let sent: Json = serde_json::from_str(text).ok()?;
        let tenant = sent.get("tenant")?.as_bool()?;
        let sent = sent.get("settings")?.as_array()?;
        let mut all = Vec::new();
        for about in self.abouts() {
            let named = |one: &&Json| one.get("name").and_then(Json::as_str) == Some(about.name);
            // Ekran sunucudan yeniyse sunucunun bilmediği ayar varsayılanında kalır.
            // If the screen is newer than the server, a setting the server does not know stays at its
            // default.
            let Some(one) = sent.iter().find(named) else {
                all.push(One::find(about, None, None, None));
                continue;
            };
            let text = |name: &str| one.get(name).and_then(Json::as_str);
            let held = about.shape.read(text("value")?)?;
            let source = match text("source")? {
                "tenant" => Source::Tenant,
                "system" => Source::System,
                _ => Source::Default,
            };
            all.push(One {
                about,
                held,
                source,
                bound: text("limit").map(Bound::read),
            });
        }
        Some(Current { all, tenant })
    }
}
