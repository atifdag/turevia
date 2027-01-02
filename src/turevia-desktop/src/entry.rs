//! Uygulamanın dışındaki ve kendisini anlatan ekranlar: giriş, açılış, ayarlar ve hakkında.\
//! The screens outside the app and about the app: signing in, starting, settings and about.

use std::rc::Rc;

use accesskit::Role;
use iced::widget::{container, space};
use iced::{Border, Element, Length};
use turevia_form::{Form, Values};
use turevia_locale::{Locale, fill};
use turevia_messages::Words;
use turevia_screens::sign_in_form;
use turevia_shell::{FrameLayout, Panel, Room};
use turevia_theme::{ButtonKind, Icon, Tone, size};

use crate::app_layout::Areas;
use crate::bar::{Bar, Tool, Workspace, nothing};
use crate::local::{Local, Once, Wish};
use crate::part::Part;
use crate::shade::shade;
use crate::ui::{Ui, paint};
use crate::window::{Grips, OnWork, SYSTEM_FRAME, WindowWork};
use crate::{Button, Collapse, FormEvent, FormView};

/// Bu ekranların büyük başlığı.\
/// The large heading of these screens.
const HEADING: f32 = 24.0;

/// Uygulamanın dışındaki ekranların düzeni: üstte çubuk, ortada kart, yanda tanıtım yazısı. Dar
/// pencerede tanıtım yazısı görünmez.\
/// The layout of the screens outside the app: a bar on top, a card in the middle and an
/// introduction beside it. The introduction is not seen in a narrow window.
///
/// ```
/// use turevia_desktop::{EntryScreen, Ui};
/// use turevia_messages::Words;
///
/// fn entry<'a>(ui: &Ui, form: iced::Element<'a, ()>) -> iced::Element<'a, ()> {
///     let words = Words::of(&ui.locale);
///     EntryScreen::new(ui, words.workspace, form)
///         .aside(words.about, words.sign_in_detail)
///         .into()
/// }
/// ```
pub struct EntryScreen<'a, Message> {
    ui: Ui,
    name: String,
    logo: Once<Option<Element<'a, Message>>>,
    tools: Once<Vec<Tool<'a, Message>>>,
    aside: Option<(String, String)>,
    window: Option<(bool, OnWork<'a, Message>)>,
    glass: bool,
    content: Once<Element<'a, Message>>,
}

impl<'a, Message: Clone + 'a> EntryScreen<'a, Message> {
    /// Uygulamanın adı ve ortadaki bölümle kurar, örneğin [`SignInForm`].\
    /// Sets it up with the name of the app and the part in the middle, for example [`SignInForm`].
    pub fn new(ui: &Ui, name: impl Into<String>, content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            ui: *ui,
            name: name.into(),
            logo: Once::new(None),
            tools: Once::new(Vec::new()),
            aside: None,
            window: None,
            glass: false,
            content: Once::new(content.into()),
        }
    }

    /// Adın önünde duran logo; 32 birim yüksek olmalıdır, eni daha geniş olabilir.\
    /// The logo in front of the name; it must be 32 units high and can be wider.
    #[must_use]
    pub fn logo(mut self, logo: impl Into<Element<'a, Message>>) -> Self {
        self.logo = Once::new(Some(logo.into()));
        self
    }

    /// Üst çubuğun sonuna bir düğme veya menü ekler, örneğin dil seçimi.\
    /// Adds a button or a menu to the end of the top bar, for example the choice of language.
    #[must_use]
    pub fn tool(self, tool: impl Into<Tool<'a, Message>>) -> Self {
        let mut tools = self.tools.take();
        tools.push(tool.into());
        Self {
            tools: Once::new(tools),
            ..self
        }
    }

    /// Yandaki tanıtımın başlığı ve cümlesi.\
    /// The heading and the sentence of the introduction beside it.
    #[must_use]
    pub fn aside(mut self, title: impl Into<String>, detail: impl Into<String>) -> Self {
        self.aside = Some((title.into(), detail.into()));
        self
    }

    /// Pencerenin başlığını ekran çizer; [`AppFrame::window`](crate::AppFrame::window) gibidir.\
    /// The screen draws the title bar of the window, like
    /// [`AppFrame::window`](crate::AppFrame::window).
    #[must_use]
    pub fn window(
        mut self,
        maximized: bool,
        on_window: impl Fn(WindowWork) -> Message + 'a,
    ) -> Self {
        self.window = Some((maximized, Rc::new(on_window)));
        self
    }

    /// Pencerenin arkası bulanık görünür; değeri [`glass`](crate::glass) verir.\
    /// What is behind the window looks blurred; [`glass`](crate::glass) gives the value.
    #[must_use]
    pub fn glass(mut self, glass: bool) -> Self {
        self.glass = glass;
        self
    }

    fn view(&self, room: Room) -> Element<'a, Event<Message>> {
        let narrow = room == Room::Narrow;
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let tools = self.tools.take().into_iter();
        let workspace = Workspace::default();
        let bar = Bar {
            workspace: Rc::clone(&workspace),
            name: self.name.clone(),
            logo: self.logo.take().map(|logo| logo.map(Event::Own)),
            narrow,
            lead: None,
            switcher: None,
            middle: None,
            panes: Vec::new(),
            tools: tools.map(|tool| tool.map(Event::Own)).collect(),
            window: self.window.as_ref().map(|(covers, _)| *covers),
        };
        let content = container(self.content.take().map(Event::Own)).max_width(416);
        let content = container(content)
            .center_x(Length::Fill)
            .padding(size::GAP * 3.0);
        let content = ui.bare_scroll(content).width(Length::Fill);
        let content = container(content)
            .center_y(Length::Fill)
            .width(Length::Fill);
        let content = Part::new(Role::Main, self.name.clone(), content);
        let content = container(content).height(Length::Fill);
        let mut page = vec![content.width(Length::FillPortion(127)).into()];
        if let Some((title, detail)) = self.aside.as_ref().filter(|_| !narrow) {
            let ink = colors.accent;
            let words = ui.column(vec![
                ui.passage(title, ink, HEADING),
                ui.passage(detail, colors.text, size::TEXT),
            ]);
            let words = container(words.spacing(size::GAP * 2.0)).padding(size::GAP * 6.0);
            let words = words.width(Length::FillPortion(100)).center_y(Length::Fill);
            let ground = paint(colors.selected);
            page.push(words.style(move |_| container::background(ground)).into());
        }
        let page = Element::new(Areas {
            parts: [
                nothing(),
                bar.draw(ui, Event::Work),
                nothing(),
                nothing(),
                ui.row(page).spacing(0).tall().into(),
                nothing(),
                nothing(),
                nothing(),
                nothing(),
                nothing(),
            ],
            frame: FrameLayout::new(Panel::NAVIGATION.closed(), None, None).with(room, None),
            workspace,
            gap: 0.0,
            still: true,
            skipping: false,
            rtl: ui.rtl(),
            mark: paint(colors.accent),
            on_room: Event::Room,
            on_panel: |_, _| Event::Nothing,
            on_lost: |_| Event::Nothing,
            moved: None,
            on_close: Event::Nothing,
        });
        let page = ui.ground(self.glass, page);
        match &self.window {
            Some((maximized, _)) => Element::new(Grips {
                content: page,
                edges: !maximized && !SYSTEM_FRAME,
                on_work: Box::new(Event::Work),
            }),
            None => page,
        }
    }
}

#[derive(Debug, Clone)]
enum Event<Message> {
    Own(Message),
    Nothing,
    Room(Room),
    Work(WindowWork),
}

impl<'a, Message: Clone + 'a> From<EntryScreen<'a, Message>> for Element<'a, Message> {
    fn from(own: EntryScreen<'a, Message>) -> Self {
        let own = Rc::new(own);
        let shown = Rc::clone(&own);
        let view = move |room: &Room| shown.view(*room);
        let update = move |room: &mut Room, event, out: &mut Vec<Message>| {
            match event {
                Event::Own(message) => out.push(message),
                Event::Nothing => {}
                Event::Room(now) => *room = now,
                Event::Work(work) => {
                    let on_work = own.window.as_ref();
                    out.extend(on_work.map(|(_, on_work)| on_work(work)));
                }
            }
            Wish::NONE
        };
        Local::new(None, || Room::Wide, view, update).into()
    }
}

/// Giriş formuna yazılanlar. Parola hata ayıklama çıktısında görünmez.\
/// What was written in the sign-in form. The password does not appear in debug output.
#[derive(Clone, PartialEq, Eq)]
pub struct SignIn {
    /// E-posta adresi.\
    /// The email address.
    pub email: String,
    /// Parola.\
    /// The password.
    pub password: String,
    /// Oturum açık kalsın mı?\
    /// Should the session stay open?
    pub stay: bool,
}

impl std::fmt::Debug for SignIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignIn")
            .field("email", &self.email)
            .finish_non_exhaustive()
    }
}

impl SignIn {
    /// Giriş formunun alanları.\
    /// The fields of the sign-in form.
    #[must_use]
    pub fn form(locale: Locale) -> Form {
        sign_in_form(locale)
    }

    /// Gönderilen formda yazılanlar.\
    /// What was written in the form that was sent.
    #[must_use]
    pub fn read(values: &Values) -> Self {
        Self {
            email: values.text("email").unwrap_or_default().to_owned(),
            password: values.text("password").unwrap_or_default().to_owned(),
            stay: values.flag("stay"),
        }
    }
}

/// Giriş kartı. Formu uygulama [`SignIn::form`] ile kurar; olaylar öteki formlardaki gibi
/// [`FormEvent::apply`] ile işlenir ve yazılanlar [`SignIn::read`] ile okunur.\
/// The sign-in card. The app sets up the form with [`SignIn::form`]; the events are worked in with
/// [`FormEvent::apply`] as in the other forms, and what was written is read with [`SignIn::read`].
///
/// ```
/// use turevia_desktop::{FormEvent, SignInForm, Ui};
/// use turevia_form::Form;
///
/// #[derive(Clone)]
/// enum Message {
///     SignIn(FormEvent),
///     Forgot,
/// }
///
/// fn card<'a>(ui: &Ui, form: &'a Form) -> iced::Element<'a, Message> {
///     SignInForm::new(ui, form, Message::SignIn)
///         .forgot(Message::Forgot)
///         .into()
/// }
/// ```
pub struct SignInForm<'a, Message> {
    ui: Ui,
    view: FormView<'a, Message>,
    error: Option<String>,
    forgot: Option<Message>,
    sign_up: Option<Message>,
    others: Vec<Button<'a, Message>>,
}

impl<'a, Message: Clone + 'a> SignInForm<'a, Message> {
    /// Kartı, uygulamanın tuttuğu formla kurar.\
    /// Sets up the card with the form held by the app.
    pub fn new(ui: &Ui, form: &'a Form, on_event: impl Fn(FormEvent) -> Message + 'a) -> Self {
        Self {
            ui: *ui,
            view: FormView::new(ui, form, "sign-in", on_event),
            error: None,
            forgot: None,
            sign_up: None,
            others: Vec::new(),
        }
    }

    /// Girişin neden olmadığı. Adresin kayıtlı olup olmadığını belli etmeyen bir cümle yazın.\
    /// Why signing in failed. Write a sentence that does not reveal whether the address is known.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    /// “Parolamı unuttum” düğmesine basılınca gönderilir.\
    /// It is sent when “I forgot my password” is pressed.
    #[must_use]
    pub fn forgot(mut self, message: Message) -> Self {
        self.forgot = Some(message);
        self
    }

    /// Kartın altındaki kayıt düğmesine basılınca gönderilir.\
    /// It is sent when the sign-up button below the card is pressed.
    #[must_use]
    pub fn sign_up(mut self, message: Message) -> Self {
        self.sign_up = Some(message);
        self
    }

    /// Başka bir giriş yolunun düğmesini ekler, örneğin kurum hesabı.\
    /// Adds the button of another way to sign in, for example a company account.
    #[must_use]
    pub fn other(mut self, button: Button<'a, Message>) -> Self {
        self.others.push(button);
        self
    }
}

impl<'a, Message: Clone + 'a> From<SignInForm<'a, Message>> for Element<'a, Message> {
    fn from(own: SignInForm<'a, Message>) -> Self {
        let (ui, view) = (own.ui, own.view);
        let words = Words::of(&ui.locale);
        let mut parts = vec![heading(&ui, words.sign_in, Some(words.sign_in_detail))];
        parts.extend(own.error.map(|error| ui.alert(Tone::Danger, &error, None)));
        // Alanlar öteki formlardaki aralıkla dizilir: tek satırlık hata aradaki boşluğa sığar.
        // The fields are laid out with the spacing of the other forms: an error of one line fits
        // in the space between them.
        let fields = [
            view.field("email", words.email),
            view.field("password", words.password),
        ];
        parts.push(view.fields(fields).most(1).into());
        let stay = view.field("stay", words.stay_signed_in).marked(false);
        let mut row = vec![container(stay).width(Length::Shrink).into()];
        if let Some(message) = own.forgot {
            let forgot = Button::new(&ui, words.forgot_password).kind(ButtonKind::Quiet);
            row.push(forgot.on_press(message).into());
        }
        parts.push(ui.row(row).apart().into());
        let submit = view.submit_button(words.sign_in).wide().height(size::FIELD);
        parts.push(submit.into());
        if !own.others.is_empty() {
            let line = || ui.filling(ui.separator());
            parts.push(
                ui.row(vec![line(), ui.muted(words.or).into(), line()])
                    .into(),
            );
            let others = own.others.into_iter();
            let others = others.map(|button| button.wide().height(size::FIELD).into());
            parts.push(ui.column(others.collect()).into());
        }
        let after = own.sign_up.map(|message| {
            let sign_up = Button::new(&ui, words.sign_up).kind(ButtonKind::Quiet);
            (words.no_account, sign_up.on_press(message))
        });
        framed(&ui, parts, after)
    }
}

/// Giriş kartının çerçevesi ve altındaki satır: bir yazı ve bir düğme.\
/// The frame of an entry card and the line under it: a text and a button.
pub(crate) fn framed<'a, Message: Clone + 'a>(
    ui: &Ui,
    parts: Vec<Element<'a, Message>>,
    after: Option<(&str, Button<'a, Message>)>,
) -> Element<'a, Message> {
    let (colors, gap) = (*ui.colors(), size::GAP * 2.0);
    let card = container(ui.column(parts).spacing(gap)).padding(iced::Padding {
        top: gap * 2.0,
        right: gap * 2.0,
        bottom: gap * 2.5,
        left: gap * 2.0,
    });
    let edge = if ui.dark {
        paint(colors.line)
    } else {
        iced::Color::TRANSPARENT
    };
    let card = card.width(Length::Fill).style(move |_| {
        container::background(paint(colors.surface))
            .border(Border {
                color: edge,
                width: 1.0,
                radius: size::PANEL_RADIUS.into(),
            })
            .shadow(shade(0.2, iced::Vector::new(0.0, 2.0), 10.0))
    });
    let mut all = vec![card.into()];
    if let Some((text, button)) = after {
        let mut row = vec![button.into()];
        if !text.is_empty() {
            row.insert(0, ui.muted(text.to_owned()).into());
        }
        all.push(container(ui.row(row)).center_x(Length::Fill).into());
    }
    ui.column(all).spacing(gap).into()
}

/// Ekranın büyük başlığı ve altındaki satır.\
/// The large heading of the screen and the line under it.
pub(crate) fn heading<'a, Message: Clone + 'a>(
    ui: &Ui,
    title: &str,
    detail: Option<&str>,
) -> Element<'a, Message> {
    let colors = ui.colors();
    let words = ui.passage(title, ui.heading(), HEADING);
    let mut part = Part::new(Role::Heading, title, words);
    part.facts.place = Some([1, 0, 0]);
    let mut lines = vec![part.into()];
    lines.extend(detail.map(|detail| ui.passage(detail, colors.muted, size::TEXT)));
    ui.column(lines).spacing(size::GAP / 2.0).into()
}

/// Uygulama hazırlanırken görünen ekran. Hazırlık olmazsa nedenini ve yeniden deneme düğmesini
/// gösterir.\
/// The screen seen while the app gets ready. If getting ready fails it shows the reason and a
/// button to try again.
pub struct SplashScreen<'a, Message> {
    ui: Ui,
    name: String,
    logo: Option<Element<'a, Message>>,
    progress: Option<u8>,
    failed: Option<(String, Message)>,
    note: Option<String>,
}

impl<'a, Message: Clone + 'a> SplashScreen<'a, Message> {
    /// Uygulamanın adıyla kurar.\
    /// Sets it up with the name of the app.
    pub fn new(ui: &Ui, name: impl Into<String>) -> Self {
        Self {
            ui: *ui,
            name: name.into(),
            logo: None,
            progress: None,
            failed: None,
            note: None,
        }
    }

    /// Adın üstünde duran 72 birimlik logo.\
    /// The logo of 72 units above the name.
    #[must_use]
    pub fn logo(mut self, logo: impl Into<Element<'a, Message>>) -> Self {
        self.logo = Some(logo.into());
        self
    }

    /// 0 ile 100 arasında yüzde; bilinmiyorsa `None`.\
    /// The percentage from 0 to 100; `None` if it is not known.
    #[must_use]
    pub fn progress(mut self, progress: Option<u8>) -> Self {
        self.progress = progress;
        self
    }

    /// Neden hazırlanamadığı ve yeniden denemenin iletisi.\
    /// Why it could not get ready, and the message that tries again.
    #[must_use]
    pub fn failed(mut self, error: impl Into<String>, on_retry: Message) -> Self {
        self.failed = Some((error.into(), on_retry));
        self
    }

    /// En altta duran satır, örneğin sürüm.\
    /// The line at the very bottom, for example the version.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }
}

impl<'a, Message: Clone + 'a> From<SplashScreen<'a, Message>> for Element<'a, Message> {
    fn from(own: SplashScreen<'a, Message>) -> Self {
        let ui = own.ui;
        let (words, colors) = (Words::of(&ui.locale), *ui.colors());
        let middle = |content: Element<'a, Message>| container(content).center_x(Length::Fill);
        let mut parts = Vec::new();
        parts.extend(own.logo.map(|logo| middle(logo).into()));
        let name = ui.strong_text(own.name.clone()).size(HEADING);
        let name = name.color(paint(ui.heading()));
        let mut title = Part::new(Role::Heading, own.name, middle(name.into()));
        title.facts.place = Some([1, 0, 0]);
        parts.push(title.into());
        match own.failed {
            Some((error, message)) => {
                let line = ui.row(vec![
                    ui.icon(Icon::Error, colors.danger),
                    ui.filling(ui.passage(&error, colors.text, size::TEXT)),
                ]);
                parts.push(Part::new(Role::Alert, error, line).live().into());
                let retry = Button::new(&ui, words.retry).on_press(message);
                parts.push(middle(retry.into()).into());
            }
            None => parts.push(ui.progress(words.loading, own.progress)),
        }
        let content = container(ui.column(parts).spacing(size::GAP * 2.0)).width(320);
        let mut all = vec![container(content).center(Length::Fill).into()];
        if let Some(note) = own.note {
            all.push(middle(ui.muted(note).size(size::SMALL_TEXT).into()).into());
        }
        container(ui.column(all).height(Length::Fill))
            .padding(size::GAP * 3.0)
            .into()
    }
}

/// En geniş ayar ve hakkında kartı.\
/// The widest card of settings and about.
const CARD: f32 = 768.0;

impl Ui {
    /// Alt alta ayarların kartı. Seçim hemen uygulanır, “Kaydet” düğmesi yoktur. Satırları
    /// [`setting`](Self::setting) kurar.\
    /// The card of settings one below the other. A choice is applied at once and there is no save
    /// button. The rows are made with [`setting`](Self::setting).
    ///
    /// ```
    /// use turevia_desktop::{Checkbox, Naming, Ui};
    /// use turevia_messages::Words;
    ///
    /// fn settings<'a>(ui: &Ui, on: bool) -> iced::Element<'a, bool> {
    ///     let words = Words::of(&ui.locale);
    ///     let name = Naming::new(words.stay_signed_in);
    ///     let stay = Checkbox::new(ui, &name.bare(), on, |on| on).switch();
    ///     ui.settings_card(vec![ui.setting(words.stay_signed_in, Some(words.sign_in_detail), stay)])
    /// }
    /// ```
    #[must_use]
    pub fn settings_card<'a, Message: 'a>(
        &self,
        rows: Vec<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let mut parts = Vec::new();
        for (at, row) in rows.into_iter().enumerate() {
            if at > 0 {
                parts.push(self.separator());
            }
            parts.push(container(row).padding([size::GAP * 2.0, 0.0]).into());
        }
        let colors = *self.colors();
        container(self.column(parts).spacing(0))
            .padding([0.0, size::GAP * 2.0])
            .max_width(CARD)
            .style(move |_| {
                container::background(paint(colors.surface)).border(Border {
                    color: paint(colors.line),
                    width: 1.0,
                    radius: size::PANEL_RADIUS.into(),
                })
            })
            .into()
    }

    /// Bir ayar: başta adı ve açıklaması, sonda seçimi.\
    /// One setting: its name and explanation at the start and its choice at the end.
    pub fn setting<'a, Message: 'a>(
        &self,
        label: &str,
        help: Option<&str>,
        choice: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let colors = self.colors();
        let mut words = vec![self.passage(label, colors.text, size::TEXT)];
        words.extend(help.map(|help| self.flowing(help, colors.muted)));
        let words = self.column(words).spacing(0);
        let choice = container(choice).max_width(360);
        let row = self.row(vec![self.filling(words), choice.into()]);
        row.spacing(size::GAP * 3.0).into()
    }

    /// Uygulamanın logosu, adı, sürümü ve kullandıklarının lisansları. `licenses` lisansların adı
    /// ve metnidir.\
    /// The logo, name and version of the app and the licenses of what it uses. `licenses` are the
    /// names and texts of the licenses.
    pub fn about_card<'a, Message: Clone + 'a>(
        &self,
        name: &str,
        version: &str,
        copyright: Option<&str>,
        logo: Option<Element<'a, Message>>,
        licenses: impl IntoIterator<Item = (String, String)>,
    ) -> Element<'a, Message> {
        let (words, colors) = (Words::of(&self.locale), *self.colors());
        let version = fill(words.version, &self.locale, &[("version", version.into())]);
        let title = self.passage(name, self.heading(), size::TITLE);
        let mut lines = vec![
            Part::new(Role::Heading, name, title).into(),
            self.passage(&version, colors.muted, size::TEXT),
        ];
        lines.extend(copyright.map(|line| self.passage(line, colors.muted, size::TEXT)));
        let mut head = Vec::new();
        head.extend(logo);
        head.push(self.filling(self.column(lines).spacing(0)));
        let mut parts = vec![self.row(head).spacing(size::GAP * 2.0).into()];
        let mut licenses = licenses.into_iter().peekable();
        if licenses.peek().is_some() {
            parts.push(space().height(size::GAP / 2.0).into());
            parts.push(self.strong_text(words.licenses).size(16).into());
        }
        for (name, text) in licenses {
            // Lisanslar İngilizcedir; her dilde soldan sağa okunur.
            // Licenses are in English; they are read from left to right in every language.
            let text = self.text(text).size(size::SMALL_TEXT);
            let text = container(text).width(Length::Fill);
            parts.push(Collapse::new(self, name, text).into());
        }
        container(self.card(self.column(parts)))
            .max_width(CARD)
            .into()
    }
}
