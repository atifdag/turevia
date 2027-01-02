use serde_json::{Value as Json, json};
use turevia_config::Secret;
use turevia_form::{Field, Form, Value, Values};
use turevia_locale::Locale;
use turevia_validation::{Code, Error, NumberRule, TextRule};

use crate::setting::{About, Bound, Held, Shape, bounds};
use crate::{AnySetting, Changes, Kept, Setting, Settings};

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

/// Ayarların bir andaki değerleri. [`Settings`] verir; okunduktan sonra değişmez.\
/// The values of the settings at one moment. [`Settings`] gives it; it does not change after it was read.
#[derive(Debug, Clone)]
pub struct Current {
    pub(crate) all: Vec<One>,
    /// Bir kurumun değerleri mi, sistemin mi?\
    /// Are these the values of a tenant or of the system?
    pub(crate) tenant: bool,
}

/// Bir ayar ve katmanlardaki değerleri. Sınırın dışında kalmış değer katmanda durmaz.\
/// A setting and its values in the layers. A value left outside the limit is not in its layer.
#[derive(Debug, Clone)]
pub(crate) struct One {
    pub(crate) about: About,
    pub(crate) system: Option<Held>,
    pub(crate) tenant: Option<Held>,
    pub(crate) bound: Option<Bound>,
}

impl One {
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
        let tenant = tenant.filter(|_| !closed);
        Self {
            about,
            system: system.and_then(|text| fits(text, None)),
            tenant: tenant.and_then(|text| fits(text, bound.as_ref())),
            bound,
        }
    }

    /// Kurumun değeri, yoksa sistemin değeri, o da yoksa koddaki varsayılan.\
    /// The value of the tenant, otherwise the one of the system, otherwise the default in the code.
    pub(crate) fn held(&self) -> Held {
        let found = self.tenant.as_ref().or(self.system.as_ref());
        found.cloned().unwrap_or_else(|| self.about.shape.default())
    }

    pub(crate) const fn source(&self) -> Source {
        match (&self.tenant, &self.system) {
            (Some(_), _) => Source::Tenant,
            (None, Some(_)) => Source::System,
            (None, None) => Source::Default,
        }
    }

    pub(crate) fn is_open(&self, tenant: bool) -> bool {
        !tenant || !(self.about.system || self.bound == Some(Bound::Fixed))
    }

    pub(crate) fn options(&self, tenant: bool) -> Vec<&'static str> {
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
            Shape::Secret { most } => Field::password(name, TextRule::new().max(most.into())),
        }
    }

    pub(crate) fn value(&self) -> Option<Value> {
        Some(match (self.held(), self.about.shape) {
            (Held::Flag(flag), _) => Value::Flag(flag),
            (Held::Number(number), _) => Value::Number(number),
            (Held::Text(text), Shape::Choice { .. }) => Value::Choice(text),
            (Held::Text(text), _) if text.is_empty() => return None,
            (Held::Text(text), _) => Value::Text(text),
            // Gizli ayarın alanı hep boş açılır.
            // The field of a secret setting always opens empty.
            (Held::Secret(_), _) => return None,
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
        let held = T::give(&self.one(setting.name()).held());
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
        self.one(setting.about().name).source()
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
            let text = |held: &Option<Held>| held.as_ref().map(|held| one.about.shape.write(held));
            json!({
                "name": one.about.name,
                "system": text(&one.system),
                "tenant": text(&one.tenant),
                "limit": one.bound.as_ref().map(Bound::text),
            })
        };
        let all: Vec<_> = self.all.iter().map(one).collect();
        json!({ "tenant": self.tenant, "settings": all }).to_string()
    }
}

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
                // Boş bırakılan gizli alan, değeri değiştirmez.
                // A secret field left empty does not change the value.
                Some(Value::Text(text)) if one.about.shape.is_secret() => {
                    if !text.is_empty() {
                        changes.put(name, Some(Held::Secret(Secret::new(text.clone()))));
                    }
                    continue;
                }
                Some(Value::Text(text) | Value::Choice(text)) => Held::Text(text.clone()),
                None if matches!(one.about.shape, Shape::Flag(_)) => Held::Flag(false),
                None if matches!(one.about.shape, Shape::Text { .. }) => Held::Text(String::new()),
                _ => continue,
            };
            if held != one.held() {
                changes.put(name, Some(held));
            }
        }
        changes
    }

    /// Değişikliği uygulanmış değerler. Ekran, sunucunun yanıtını beklemeden yeni değeri bununla gösterir;
    /// veritabanı olmayan uygulama da değerlerini [`write`](Self::write) yazısıyla bir dosyada tutup
    /// bununla değiştirir.\
    /// The values with the changes made. The screen shows the new value with this without waiting for the
    /// answer of the server; an app without a database keeps its values in a file as the text of
    /// [`write`](Self::write) and changes them with this.
    ///
    /// # Errors
    ///
    /// Ayar değiştirilemiyorsa veya değer sınırın dışındaysa; ayarın adı ve hatası.\
    /// If the setting cannot be changed or the value is outside the limit; the name of the setting and the
    /// error.
    ///
    /// ```
    /// use turevia_settings::{Changes, Setting, Settings, Source};
    ///
    /// const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);
    ///
    /// let now = Settings::new(&[&DUE_DAYS]).defaults();
    /// let next = now.change(&Changes::new().set(&DUE_DAYS, 45)).unwrap();
    /// assert_eq!((next.get(&DUE_DAYS), next.source(&DUE_DAYS)), (45, Source::System));
    /// assert!(now.change(&Changes::new().set(&DUE_DAYS, 400)).is_err());
    /// ```
    pub fn change(&self, changes: &Changes) -> Result<Self, (&'static str, Error)> {
        let mut next = self.clone();
        let refused = |name: &&'static str| (*name, Error::new(Code::NotAccepted));
        for (name, held) in &changes.values {
            let one = next.all.iter_mut().find(|one| one.about.name == *name);
            let one = one.filter(|one| one.is_open(self.tenant));
            let one = one.ok_or(refused(name))?;
            let layer = if self.tenant {
                &mut one.tenant
            } else {
                &mut one.system
            };
            *layer = match held {
                Some(Held::Secret(_)) => Some(Held::Secret(Secret::new(""))),
                held => held.clone(),
            };
            if let Some(held) = held {
                let check = one.about.shape.check(held, None);
                check.map_err(|error| (*name, error))?;
            }
        }
        for (name, bound) in &changes.bounds {
            let one = next.all.iter_mut().find(|one| one.about.name == *name);
            let one = one.filter(|_| !self.tenant).ok_or(refused(name))?;
            one.bound.clone_from(bound);
        }
        // Değer de sınır da değişmiş olabilir; son hâlleri birbirine uymalıdır.
        // Both the value and the limit may have changed; they must fit each other as they are in the end.
        let bounded = changes.bounds.iter().map(|(name, _)| *name);
        for name in changes.values.iter().map(|(name, _)| *name).chain(bounded) {
            let one = next.one(name);
            let check = one.about.shape.check(&one.held(), one.bound.as_ref());
            check.map_err(|error| (name, error))?;
        }
        Ok(next)
    }
}

impl Settings {
    /// Hiçbir değeri verilmemiş sistem: bütün ayarlar koddaki varsayılanındadır.\
    /// A system with no values given: every setting is at its default in the code.
    #[must_use]
    pub fn defaults(&self) -> Current {
        let one = |about| One::find(about, None, None, None);
        Current {
            all: self.abouts().map(one).collect(),
            tenant: false,
        }
    }

    /// Adı verilen ayarın kendi değerini bırakan değişiklik; “sistemin değerine dön” düğmesinin isteği
    /// sunucuda bununla okunur. Böyle bir ayar yoksa `None`.\
    /// The change that lets go of the own value of the named setting; the request of the “go back to the
    /// system value” button is read with this on the server. `None` if there is no such setting.
    #[must_use]
    pub fn reset(&self, name: &str) -> Option<Changes> {
        let about = self.abouts().find(|about| about.name == name)?;
        let mut changes = Changes::new();
        changes.put(about.name, None);
        Some(changes)
    }

    /// Sunucunun [`Current::write`] ile gönderdiği değerler; yazı bozuksa `None`.\
    /// The values the server sent with [`Current::write`]; `None` if the text is broken.
    #[must_use]
    pub fn current(&self, text: &str) -> Option<Current> {
        let sent: Json = serde_json::from_str(text).ok()?;
        let tenant = sent.get("tenant")?.as_bool()?;
        let sent = sent.get("settings")?.as_array()?;
        let one = |about: About| {
            // Ekran sunucudan yeniyse sunucunun bilmediği ayar varsayılanında kalır.
            // If the screen is newer than the server, a setting the server does not know stays at its
            // default.
            let named = |one: &&Json| one.get("name").and_then(Json::as_str) == Some(about.name);
            let one = sent.iter().find(named);
            let text = |name: &str| one?.get(name)?.as_str();
            let bound = text("limit").map(Bound::read);
            One::find(about, text("system"), bound, text("tenant"))
        };
        let all = self.abouts().map(one).collect();
        Some(Current { all, tenant })
    }
}
