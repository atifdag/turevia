use turevia_config::Secret;

use crate::setting::{Bound, Held};
use crate::{AnySetting, Kept, Setting};

/// Ayarlarda yapılacak değişiklikler.\
/// The changes to be made to the settings.
///
/// ```
/// use turevia_settings::{Changes, Setting};
///
/// const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);
/// const REMIND: Setting<bool> = Setting::flag("mail.remind", true);
///
/// let changes = Changes::new().set(&DUE_DAYS, 45).reset(&REMIND);
/// # let _ = changes;
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[must_use]
pub struct Changes {
    /// Yeni değer; `None` kendi değerini bırakır.\
    /// The new value; `None` lets go of the own value.
    pub(crate) values: Vec<(&'static str, Option<Held>)>,
    pub(crate) bounds: Vec<(&'static str, Option<Bound>)>,
}

fn replace<T>(all: &mut Vec<(&'static str, T)>, name: &'static str, value: T) {
    all.retain(|(one, _)| *one != name);
    all.push((name, value));
}

impl Changes {
    /// Boş değişiklik.\
    /// An empty change.
    pub const fn new() -> Self {
        Self {
            values: Vec::new(),
            bounds: Vec::new(),
        }
    }

    /// Hiç değişiklik yok mu?\
    /// Is there no change at all?
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.values.is_empty() && self.bounds.is_empty()
    }

    pub(crate) fn put(&mut self, name: &'static str, value: Option<Held>) {
        replace(&mut self.values, name, value);
    }

    pub(crate) fn bound(&mut self, name: &'static str, bound: Option<Bound>) {
        replace(&mut self.bounds, name, bound);
    }

    /// Ayara yeni değer verir.\
    /// Gives a setting a new value.
    pub fn set<T: Kept>(mut self, setting: &Setting<T>, value: impl Into<T>) -> Self {
        self.put(setting.name(), Some(value.into().take()));
        self
    }

    /// Gizli ayarın yeni değeri; boş yazı değeri siler.\
    /// The new value of a secret setting; an empty text deletes the value.
    pub fn secret(mut self, setting: &Setting<Secret>, value: impl Into<String>) -> Self {
        let value = value.into();
        let held = (!value.is_empty()).then(|| Held::Secret(Secret::new(value)));
        self.put(setting.name(), held);
        self
    }

    /// Kendi değerini bırakır: kurum sistemin değerine, sistem koddaki varsayılana döner.\
    /// Lets go of the own value: a tenant goes back to the value of the system, the system to the default
    /// in the code.
    pub fn reset(mut self, setting: &dyn AnySetting) -> Self {
        self.put(setting.about().name, None);
        self
    }

    /// Kurumların verebileceği en küçük ve en büyük değer. Yalnız sistem çizer.\
    /// The smallest and the largest value tenants can give. Only the system sets it.
    pub fn limit(mut self, setting: &Setting<i64>, least: i64, most: i64) -> Self {
        replace(
            &mut self.bounds,
            setting.name(),
            Some(Bound::Range(least, most)),
        );
        self
    }

    /// Kurumların seçebileceği seçenekler. Yalnız sistem çizer.\
    /// The options tenants can choose. Only the system sets it.
    pub fn only(mut self, setting: &Setting<String>, options: &[&str]) -> Self {
        let open = options.iter().map(|&one| one.to_owned()).collect();
        replace(&mut self.bounds, setting.name(), Some(Bound::Only(open)));
        self
    }

    /// Ayarı kurumlara kapatır; hepsinde sistemin değeri geçer.\
    /// Closes the setting to the tenants; the value of the system is used in all of them.
    pub fn fix(mut self, setting: &dyn AnySetting) -> Self {
        replace(&mut self.bounds, setting.about().name, Some(Bound::Fixed));
        self
    }

    /// Sistemin çizdiği sınırı kaldırır; koddaki sınır kalır.\
    /// Takes away the limit the system set; the one in the code stays.
    pub fn free(mut self, setting: &dyn AnySetting) -> Self {
        replace(&mut self.bounds, setting.about().name, None);
        self
    }
}
