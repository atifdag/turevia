//! Girişin sonraki adımlarının kartları. Hiçbiri sunucuya gitmez; cihazlar yalnız ekrandan kalkar.
//! The cards of the later steps of signing in. None of them goes to a server; the devices only leave the screen.

use gallery_common::{GalleryTexts, SETUP_KEY, devices, setup_link, tenants};
use iced::widget::container;
use iced::{Element, Task};
use turevia::desktop::{
    AuthenticatorSetup, CodeForm, DeviceList, FormAnswer, FormEvent, InvitationForm,
    NewPasswordForm, TenantChoice, Ui,
};
use turevia::form::Form;
use turevia::locale::Locale;
use turevia::screens::{CodeWay, SignedDevice, code_form, invitation_form, new_password_form};
use turevia::theme::size;

/// Kartların formları.
/// The forms of the cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Card {
    Code,
    SetUp,
    Password,
    Invitation,
}

#[derive(Debug, Clone)]
pub enum Event {
    Form(Card, FormEvent),
    Way(CodeWay),
    Tenant,
    Close(String),
    CloseOthers,
}

pub struct Steps {
    forms: [Form; 4],
    way: CodeWay,
    devices: Vec<SignedDevice>,
}

fn forms(locale: Locale) -> [Form; 4] {
    [
        code_form(locale),
        code_form(locale),
        new_password_form(locale),
        invitation_form(locale, false),
    ]
}

impl Steps {
    pub fn new(locale: Locale) -> Self {
        Self {
            forms: forms(locale),
            way: CodeWay::App,
            devices: devices(),
        }
    }

    pub fn change_locale(&mut self, locale: Locale) {
        for form in &mut self.forms {
            form.change_locale(locale);
        }
    }

    /// Yapılacak işi ve varsa söylenecek cümleyi verir.
    /// Gives the work to do and the sentence to say if there is one.
    pub fn update(&mut self, event: Event, locale: &Locale) -> (Task<Event>, Option<&'static str>) {
        let saved = Some(GalleryTexts::of(locale).notice_saved);
        match event {
            Event::Form(card, event) => {
                let form = &mut self.forms[card as usize];
                let (answer, work) = event.apply(form);
                let work = work.map(move |event| Event::Form(card, event));
                if let Some(FormAnswer::Save(_)) = answer {
                    form.finish(true);
                    *form = forms(*locale)[card as usize].clone();
                    return (work, saved);
                }
                return (work, None);
            }
            Event::Way(way) => self.way = way,
            Event::Tenant => return (Task::none(), saved),
            Event::Close(id) => self.devices.retain(|one| one.id != id),
            Event::CloseOthers => self.devices.retain(|one| one.is_own),
        }
        (Task::none(), None)
    }

    pub fn view(&self, ui: &Ui) -> Element<'_, Event> {
        let form = |card: Card| {
            (&self.forms[card as usize], move |event| {
                Event::Form(card, event)
            })
        };
        let (code, on_code) = form(Card::Code);
        let code = CodeForm::new(ui, code, self.way, on_code)
            .ways([CodeWay::App, CodeWay::Sms, CodeWay::Email], Event::Way)
            .sent(true);
        let (set_up, on_set_up) = form(Card::SetUp);
        let set_up = AuthenticatorSetup::new(ui, set_up, setup_link(), SETUP_KEY, on_set_up);
        let tenant = TenantChoice::new(ui, &tenants(), |_| Event::Tenant);
        let (password, on_password) = form(Card::Password);
        let password = NewPasswordForm::new(ui, password, on_password);
        let (invitation, on_invitation) = form(Card::Invitation);
        let invitation =
            InvitationForm::new(ui, invitation, "ada@example.com", false, on_invitation)
                .tenant(Some("North Ltd.".to_owned()));
        let cards: [Element<'_, Event>; 5] = [
            code.into(),
            set_up.into(),
            tenant.into(),
            password.into(),
            invitation.into(),
        ];
        let cards = cards.map(|card| container(card).max_width(416).into());
        let devices = DeviceList::new(ui, &self.devices, Event::Close, Event::CloseOthers);
        let cards = ui.row(cards.into()).spacing(size::GAP * 3.0);
        ui.column(vec![devices.into(), cards.top().wrap().into()])
            .spacing(size::GAP * 3.0)
            .into()
    }
}
