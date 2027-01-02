//! Değişiklik izi ve kurumun ayarları.
//! The record of changes and the settings of the organization.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use gallery_common::{
    Changes, Current, history, history_heading, history_options, history_server, history_table,
    limit_fields, limit_label, limit_options, rule_groups, rule_title, rules,
};
use turevia_data::{Query, Remote};
use turevia_mobile::{Language, PhoneForm, PhoneTable, SettingPart, setting_parts};

use crate::{SampleField, sample_field};

/// Kimin neyi değiştirdiği. Sunucunun yerine, kısa süre bekleyip yanıt veren bir işlev geçer.
/// Who changed what. A function that waits a little and answers stands in for the server.
#[must_use]
#[uniffi::export]
pub fn change_history(language: &Language) -> Arc<PhoneTable> {
    let locale = language.locale();
    let fetch = move |query: Query| {
        thread::sleep(Duration::from_millis(300));
        Ok(history_server(&query, &locale))
    };
    let table = PhoneTable::new(history_table(), locale, history_heading)
        .options(history_options)
        .moments(|rows, locale| history().moments(rows, locale))
        .from_server(Remote::growing(), fetch);
    Arc::new(table)
}

/// Kurumun ayarları. Gerçek uygulamada değerler sunucuda durur; burada bellekte kalır.
/// The settings of the organization. In a real app the values are on the server; here they stay in memory.
#[derive(Debug, uniffi::Object)]
pub struct OrgRules {
    now: Mutex<Current>,
}

impl OrgRules {
    fn now(&self) -> MutexGuard<'_, Current> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Değişikliği uygular; formdaki kurallar geçersiz değeri buraya ulaştırmaz.
    /// Applies the change; the rules in the form do not let a wrong value come here.
    fn change(&self, changes: &Changes) {
        let mut now = self.now();
        if let Ok(next) = now.change(changes) {
            *now = next;
        }
    }
}

#[uniffi::export]
impl OrgRules {
    /// Varsayılan değerlerle başlar.
    /// Starts with the default values.
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        let now = Mutex::new(rules().defaults());
        Arc::new(Self { now })
    }

    /// Ayarların formu.
    /// The form of the settings.
    pub fn form(&self, language: &Language) -> Arc<PhoneForm> {
        Arc::new(PhoneForm::new(self.now().form(language.locale())))
    }

    /// Ekranın bölümleri.
    /// The parts of the screen.
    pub fn parts(&self, language: &Language) -> Vec<SettingPart> {
        setting_parts(rule_groups(&self.now(), &language.locale()))
    }

    /// Formdaki değerleri kaydeder.
    /// Saves the values in the form.
    pub fn save(&self, form: &PhoneForm) {
        let changes = self.now().changes(&form.with(|form| form.values()));
        self.change(&changes);
        form.with(|form| self.now().clear_secrets(form));
    }

    /// Ayarın kendi değerini bırakır ve formdaki kutusunu yeniler.
    /// Lets go of the own value of the setting and refreshes its box in the form.
    pub fn back(&self, form: &PhoneForm, name: &str) {
        if let Some(changes) = rules().reset(name) {
            self.change(&changes);
            form.with(|form| self.now().refresh(form, name));
        }
    }

    /// Ayara kurumlar için sınır çizilen form.
    /// The form where a limit is set for the tenants on the setting.
    pub fn limit_form(&self, language: &Language, name: &str) -> Option<Arc<PhoneForm>> {
        let form = self.now().limit_form(name, language.locale())?;
        Some(Arc::new(PhoneForm::new(form)))
    }

    /// Sınır formunun alanları.
    /// The fields of the limit form.
    pub fn limit_fields(&self, language: &Language, name: &str) -> Vec<SampleField> {
        let locale = language.locale();
        let Some(form) = self.now().limit_form(name, locale) else {
            return Vec::new();
        };
        let fields = limit_fields(&form).into_iter();
        fields
            .map(|field| sample_field(field, &limit_label(field, &locale), None, limit_options()))
            .collect()
    }

    /// Ayarın başlığı.
    /// The title of the setting.
    pub fn title(&self, language: &Language, name: &str) -> String {
        rule_title(name, &language.locale()).to_owned()
    }

    /// Formdaki sınırı kaydeder.
    /// Saves the limit in the form.
    pub fn limit(&self, form: &PhoneForm, name: &str) {
        let values = form.with(|form| form.values());
        let changes = self.now().limits(name, &values);
        if let Some(changes) = changes {
            self.change(&changes);
        }
    }
}
