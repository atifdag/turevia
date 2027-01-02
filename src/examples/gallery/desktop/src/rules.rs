//! Kurumun ayarları ve bir ayara kurumlar için sınır çizilen pencere.
//! The settings of the organization and the window where a limit is set for the tenants on a setting.

use gallery_common::{
    Changes, Current, GalleryTexts, limit_fields, limit_label, limit_options, rule_groups,
    rule_title, rules,
};
use iced::{Element, Task};
use turevia::desktop::{Button, Dialog, FormAnswer, FormEvent, FormView, SettingsView, Ui};
use turevia::form::Form;
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::theme::ButtonKind;

pub struct OrgRules {
    now: Current,
    form: Form,
    /// Sınırı çizilen ayar ve penceresinin formu.
    /// The setting whose limit is set and the form of its window.
    limit: Option<(&'static str, Form)>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Form(FormEvent),
    Back(&'static str),
    Limit(&'static str),
    LimitForm(FormEvent),
    Leave,
}

impl OrgRules {
    pub fn new(locale: &Locale) -> Self {
        let now = rules().defaults();
        Self {
            form: now.form(*locale),
            now,
            limit: None,
        }
    }

    pub fn change_locale(&mut self, locale: &Locale) {
        self.form.change_locale(*locale);
        if let Some((_, form)) = &mut self.limit {
            form.change_locale(*locale);
        }
    }

    /// Değişikliği uygular; formdaki kurallar geçersiz değeri buraya ulaştırmaz.
    /// Applies the change; the rules in the form do not let a wrong value come here.
    fn change(&mut self, changes: &Changes) {
        if let Ok(next) = self.now.change(changes) {
            self.now = next;
        }
    }

    /// Yaptığı işi ve kaydedildiyse gösterilecek bildirimi verir.
    /// Gives the work to do and the notice to show if something was saved.
    pub fn update(&mut self, event: Event, locale: &Locale) -> (Task<Event>, Option<&'static str>) {
        let saved = Some(GalleryTexts::of(locale).notice_saved);
        match event {
            Event::Form(event) => {
                let (answer, task) = event.apply(&mut self.form);
                if let Some(FormAnswer::Save(values)) = answer {
                    self.change(&self.now.changes(&values));
                    self.form.finish(true);
                    self.now.clear_secrets(&mut self.form);
                    return (task, saved);
                }
                return (task, None);
            }
            Event::Back(name) => {
                if let Some(changes) = rules().reset(name) {
                    self.change(&changes);
                    self.now.refresh(&mut self.form, name);
                }
            }
            Event::Limit(name) => {
                self.limit = self.now.limit_form(name, *locale).map(|form| (name, form));
            }
            Event::LimitForm(event) => {
                let Some((name, form)) = &mut self.limit else {
                    return (Task::none(), None);
                };
                let (answer, task) = event.apply(form);
                if let Some(FormAnswer::Save(values)) = answer {
                    if let Some(changes) = self.now.limits(name, &values) {
                        self.change(&changes);
                    }
                    self.limit = None;
                    return (task, saved);
                }
                return (task, None);
            }
            Event::Leave => self.limit = None,
        }
        (Task::none(), None)
    }

    pub fn view(&self, ui: &Ui) -> Element<'_, Event> {
        let form = FormView::new(ui, &self.form, "rules", Event::Form);
        SettingsView::new(ui, form, &rule_groups(&self.now, &ui.locale))
            .on_back(Event::Back)
            .on_limit(Event::Limit)
            .into()
    }

    /// Sınır penceresi.
    /// The limit window.
    pub fn dialog<'a, Message: Clone + 'a>(
        &'a self,
        ui: &Ui,
        send: fn(Event) -> Message,
    ) -> Option<Dialog<'a, Message>> {
        let (name, form) = self.limit.as_ref()?;
        let words = Words::of(&ui.locale);
        let view = FormView::new(ui, form, "limit", move |event| {
            send(Event::LimitForm(event))
        });
        let fields = limit_fields(form).into_iter().map(|field| {
            let field = view.field(field, limit_label(field, &ui.locale));
            field.options(limit_options()).marked(false)
        });
        let fields = fields.collect::<Vec<_>>();
        let cancel = Button::new(ui, words.cancel).kind(ButtonKind::Quiet);
        let cancel = cancel.on_press(send(Event::Leave));
        let actions = ui.actions(vec![cancel.into(), view.submit(words.save)]);
        let body = ui.column(vec![view.fields(fields).into(), actions]);
        let title = format!("{}: {}", words.tenant_limit, rule_title(name, &ui.locale));
        Some(Dialog::new(ui, title, body, send(Event::Leave)))
    }
}
