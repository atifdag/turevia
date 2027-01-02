//! Bütün alan türlerini gösteren form.
//! The form that shows every kind of field.

use std::thread;
use std::time::Duration;

use gallery_common::{
    GalleryTexts, STEPS, explain, field_help, field_label, field_options, sample_form, summary,
};
use iced::futures::channel::oneshot;
use iced::{Element, Task};
use turevia::desktop::{FormAnswer, FormEvent, FormView, Ui};
use turevia::form::{FileState, Form, Values, Widget};
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::shell::Store;
use turevia::theme::size;

/// Üç adımlı form. Kaydetme ve dosya gönderme taklittir.
/// A form of three steps. Saving and sending files are imitated.
pub struct Sample {
    form: Form,
    sent: Option<Values>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Form(FormEvent),
    File(u64, FileState),
    Saved(Values),
}

impl Sample {
    pub fn new(locale: Locale) -> Self {
        Self {
            form: sample_form(locale),
            sent: None,
        }
    }

    /// Yarım kalan formu saklama yerinden sunar.
    /// Offers the unfinished form from the store.
    pub fn open(&mut self, store: &dyn Store) {
        self.form.offer_draft(store.read_draft("job").as_deref());
    }

    /// Formun son hâlini saklar; kaydedilen formun taslağı silinir.
    /// Keeps the last state of the form; the draft of a saved form is deleted.
    pub fn keep(&self, store: &dyn Store) {
        store.write_draft("job", self.form.draft().as_deref());
    }

    pub fn change_locale(&mut self, locale: Locale) {
        self.form.change_locale(locale);
    }

    pub fn update(&mut self, event: Event) -> Task<Event> {
        match event {
            Event::Form(event) => {
                let (answer, task) = event.apply(&mut self.form);
                let own = match answer {
                    Some(FormAnswer::Save(values)) => wait(Event::Saved(values)),
                    // İlk deneme yarıda kesilir; yeniden deneme düğmesi böyle görünür.
                    // The first try stops halfway; this is how the retry button can be seen.
                    Some(FormAnswer::Added(files)) => {
                        let files = files.into_iter();
                        Task::batch(files.map(|(id, _)| self.imitate(id, FileState::Failed)))
                    }
                    Some(FormAnswer::Retry(id)) => self.imitate(id, FileState::Done),
                    _ => Task::none(),
                };
                return Task::batch([task, own]);
            }
            Event::File(id, state) => self.form.set_file("papers", id, state),
            Event::Saved(values) => {
                self.form.finish(true);
                self.sent = Some(values);
            }
        }
        Task::none()
    }

    fn imitate(&mut self, id: u64, end: FileState) -> Task<Event> {
        self.form.set_file("papers", id, FileState::Sending(40));
        wait(Event::File(id, end))
    }

    pub fn view(&self, ui: &Ui) -> Element<'_, Event> {
        let locale = ui.locale;
        let (texts, words) = (GalleryTexts::of(&locale), Words::of(&locale));
        let view = FormView::new(ui, &self.form, "job", Event::Form)
            .explain(move |error| explain(error, &locale));
        let steps = [texts.step_person, texts.step_work, texts.step_send];
        let fields = STEPS[self.form.step()].iter().map(|&name| {
            let mut field = view
                .field(name, field_label(name, &locale))
                .options(field_options(name, &locale))
                .widget(widget(name));
            if let Some(help) = field_help(name, &locale) {
                field = field.help(help);
            }
            if name == "level" {
                field = field.unit("%");
            }
            field
        });
        let mut buttons: Vec<_> = view.back().into_iter().collect();
        buttons.push(view.submit(words.save));
        let mut parts = vec![
            ui.strong_text(texts.form).into(),
            view.steps(&steps.map(str::to_owned)),
            view.fields(fields).into(),
            ui.row(buttons).into(),
        ];
        if let Some(draft) = view.draft() {
            parts.insert(1, draft);
        }
        if let Some(values) = &self.sent {
            parts.push(ui.muted(texts.saved).into());
            parts.push(ui.separator());
            parts.push(ui.strong_text(texts.summary).into());
            parts.push(ui.details(summary(values, &locale)));
        }
        ui.card(ui.column(parts).spacing(size::GAP * 2.0))
    }
}

fn widget(name: &str) -> Widget {
    match name {
        "contact" => Widget::Radios,
        "city" | "languages" => Widget::Search,
        "teams" => Widget::Transfer,
        "news" => Widget::Switch,
        _ => Widget::Auto,
    }
}

/// Sunucunun yanıtını taklit eder.
/// Imitates the answer of a server.
pub fn wait<T: Send + 'static>(event: T) -> Task<T> {
    let (send, receive) = oneshot::channel();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(800));
        let _ = send.send(event);
    });
    Task::future(async { receive.await.expect("bekleyen yanıt") })
}

#[cfg(test)]
impl Sample {
    /// Verilen adımda, zorunlu alanların hatası görünen ve kutuları dolu form.
    /// The form at the given step, with filled boxes and the errors of the required fields.
    pub fn at(locale: Locale, step: usize) -> Self {
        let mut sample = Self::new(locale);
        let form = &mut sample.form;
        for (name, text) in [
            ("name", "Ada Yılmaz"),
            ("email", "ada@"),
            ("password", "gizli-parola"),
            ("again", "gizli-parola"),
            ("wage", "1234"),
            ("color", "#1A2B3C"),
        ] {
            form.write(name, text);
            if step == 0 {
                form.leave(name);
            }
        }
        if step == 0 {
            form.leave("city");
            return sample;
        }
        form.write("email", "ada@example.com");
        form.choose("city", Some("Ankara"));
        form.toggle("days", "mon");
        form.toggle("days", "fri");
        form.choose_all("languages", ["tr", "en"]);
        form.choose_all("teams", ["sales"]);
        form.slide("level", 60);
        let sent = form.add_file("papers", "rapor.pdf", 204_800);
        form.set_file("papers", sent.expect("dosya"), FileState::Sending(40));
        let failed = form.add_file("papers", "ek.pdf", 1_048_576);
        form.set_file("papers", failed.expect("dosya"), FileState::Failed);
        for _ in 0..step {
            form.next_step().expect("dolu adım");
        }
        sample
    }
}
