//! Uygulamanın dışındaki ekranlar: giriş ve açılış. Sunucu taklittir.
//! The screens outside the app: signing in and starting. The server is imitated.

use gallery_common::GalleryTexts;
use iced::{Element, Task};
use turevia::desktop::{Button, FormAnswer, FormEvent, SignIn, SignInForm, SplashScreen, Ui};
use turevia::form::Form;
use turevia::locale::Locale;
use turevia::theme::Icon;

use crate::sample::wait;

pub struct Outside {
    form: Form,
    error: bool,
    /// Açılışta hazırlık olmadı mı?
    /// Did getting ready fail at the start?
    failed: bool,
}

#[derive(Debug, Clone)]
pub enum Event {
    Form(FormEvent),
    Answered(bool),
    Company,
    Failed,
    Retry,
}

impl Outside {
    pub fn new(locale: Locale) -> Self {
        Self {
            form: SignIn::form(locale),
            error: false,
            failed: false,
        }
    }

    pub fn change_locale(&mut self, locale: Locale) {
        self.form.change_locale(locale);
    }

    /// Açılış ekranını baştan başlatır.
    /// Starts the splash screen from the beginning.
    pub fn start(&mut self) -> Task<Event> {
        self.failed = false;
        wait(Event::Failed)
    }

    /// Uygulamaya girildiyse `true` verir.
    /// Gives `true` if the app was entered.
    pub fn update(&mut self, event: Event) -> (bool, Task<Event>) {
        match event {
            Event::Form(event) => {
                let (answer, work) = event.apply(&mut self.form);
                if let Some(FormAnswer::Save(values)) = answer {
                    self.error = false;
                    let own = SignIn::read(&values);
                    return (false, wait(Event::Answered(own.password != "yanlış")));
                }
                return (false, work);
            }
            Event::Answered(right) => {
                self.form.finish(right);
                self.error = !right;
                return (right, Task::none());
            }
            Event::Failed => self.failed = true,
            Event::Company | Event::Retry => return (true, Task::none()),
        }
        (false, Task::none())
    }

    pub fn sign_in(&self, ui: &Ui) -> Element<'_, Event> {
        let texts = GalleryTexts::of(&ui.locale);
        let company = Button::new(ui, texts.company_account).icon(Icon::User);
        let error = self.error.then(|| texts.sign_in_failed.to_owned());
        SignInForm::new(ui, &self.form, Event::Form)
            .error(error)
            .other(company.on_press(Event::Company))
            .into()
    }

    pub fn splash<'a>(&self, ui: &Ui, logo: Element<'a, Event>) -> Element<'a, Event> {
        let texts = GalleryTexts::of(&ui.locale);
        let screen = SplashScreen::new(ui, texts.title).logo(logo);
        let screen = screen.note(env!("CARGO_PKG_VERSION"));
        if self.failed {
            screen.failed(texts.splash_failed, Event::Retry).into()
        } else {
            screen.into()
        }
    }
}
