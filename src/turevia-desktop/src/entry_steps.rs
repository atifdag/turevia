//! Girişin sonraki adımları: doğrulama kodu, kurum seçme, uygulama kurma, parola yenileme, davet ve açık
//! oturumlar.\
//! The later steps of signing in: the verification code, choosing the organization, setting up the app,
//! resetting the password, the invitation and the open sessions.

use accesskit::Role;
use iced::widget::{container, svg};
use iced::{Element, Length};
use turevia_form::Form;
use turevia_messages::Words;
use turevia_screens::{
    CodeWay, QrCode, SignedDevice, invitation_detail, password_help, spaced_key,
};
use turevia_theme::{ButtonKind, Icon, Tone, size};

use crate::entry::{framed, heading};
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::ui::{Ui, paint};
use crate::{Button, FormEvent, FormField, FormView};

/// Karekodun kenarı; telefon bir kol boyundan okur.\
/// The side of the QR code; a phone reads it from an arm's length.
const CODE: f32 = 208.0;

/// En geniş açık oturumlar kartı.\
/// The widest card of open sessions.
const DEVICES: f32 = 768.0;

/// Kartın alanlarının yazıldığı yer ve gönderme düğmesi.\
/// Where the fields of the card are and the button that sends it.
fn sent_by<'a, Message: Clone + 'a>(
    view: &FormView<'a, Message>,
    fields: Vec<FormField<'a, Message>>,
    action: &str,
) -> Vec<Element<'a, Message>> {
    let mut parts = Vec::new();
    if !fields.is_empty() {
        parts.push(view.fields(fields).most(1).into());
    }
    let submit = view.submit_button(action).wide().height(size::FIELD);
    parts.push(submit.into());
    parts
}

fn sign_in<'a, Message: Clone + 'a>(ui: &Ui, message: Message) -> Button<'a, Message> {
    let label = Words::of(&ui.locale).sign_in;
    let button = Button::new(ui, label).kind(ButtonKind::Quiet);
    button.on_press(message)
}

/// Girişin ikinci adımı: doğrulama kodunu soran kart. Formu uygulama `turevia_screens::code_form` ile kurar,
/// yazılan `code` adıyla okunur.\
/// The second step of signing in: the card that asks for the verification code. The app sets up the form with
/// `turevia_screens::code_form` and reads what was written with the name `code`.
///
/// ```
/// use turevia_desktop::{CodeForm, FormEvent, Ui};
/// use turevia_form::Form;
/// use turevia_screens::CodeWay;
///
/// #[derive(Clone)]
/// enum Message {
///     Code(FormEvent),
///     // Yol değişti veya kod yeniden istendi; SMS ve e-postada sunucudan kod istenir.
///     // The way changed or the code was asked for again; with SMS and email the server is asked for a code.
///     Way(CodeWay),
/// }
///
/// fn card<'a>(ui: &Ui, form: &'a Form, way: CodeWay) -> iced::Element<'a, Message> {
///     CodeForm::new(ui, form, way, Message::Code)
///         .ways([CodeWay::App, CodeWay::Email], Message::Way)
///         .into()
/// }
/// ```
pub struct CodeForm<'a, Message> {
    ui: Ui,
    view: FormView<'a, Message>,
    way: CodeWay,
    ways: Vec<(CodeWay, Message)>,
    sent: bool,
    error: Option<String>,
    sign_in: Option<Message>,
}

impl<'a, Message: Clone + 'a> CodeForm<'a, Message> {
    /// `way`, kişinin o anda kullandığı yoldur.\
    /// `way` is the way the person uses at the moment.
    pub fn new(
        ui: &Ui,
        form: &'a Form,
        way: CodeWay,
        on_event: impl Fn(FormEvent) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            view: FormView::new(ui, form, "code", on_event),
            way,
            ways: Vec::new(),
            sent: false,
            error: None,
            sign_in: None,
        }
    }

    /// Kişinin kullanabileceği yollar. İleti, yol değişince ve kod yeniden istenince gider; kodu sunucudan
    /// uygulama ister. Kart açılınca ilk yol SMS veya e-postaysa kodu uygulama kendiliğinden ister.\
    /// The ways the person can use. The message is sent when the way changes and when the code is asked for
    /// again; the app asks the server for the code. If the first way is SMS or email when the card opens, the app
    /// asks for the code by itself.
    #[must_use]
    pub fn ways(
        mut self,
        ways: impl IntoIterator<Item = CodeWay>,
        on_way: impl Fn(CodeWay) -> Message,
    ) -> Self {
        self.ways = ways.into_iter().map(|way| (way, on_way(way))).collect();
        self
    }

    /// Kod gönderildi mi? Öyleyse kartta yazar.\
    /// Was the code sent? If so it is written on the card.
    #[must_use]
    pub fn sent(mut self, sent: bool) -> Self {
        self.sent = sent;
        self
    }

    /// Kodun neden kabul edilmediği.\
    /// Why the code was not accepted.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    /// Kartın altındaki “Giriş yap” düğmesine basılınca gönderilir; kişi baştan başlar.\
    /// It is sent when “Sign in” below the card is pressed; the person starts again.
    #[must_use]
    pub fn sign_in(mut self, message: Message) -> Self {
        self.sign_in = Some(message);
        self
    }
}

impl<'a, Message: Clone + 'a> From<CodeForm<'a, Message>> for Element<'a, Message> {
    fn from(own: CodeForm<'a, Message>) -> Self {
        let (ui, view, now) = (own.ui, own.view, own.way);
        let words = Words::of(&ui.locale);
        let detail = now.detail(&ui.locale);
        let mut parts = vec![heading(&ui, words.second_step, Some(detail))];
        if let Some(error) = own.error {
            parts.push(ui.alert(Tone::Danger, &error, None));
        } else if own.sent && now.is_sent() {
            parts.push(ui.alert(Tone::Info, words.code_sent, None));
        }
        let code = view.field("code", words.one_time_code);
        parts.extend(sent_by(&view, vec![code], words.verify));
        let mut others: Vec<Element<'a, Message>> = Vec::new();
        for (way, message) in own.ways {
            let button = if way != now {
                Button::new(&ui, way.switch(&ui.locale))
            } else if way.is_sent() {
                Button::new(&ui, words.send_code_again).icon(Icon::Refresh)
            } else {
                continue;
            };
            others.push(button.kind(ButtonKind::Quiet).on_press(message).into());
        }
        if !others.is_empty() {
            parts.push(ui.row(others).wrap().into());
        }
        let after = own.sign_in.map(|message| ("", sign_in(&ui, message)));
        framed(&ui, parts, after)
    }
}

/// Kişinin hangi kurumla devam edeceğini soran kart.\
/// The card that asks which organization the person continues with.
///
/// ```
/// use turevia_desktop::{TenantChoice, Ui};
///
/// fn card<'a>(ui: &Ui, tenants: &[(String, String)]) -> iced::Element<'a, String> {
///     // Seçilen kurumun numarası iletiyle gider.
///     // The number of the chosen organization goes with the message.
///     TenantChoice::new(ui, tenants, |id| id).into()
/// }
/// ```
pub struct TenantChoice<Message> {
    ui: Ui,
    tenants: Vec<(String, Message)>,
    busy: bool,
    error: Option<String>,
}

impl<Message> TenantChoice<Message> {
    /// `tenants` kurumların numarası ve adıdır.\
    /// `tenants` are the numbers and the names of the organizations.
    pub fn new(
        ui: &Ui,
        tenants: &[(String, String)],
        on_choose: impl Fn(String) -> Message,
    ) -> Self {
        let tenants = tenants.iter();
        Self {
            ui: *ui,
            tenants: tenants
                .map(|(id, name)| (name.clone(), on_choose(id.clone())))
                .collect(),
            busy: false,
            error: None,
        }
    }

    /// Seçim gönderiliyor mu?\
    /// Is the choice being sent?
    #[must_use]
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Neden devam edilemediği.\
    /// Why it could not go on.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }
}

impl<'a, Message: Clone + 'a> From<TenantChoice<Message>> for Element<'a, Message> {
    fn from(own: TenantChoice<Message>) -> Self {
        let ui = own.ui;
        let words = Words::of(&ui.locale);
        let detail = Some(words.choose_tenant_detail);
        let mut parts = vec![heading(&ui, words.choose_tenant, detail)];
        parts.extend(own.error.map(|error| ui.alert(Tone::Danger, &error, None)));
        let tenants = own.tenants.into_iter().map(|(name, message)| {
            let button = Button::new(&ui, name).icon(Icon::Building);
            let button = button.wide().height(size::FIELD);
            if own.busy {
                button
            } else {
                button.on_press(message)
            }
            .into()
        });
        parts.push(ui.column(tenants.collect()).into());
        framed(&ui, parts, None)
    }
}

impl Ui {
    /// Yazının karekodu. Zemini her temada beyazdır; telefonlar koyu zemindeki kodu okuyamayabilir. Yazı
    /// sığmayacak kadar uzunsa boş kalır.\
    /// The QR code of a text. Its ground is white in every theme; phones may not read a code on a dark ground. It
    /// stays empty if the text is too long to fit.
    #[must_use]
    pub fn qr_code<'a, Message: Clone + 'a>(
        &self,
        text: &str,
        label: &str,
    ) -> Element<'a, Message> {
        let drawing = QrCode::new(text).map(|code| {
            let (side, path) = (code.size() + 8, code.path());
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {side} {side}\">\
                 <path fill=\"#fff\" d=\"M0 0h{side}v{side}h-{side}z\"/>\
                 <path fill=\"#000\" shape-rendering=\"crispEdges\" d=\"{path}\"/></svg>"
            )
        });
        let drawing = svg(svg::Handle::from_memory(
            drawing.unwrap_or_default().into_bytes(),
        ));
        Part::new(Role::Image, label, drawing.width(CODE).height(CODE)).into()
    }
}

/// Yazıyı panoya kopyalayan düğme; kopyalayınca simgesi onay işaretine döner.\
/// The button that copies a text to the clipboard; its icon turns into a check mark when it has copied.
fn copy<'a, Message: 'a>(ui: &Ui, text: String) -> Element<'a, Message> {
    let ui = *ui;
    let view = move |copied: &bool| {
        let icon = if *copied { Icon::Check } else { Icon::Copy };
        let copy = Button::only_icon(&ui, icon, Words::of(&ui.locale).copy);
        copy.on_press(()).into()
    };
    let update = move |copied: &mut bool, (), _: &mut Vec<Message>| {
        *copied = true;
        Wish::copy(text.clone())
    };
    Element::new(Local::new(None, || false, view, update).hug())
}

/// Doğrulama uygulamasını kuran kart: karekod, elle yazılacak anahtar ve ilk kod. Formu uygulama
/// `turevia_screens::code_form` ile kurar.\
/// The card that sets up the authenticator app: the QR code, the key to be typed and the first code. The app sets
/// up the form with `turevia_screens::code_form`.
pub struct AuthenticatorSetup<'a, Message> {
    ui: Ui,
    view: FormView<'a, Message>,
    link: String,
    key: String,
    error: Option<String>,
}

impl<'a, Message: Clone + 'a> AuthenticatorSetup<'a, Message> {
    /// `link` karekoda konan bağlantı, `key` elle yazılacak anahtardır; ikisini de sunucu verir.\
    /// `link` is the link put in the QR code and `key` is the key to be typed; the server gives both.
    pub fn new(
        ui: &Ui,
        form: &'a Form,
        link: impl Into<String>,
        key: impl Into<String>,
        on_event: impl Fn(FormEvent) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            view: FormView::new(ui, form, "set-up", on_event),
            link: link.into(),
            key: key.into(),
            error: None,
        }
    }

    /// Kodun neden kabul edilmediği.\
    /// Why the code was not accepted.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }
}

impl<'a, Message: Clone + 'a> From<AuthenticatorSetup<'a, Message>> for Element<'a, Message> {
    fn from(own: AuthenticatorSetup<'a, Message>) -> Self {
        let (ui, view) = (own.ui, own.view);
        let (words, colors) = (Words::of(&ui.locale), ui.colors());
        let mut parts = vec![heading(
            &ui,
            words.set_up_app,
            Some(words.set_up_app_detail),
        )];
        parts.extend(own.error.map(|error| ui.alert(Tone::Danger, &error, None)));
        let code = ui.qr_code(&own.link, words.qr_code);
        parts.push(container(code).center_x(Length::Fill).into());
        let key = ui.passage(&spaced_key(&own.key), colors.text, size::TEXT);
        let key = ui.column(vec![
            ui.muted(words.setup_key).size(size::SMALL_TEXT).into(),
            key,
        ]);
        let key = ui.filling(key.spacing(0));
        parts.push(ui.row(vec![key, copy(&ui, own.key)]).into());
        let code = view.field("code", words.one_time_code);
        parts.extend(sent_by(&view, vec![code], words.verify));
        framed(&ui, parts, None)
    }
}

/// Parola yenileme bağlantısı isteyen kart. Formu uygulama `turevia_screens::reset_form` ile kurar, yazılan
/// `email` adıyla okunur.\
/// The card that asks for a link to reset the password. The app sets up the form with
/// `turevia_screens::reset_form` and reads what was written with the name `email`.
pub struct ResetForm<'a, Message> {
    ui: Ui,
    view: FormView<'a, Message>,
    sent: bool,
    error: Option<String>,
    sign_in: Option<Message>,
}

impl<'a, Message: Clone + 'a> ResetForm<'a, Message> {
    /// Kartı, uygulamanın tuttuğu formla kurar.\
    /// Sets up the card with the form held by the app.
    pub fn new(ui: &Ui, form: &'a Form, on_event: impl Fn(FormEvent) -> Message + 'a) -> Self {
        Self {
            ui: *ui,
            view: FormView::new(ui, form, "reset", on_event),
            sent: false,
            error: None,
            sign_in: None,
        }
    }

    /// İstek gönderildiyse formun yerine bunu söyleyen yazı gelir. Adres kayıtlı olmasa da aynı yazı
    /// görünmelidir.\
    /// If the request was sent, a text that says so takes the place of the form. The same text should be seen even
    /// if the address is not known.
    #[must_use]
    pub fn sent(mut self, sent: bool) -> Self {
        self.sent = sent;
        self
    }

    /// İsteğin neden gönderilemediği.\
    /// Why the request could not be sent.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    /// Kartın altındaki “Giriş yap” düğmesine basılınca gönderilir.\
    /// It is sent when “Sign in” below the card is pressed.
    #[must_use]
    pub fn sign_in(mut self, message: Message) -> Self {
        self.sign_in = Some(message);
        self
    }
}

impl<'a, Message: Clone + 'a> From<ResetForm<'a, Message>> for Element<'a, Message> {
    fn from(own: ResetForm<'a, Message>) -> Self {
        let (ui, view) = (own.ui, own.view);
        let words = Words::of(&ui.locale);
        let mut parts = Vec::new();
        if own.sent {
            parts.push(heading(&ui, words.reset_password, None));
            parts.push(ui.alert(Tone::Success, words.reset_sent, None));
        } else {
            parts.push(heading(&ui, words.reset_password, Some(words.reset_detail)));
            parts.extend(own.error.map(|error| ui.alert(Tone::Danger, &error, None)));
            let email = view.field("email", words.email);
            parts.extend(sent_by(&view, vec![email], words.send_link));
        }
        let after = own.sign_in;
        let after = after.map(|message| (words.remembered_password, sign_in(&ui, message)));
        framed(&ui, parts, after)
    }
}

/// E-postadaki bağlantıdan gelen kişinin yeni parolasını yazdığı kart. Formu uygulama
/// `turevia_screens::new_password_form` ile kurar, yazılan `password` adıyla okunur.\
/// The card where a person who came from the link in an email writes the new password. The app sets up the form
/// with `turevia_screens::new_password_form` and reads what was written with the name `password`.
pub struct NewPasswordForm<'a, Message> {
    ui: Ui,
    view: FormView<'a, Message>,
    error: Option<String>,
    sign_in: Option<Message>,
}

impl<'a, Message: Clone + 'a> NewPasswordForm<'a, Message> {
    /// Kartı, uygulamanın tuttuğu formla kurar.\
    /// Sets up the card with the form held by the app.
    pub fn new(ui: &Ui, form: &'a Form, on_event: impl Fn(FormEvent) -> Message + 'a) -> Self {
        Self {
            ui: *ui,
            view: FormView::new(ui, form, "new-password", on_event),
            error: None,
            sign_in: None,
        }
    }

    /// Parolanın neden kabul edilmediği.\
    /// Why the password was not accepted.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    /// Kartın altındaki “Giriş yap” düğmesine basılınca gönderilir.\
    /// It is sent when “Sign in” below the card is pressed.
    #[must_use]
    pub fn sign_in(mut self, message: Message) -> Self {
        self.sign_in = Some(message);
        self
    }
}

impl<'a, Message: Clone + 'a> From<NewPasswordForm<'a, Message>> for Element<'a, Message> {
    fn from(own: NewPasswordForm<'a, Message>) -> Self {
        let (ui, view) = (own.ui, own.view);
        let words = Words::of(&ui.locale);
        let detail = Some(words.new_password_detail);
        let mut parts = vec![heading(&ui, words.new_password, detail)];
        parts.extend(own.error.map(|error| ui.alert(Tone::Danger, &error, None)));
        let password = view.field("password", words.new_password);
        let password = password.help(password_help(&ui.locale));
        parts.extend(sent_by(&view, vec![password], words.save));
        let after = own.sign_in;
        let after = after.map(|message| (words.remembered_password, sign_in(&ui, message)));
        framed(&ui, parts, after)
    }
}

/// Davet bağlantısından gelen kişinin kartı. Formu uygulama `turevia_screens::invitation_form` ile kurar;
/// hesabı olan kişi yalnız kabul eder, olmayanın yazdıkları `name` ve `password` adlarıyla okunur.\
/// The card of a person who came from an invitation link. The app sets up the form with
/// `turevia_screens::invitation_form`; a person who has an account only accepts, and what the others wrote is read
/// with the names `name` and `password`.
pub struct InvitationForm<'a, Message> {
    ui: Ui,
    view: FormView<'a, Message>,
    email: String,
    tenant: Option<String>,
    has_account: bool,
    error: Option<String>,
}

impl<'a, Message: Clone + 'a> InvitationForm<'a, Message> {
    /// `email` davet edilen adrestir ve değişmez. `has_account`, formu kurarken verilenle aynı olmalıdır.\
    /// `email` is the invited address and does not change. `has_account` must be the same as the one given while
    /// setting up the form.
    pub fn new(
        ui: &Ui,
        form: &'a Form,
        email: impl Into<String>,
        has_account: bool,
        on_event: impl Fn(FormEvent) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            view: FormView::new(ui, form, "invitation", on_event),
            email: email.into(),
            tenant: None,
            has_account,
            error: None,
        }
    }

    /// Davet eden kurumun adı.\
    /// The name of the organization that invites.
    #[must_use]
    pub fn tenant(mut self, name: Option<String>) -> Self {
        self.tenant = name;
        self
    }

    /// Neden kabul edilemediği.\
    /// Why it could not be accepted.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }
}

impl<'a, Message: Clone + 'a> From<InvitationForm<'a, Message>> for Element<'a, Message> {
    fn from(own: InvitationForm<'a, Message>) -> Self {
        let (ui, view) = (own.ui, own.view);
        let (words, colors) = (Words::of(&ui.locale), ui.colors());
        let detail = invitation_detail(own.tenant.as_deref(), own.has_account, &ui.locale);
        let detail = Some(detail.as_str()).filter(|detail| !detail.is_empty());
        let mut parts = vec![heading(&ui, words.accept_invite, detail)];
        parts.extend(own.error.map(|error| ui.alert(Tone::Danger, &error, None)));
        let email = ui.passage(&own.email, colors.text, size::TEXT);
        let email = vec![ui.icon(Icon::Mail, colors.muted), ui.filling(email)];
        parts.push(ui.row(email).into());
        let fields = if own.has_account {
            Vec::new()
        } else {
            let password = view.field("password", words.password);
            vec![
                view.field("name", words.full_name),
                password.help(password_help(&ui.locale)),
            ]
        };
        parts.extend(sent_by(&view, fields, words.accept_invite));
        framed(&ui, parts, None)
    }
}

/// Kişinin girdiği cihazlar. Tanımadığı cihazı tek tek veya hepsini birden çıkarır.\
/// The devices the person is signed in on. One that is not recognized is signed out alone, or all at once.
///
/// ```
/// use turevia_desktop::{DeviceList, Ui};
/// use turevia_screens::SignedDevice;
///
/// #[derive(Clone)]
/// enum Message {
///     Close(String),
///     CloseOthers,
/// }
///
/// fn sessions<'a>(ui: &Ui, devices: &[SignedDevice]) -> iced::Element<'a, Message> {
///     DeviceList::new(ui, devices, Message::Close, Message::CloseOthers).into()
/// }
/// ```
pub struct DeviceList<Message> {
    ui: Ui,
    devices: Vec<(SignedDevice, Message)>,
    others: Message,
    busy: bool,
}

impl<Message> DeviceList<Message> {
    /// `on_close` kapatılacak oturumun numarasını alır; `others`, bu cihaz dışındakileri kapatır.\
    /// `on_close` takes the number of the session to close; `others` closes all except this device.
    pub fn new(
        ui: &Ui,
        devices: &[SignedDevice],
        on_close: impl Fn(String) -> Message,
        others: Message,
    ) -> Self {
        let devices = devices.iter();
        Self {
            ui: *ui,
            devices: devices
                .map(|one| (one.clone(), on_close(one.id.clone())))
                .collect(),
            others,
            busy: false,
        }
    }

    /// İstek sürüyor mu?\
    /// Is a request going on?
    #[must_use]
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }
}

impl<'a, Message: Clone + 'a> From<DeviceList<Message>> for Element<'a, Message> {
    fn from(own: DeviceList<Message>) -> Self {
        let ui = own.ui;
        let (words, colors) = (Words::of(&ui.locale), *ui.colors());
        let press = |button: Button<'a, Message>, message| {
            if own.busy {
                button
            } else {
                button.on_press(message)
            }
        };
        let title = ui.title(words.open_sessions).color(paint(ui.heading()));
        let mut parts = vec![Part::new(Role::Heading, words.open_sessions, title).into()];
        let has_others = own.devices.iter().any(|(one, _)| !one.is_own);
        let mut rows = Vec::new();
        for (one, message) in own.devices {
            let (name, close) = (one.title(&ui.locale), one.close(&ui.locale));
            let address = Some(one.address.clone()).filter(|address| !address.is_empty());
            let facts = [address, one.last_used(&ui.locale)];
            // Adres ve tarih ayrı durur; dar yerde alt satıra geçerler.
            // The address and the date are separate; in a narrow place they move to the next line.
            let facts = facts.into_iter().flatten();
            let facts = facts.map(|fact| ui.passage(&fact, colors.muted, size::SMALL_TEXT));
            let facts: Vec<_> = facts.collect();
            let icon = if one.is_phone {
                Icon::Phone
            } else {
                Icon::Computer
            };
            let mut text = vec![ui.strong_text(name.clone()).into()];
            if !facts.is_empty() {
                text.push(ui.row(facts).spacing(size::GAP * 1.5).wrap().into());
            }
            let end = if one.is_own {
                ui.active_badge(words.this_device)
            } else {
                press(Button::only_icon(&ui, Icon::SignOut, close), message).into()
            };
            let text = ui.filling(ui.column(text).spacing(0));
            let row = ui.row(vec![ui.icon(icon, colors.muted), text, end]);
            let row = container(row.spacing(size::GAP * 1.5)).padding([size::GAP, 0.0]);
            if !rows.is_empty() {
                rows.push(ui.separator());
            }
            rows.push(Part::new(Role::ListItem, name, row).into());
        }
        let rows = ui.column(rows).spacing(0);
        parts.push(Part::new(Role::List, words.open_sessions, rows).into());
        if has_others {
            let others = Button::new(&ui, words.close_other_sessions).icon(Icon::SignOut);
            parts.push(press(others, own.others).into());
        }
        container(ui.card(ui.column(parts).spacing(size::GAP * 1.5)))
            .max_width(DEVICES)
            .into()
    }
}
