//! Uygulamanın ayar ekranı.\
//! The settings screen of an app.

use std::rc::Rc;

use accesskit::Role;
use iced::Element;
use iced::widget::{container, space};
use turevia_form::{Kind, Widget};
use turevia_messages::Words;
use turevia_screens::{SettingGroup, SettingLine};
use turevia_theme::{ButtonKind, Icon, size};

use crate::part::Part;
use crate::ui::Ui;
use crate::{Button, FormView};

type OnName<'a, Message> = Rc<dyn Fn(&'static str) -> Message + 'a>;

/// Bölümlere ayrılmış ayarlar, her değerin nereden geldiği, kendi değerini bırakma düğmesi ve sistem
/// yöneticisi için sınır düğmesi. Değerler “Kaydet” ile birlikte gönderilir.\
/// Settings in parts, where each value comes from, a button that lets go of the own value and a limit
/// button for the system administrator. The values are sent together with “Save”.
///
/// ```
/// use turevia_desktop::{FormEvent, FormView, SettingsView, Ui};
/// use turevia_form::{Field, Form};
/// use turevia_screens::{SettingGroup, SettingLine};
///
/// #[derive(Clone)]
/// enum Message {
///     Form(FormEvent),
///     Back(&'static str),
/// }
///
/// fn view<'a>(ui: &Ui, form: &'a Form) -> iced::Element<'a, Message> {
///     let line = SettingLine::new("mail.remind", "Send reminders").source("Default value");
///     let groups = [SettingGroup { title: "Email".to_owned(), settings: vec![line] }];
///     let form = FormView::new(ui, form, "settings", Message::Form);
///     SettingsView::new(ui, form, &groups).on_back(Message::Back).into()
/// }
/// # let _ = view;
/// ```
pub struct SettingsView<'a, Message> {
    ui: Ui,
    form: FormView<'a, Message>,
    groups: Vec<SettingGroup>,
    on_back: Option<OnName<'a, Message>>,
    on_limit: Option<OnName<'a, Message>>,
}

impl<'a, Message: Clone + 'a> SettingsView<'a, Message> {
    /// Ayarların formunu ve bölümlerini alır.\
    /// Takes the form and the parts of the settings.
    pub fn new(ui: &Ui, form: FormView<'a, Message>, groups: &[SettingGroup]) -> Self {
        Self {
            ui: *ui,
            form,
            groups: groups.to_vec(),
            on_back: None,
            on_limit: None,
        }
    }

    /// Kendi değerini bırakma düğmesine basılınca gönderilecek ileti; ayarın adını alır.\
    /// The message to send when the button that lets go of the own value is pressed; takes the name of the
    /// setting.
    #[must_use]
    pub fn on_back(mut self, on_back: impl Fn(&'static str) -> Message + 'a) -> Self {
        self.on_back = Some(Rc::new(on_back));
        self
    }

    /// Sınır düğmesine basılınca gönderilecek ileti; ayarın adını alır.\
    /// The message to send when the limit button is pressed; takes the name of the setting.
    #[must_use]
    pub fn on_limit(mut self, on_limit: impl Fn(&'static str) -> Message + 'a) -> Self {
        self.on_limit = Some(Rc::new(on_limit));
        self
    }

    fn line(&self, line: SettingLine) -> Element<'a, Message> {
        let (ui, name) = (&self.ui, line.name);
        let switch = matches!(self.form.kind(name), Kind::Checkbox);
        let widget = if switch { Widget::Switch } else { Widget::Auto };
        let mut field = self.form.field(name, line.label.clone());
        field = field.options(line.options).widget(widget);
        field = field.marked(false).empty_row(false);
        if let Some(help) = line.help {
            field = field.help(help);
        }
        let quiet = |label: &str, icon, message| {
            let button = Button::new(ui, label).kind(ButtonKind::Quiet).icon(icon);
            Element::from(button.tip(line.label.clone()).on_press(message))
        };
        let limit = line.limit.as_deref().filter(|limit| !limit.is_empty());
        let notes: Vec<&str> = [Some(line.source.as_str()), limit]
            .into_iter()
            .flatten()
            .filter(|note| !note.is_empty())
            .collect();
        let note = ui.flowing(&notes.join(" · "), ui.colors().muted);
        let mut foot = vec![ui.filling(note)];
        if let (Some(label), Some(on_back)) = (&line.back, &self.on_back) {
            foot.push(quiet(label, Icon::Undo, on_back(name)));
        }
        if let (Some(_), Some(on_limit)) = (&line.limit, &self.on_limit) {
            let label = Words::of(&ui.locale).tenant_limit;
            foot.push(quiet(label, Icon::Lock, on_limit(name)));
        }
        let parts = vec![field.into(), ui.row(foot).into()];
        ui.column(parts).spacing(size::GAP / 2.0).into()
    }
}

impl<'a, Message: Clone + 'a> From<SettingsView<'a, Message>> for Element<'a, Message> {
    fn from(mut own: SettingsView<'a, Message>) -> Self {
        let ui = own.ui;
        let mut parts = Vec::new();
        for group in std::mem::take(&mut own.groups) {
            let rows = group.settings.into_iter().map(|line| own.line(line));
            let title = ui.strong_text(group.title.clone()).size(size::TITLE);
            let heading = Part::new(Role::Heading, group.title, title).into();
            let card = ui.settings_card(rows.collect());
            parts.push(ui.column(vec![heading, card]).into());
        }
        let save = own.form.submit_button(Words::of(&ui.locale).save);
        let save = container(save.icon(Icon::Save)).into();
        parts.push(ui.row(vec![save, space().into()]).into());
        ui.column(parts).spacing(size::GAP * 3.0).into()
    }
}
