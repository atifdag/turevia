//! Formun ekrandaki hâli: her alan için uygun kutu, adımlar ve düğmeler.\
//! How the form looks on the screen: the box that fits each field, the steps and the buttons.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::widget::{container, space};
use iced::{Border, Element, Task};
use turevia_form::{Form, Kind, Submit, Values, Widget};
use turevia_locale::fill;
use turevia_messages::{Messages, Words};
use turevia_theme::{ButtonKind, Icon, Tone, size};
use turevia_validation::{Error, Input};

use crate::calendar::{DateBox, Moment};
use crate::choice::{Checkbox, Checks, Options, Radios};
use crate::color_box::ColorBox;
use crate::files::{FileEvent, FilePicker};
use crate::frame::Naming;
use crate::grid::Grid;
use crate::list::{SearchChecks, SearchSelect, Select};
use crate::long_text::LongText;
use crate::part::Part;
use crate::range::Range;
use crate::text_box::{PasswordBox, TextBox};
use crate::transfer::Transfer;
use crate::ui::{Ui, paint};
use crate::watch::Watch;
use crate::{Button, focus};

/// Formdaki bir olay. Uygulama onu [`apply`](Self::apply) ile formuna işler.\
/// An event in the form. The app works it into its form with [`apply`](Self::apply).
#[derive(Debug, Clone)]
pub struct FormEvent {
    form: Arc<str>,
    what: What,
}

#[derive(Debug, Clone)]
enum What {
    Edit(&'static str, Input),
    Enter(&'static str),
    Leave(&'static str),
    Tick(&'static str, bool),
    Choose(&'static str, Option<String>),
    Toggle(&'static str, String),
    ChooseAll(&'static str, Vec<String>),
    Slide(&'static str, i64),
    Moment(&'static str, Moment),
    File(&'static str, FileEvent),
    Submit,
    Back,
    Continue,
    Drop,
}

/// Olaydan sonra uygulamaya kalan iş.\
/// The work left to the app after an event.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum FormAnswer {
    /// Bütün alanlar doğru; değerler kaydedilir. Kayıt bitince `Form::finish` çağrılır.\
    /// All fields are right; the values are saved. `Form::finish` is called when saving ends.
    Save(Values),
    /// Dosya seçme penceresi açılır; seçilenler [`add_files`] ile forma eklenir.\
    /// The window for choosing files opens; the chosen ones are added to the form with
    /// [`add_files`].
    Choose {
        /// Dosya alanının adı.\
        /// The name of the file field.
        name: &'static str,
        /// Birden çok dosya seçilebilir mi?\
        /// Can more than one file be chosen?
        many: bool,
        /// Kabul edilen uzantılar; boşsa hepsi.\
        /// The extensions accepted; all if it is empty.
        kinds: &'static [&'static str],
    },
    /// Dosyalar listeye girdi: sıra numaraları ve yerleri. Göndermek uygulamanın işidir.\
    /// The files entered the list: their numbers and places. Sending them is the app's job.
    Added(Vec<(u64, PathBuf)>),
    /// Gönderilemeyen dosya yeniden denensin.\
    /// A file that could not be sent is to be tried again.
    Retry(u64),
}

/// Diskteki dosyaları forma ekler; listeye girenlerin sıra numaralarını ve yerlerini verir. Kurala
/// uymayan dosya listeye girmez, hatası alanın altında görünür.\
/// Adds files on the disk to the form; gives the numbers and places of the ones that entered the
/// list. A file that breaks the rule does not enter the list and its error is shown under the
/// field.
pub fn add_files(
    form: &mut Form,
    name: &str,
    paths: impl IntoIterator<Item = PathBuf>,
) -> Vec<(u64, PathBuf)> {
    form.clear_refused(name);
    let mut taken = Vec::new();
    for path in paths {
        // Klasör ve okunamayan yer geçilir.
        // A folder and a place that cannot be read are passed over.
        let Ok(about) = path.metadata() else { continue };
        let Some(file) = path.file_name().filter(|_| about.is_file()) else {
            continue;
        };
        let file = file.to_string_lossy().into_owned();
        if let Some(id) = form.add_file(name, file, about.len()) {
            taken.push((id, path));
        }
    }
    taken
}

impl FormEvent {
    /// Olayı forma işler. Uygulamaya kalan işi ve çalıştırılacak görevi verir; görev, odağı hatalı
    /// alana götürür.\
    /// Works the event into the form. Gives the work left to the app and the task to run; the task
    /// takes the focus to the wrong field.
    pub fn apply<T: Send + 'static>(self, form: &mut Form) -> (Option<FormAnswer>, Task<T>) {
        let id = self.form;
        let go = |name: &str| focus(field_id(&id, name));
        let mut answer = None;
        match self.what {
            What::Edit(name, input) => {
                form.edit(name, input);
            }
            What::Enter(name) => form.enter(name),
            What::Leave(name) => form.leave(name),
            What::Tick(name, on) => form.tick(name, on),
            What::Choose(name, one) => form.choose(name, one.as_deref()),
            What::Toggle(name, one) => form.toggle(name, &one),
            What::ChooseAll(name, all) => form.choose_all(name, all),
            What::Slide(name, value) => form.slide(name, value),
            What::Moment(name, moment) => match moment {
                Moment::Typed(input) => {
                    form.edit(name, input);
                }
                Moment::Day(day) => form.pick_day(name, day),
                Moment::Time(time) => form.pick_time(name, time),
                Moment::Clear => form.write(name, ""),
            },
            What::File(name, FileEvent::Choose) => {
                if let Kind::Files(rule, count) = form.field(name).kind() {
                    answer = Some(FormAnswer::Choose {
                        name,
                        many: count.largest() != Some(1),
                        kinds: rule.extensions(),
                    });
                }
            }
            What::File(name, FileEvent::Dropped(paths)) => {
                let taken = add_files(form, name, paths);
                answer = (!taken.is_empty()).then_some(FormAnswer::Added(taken));
            }
            What::File(name, FileEvent::Remove(file)) => {
                form.remove_file(name, file);
                return (None, go(name));
            }
            What::File(_, FileEvent::Retry(file)) => answer = Some(FormAnswer::Retry(file)),
            What::Submit if !form.is_last_step() => {
                if let Err(name) = form.next_step() {
                    return (None, go(name));
                }
            }
            What::Submit => match form.submit() {
                Submit::Ready(values) => answer = Some(FormAnswer::Save(values)),
                Submit::Wrong(name) => return (None, go(name)),
                Submit::Busy => {}
            },
            What::Continue => form.continue_draft(),
            What::Drop => form.drop_draft(),
            What::Back => form.back(),
        }
        (answer, Task::none())
    }
}

fn field_id(form: &str, name: &str) -> Id {
    Id::from(format!("{form}-{name}"))
}

type OnEvent<'a, Message> = Rc<dyn Fn(FormEvent) -> Message + 'a>;
type Explain<'a> = Rc<dyn Fn(Error) -> Option<String> + 'a>;

/// Formu ekrana çizer. Formu uygulama tutar; olaylar `on_event` ile gelir ve
/// [`FormEvent::apply`] ile işlenir.\
/// Draws the form on the screen. The app holds the form; events come through `on_event` and are
/// worked in with [`FormEvent::apply`].
///
/// ```
/// use iced::{Element, Task};
/// use turevia_desktop::{FormAnswer, FormEvent, FormView, Ui};
/// use turevia_form::Form;
/// use turevia_messages::Words;
///
/// #[derive(Debug, Clone)]
/// enum Message {
///     Form(FormEvent),
/// }
///
/// fn view<'a>(ui: &'a Ui, form: &'a Form) -> Element<'a, Message> {
///     let words = Words::of(&ui.locale);
///     let view = FormView::new(ui, form, "person", Message::Form);
///     let fields = view.fields([
///         view.field("name", words.full_name),
///         view.field("email", words.email).help(words.reset_detail),
///     ]);
///     ui.column(vec![fields.into(), view.submit(words.save)]).into()
/// }
///
/// fn update(form: &mut Form, message: Message) -> Task<Message> {
///     let Message::Form(event) = message;
///     let (answer, task) = event.apply(form);
///     if let Some(FormAnswer::Save(values)) = answer {
///         println!("{:?}", values.text("name"));
///         form.finish(true);
///     }
///     task
/// }
/// ```
pub struct FormView<'a, Message> {
    ui: Ui,
    form: &'a Form,
    id: Arc<str>,
    on_event: OnEvent<'a, Message>,
    explain: Option<Explain<'a>>,
}

impl<'a, Message: Clone + 'a> FormView<'a, Message> {
    /// Formu, pencerede tek olan kimliğiyle kurar.\
    /// Sets up the form with its identity, unique in the window.
    pub fn new(
        ui: &Ui,
        form: &'a Form,
        id: impl Into<Arc<str>>,
        on_event: impl Fn(FormEvent) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            form,
            id: id.into(),
            on_event: Rc::new(on_event),
            explain: None,
        }
    }

    /// Uygulamanın kendi hata kodlarının cümlesi; `None` verirse hazır cümle kullanılır.\
    /// The sentence for the app's own error codes; the ready one is used if it gives `None`.
    #[must_use]
    pub fn explain(mut self, explain: impl Fn(Error) -> Option<String> + 'a) -> Self {
        self.explain = Some(Rc::new(explain));
        self
    }

    fn message(&self, what: What) -> Message {
        (self.on_event)(FormEvent {
            form: Arc::clone(&self.id),
            what,
        })
    }

    /// Alanın türü.\
    /// The kind of the field.
    pub(crate) fn kind(&self, name: &str) -> &Kind {
        self.form.field(name).kind()
    }

    /// Formun bir alanı: türüne uygun kutusu, açıklaması ve hatasıyla.\
    /// A field of the form with the box that fits its kind, its explanation and its error.
    pub fn field(&self, name: &'static str, label: impl Into<String>) -> FormField<'a, Message> {
        let kind = self.form.field(name).kind();
        let on_event = Rc::clone(&self.on_event);
        let explain = self.explain.as_ref();
        FormField {
            form: self.form,
            own: Shape::new(
                &self.ui, self.form, &self.id, on_event, explain, name, label,
            ),
            wide: kind.is_wide(),
        }
    }

    /// Alanları genişliğe göre sütunlara dizer.\
    /// Lays the fields out in columns that depend on the width.
    pub fn fields(
        &self,
        fields: impl IntoIterator<Item = FormField<'a, Message>>,
    ) -> Grid<'a, Message> {
        let grid = Grid::empty(&self.ui).foot(size::GAP * 1.5);
        fields.into_iter().fold(grid, |grid, field| {
            let wide = field.wide;
            grid.add(field, wide)
        })
    }

    /// Adımların listesi; bulunulan ve biten adım belli olur.\
    /// The list of steps; the current and the finished ones can be told apart.
    #[must_use]
    pub fn steps(&self, names: &[String]) -> Element<'a, Message> {
        let (ui, now) = (&self.ui, self.form.step());
        let (words, colors) = (Words::of(&ui.locale), *ui.colors());
        let mut items = Vec::new();
        for (index, name) in names.iter().enumerate() {
            let (done, current) = (index < now, index == now);
            let (ground, edge, ink) = if current {
                (colors.accent, colors.accent, colors.on_accent)
            } else {
                (colors.background, colors.control, colors.muted)
            };
            let number: Element<'a, Message> = if done {
                ui.sized_icon(Icon::Check, paint(colors.accent), 16.0)
            } else {
                ui.text((index + 1).to_string()).color(paint(ink)).into()
            };
            let mark = container(number).center(28).style(move |_| {
                container::background(paint(ground)).border(Border {
                    color: paint(edge),
                    width: 1.0,
                    radius: 14.0.into(),
                })
            });
            let label = if current {
                ui.strong_text(name.clone())
            } else {
                ui.muted(name.clone())
            };
            let told = if done {
                format!("{name}, {}", words.done)
            } else {
                name.clone()
            };
            let row = ui.row(vec![mark.into(), label.into()]);
            let mut part = Part::new(Role::ListItem, told, row);
            part.facts.selected = Some(current);
            items.push(part.into());
        }
        let number = |value| i64::try_from(value).unwrap_or(i64::MAX);
        let told = [
            ("step", number(now + 1).into()),
            ("count", number(self.form.step_count()).into()),
        ];
        let told = fill(words.step, &ui.locale, &told);
        let list = ui.row(items).wrap().spacing(size::GAP * 2.0);
        ui.column(vec![
            Part::new(Role::List, words.path, list).into(),
            Part::new(Role::Status, told, space()).live().into(),
        ])
        .spacing(0)
        .into()
    }

    /// Gönderme düğmesi. Son adımda değilse sonraki adıma geçer; `label` son adımda yazar.\
    /// The submit button. If it is not on the last step, it goes to the next one; `label` is
    /// written on the last step.
    pub fn submit(&self, label: impl Into<String>) -> Element<'a, Message> {
        self.submit_button(label).into()
    }

    pub(crate) fn submit_button(&self, label: impl Into<String>) -> Button<'a, Message> {
        let label = if self.form.is_last_step() {
            label.into()
        } else {
            Words::of(&self.ui.locale).next.to_owned()
        };
        Button::new(&self.ui, label)
            .kind(ButtonKind::Primary)
            .busy(self.form.is_sending())
            .on_press(self.message(What::Submit))
    }

    /// Önceki açılıştan kalan taslağı bildiren şerit: kullanıcı sürdürür veya boş başlar. Sunulan
    /// taslak yoksa görünmez.\
    /// The strip that tells of the draft left from the last time: the user continues it or starts
    /// empty. It is not shown if no draft is offered.
    ///
    /// Taslak, form kurulunca [`Form::offer_draft`] ile sunulur ve her olaydan sonra
    /// [`Form::draft`] ile alınıp saklanır:\
    /// The draft is offered with [`Form::offer_draft`] when the form is set up, and taken with
    /// [`Form::draft`] and kept after each event:
    ///
    /// ```
    /// use iced::Task;
    /// use turevia_desktop::{FileStore, FormEvent};
    /// use turevia_form::Form;
    /// use turevia_shell::Store;
    ///
    /// fn open(form: &mut Form, store: &FileStore) {
    ///     form.offer_draft(store.read_draft("person").as_deref());
    /// }
    ///
    /// fn update(form: &mut Form, store: &FileStore, event: FormEvent) -> Task<FormEvent> {
    ///     let (_answer, task) = event.apply(form);
    ///     store.write_draft("person", form.draft().as_deref());
    ///     task
    /// }
    /// ```
    #[must_use]
    pub fn draft(&self) -> Option<Element<'a, Message>> {
        if !self.form.has_draft() {
            return None;
        }
        let (ui, words) = (&self.ui, Words::of(&self.ui.locale));
        let drop = Button::new(ui, words.draft_drop).on_press(self.message(What::Drop));
        let go = Button::new(ui, words.draft_continue)
            .kind(ButtonKind::Primary)
            .on_press(self.message(What::Continue));
        let buttons = ui.row(vec![drop.into(), go.into()]);
        Some(ui.alert(Tone::Info, words.draft_found, Some(buttons.into())))
    }

    /// Önceki adıma dönen düğme; ilk adımda görünmez.\
    /// The button that goes back to the step before; it is not shown on the first step.
    #[must_use]
    pub fn back(&self) -> Option<Element<'a, Message>> {
        let label = Words::of(&self.ui.locale).back;
        let button = Button::new(&self.ui, label).on_press(self.message(What::Back));
        (self.form.step() > 0).then(|| button.into())
    }
}

/// Formun bir alanı. [`FormView::field`] ile kurulur.\
/// A field of the form. It is made with [`FormView::field`].
pub struct FormField<'a, Message> {
    form: &'a Form,
    own: Shape<'a, Message>,
    wide: bool,
}

/// Alanın, formdan ayrı duran bilgileri; formu yalnız çizerken gerekir.\
/// What a field knows apart from the form; the form is needed only while drawing.
pub(crate) struct Shape<'a, Message> {
    ui: Ui,
    id: Arc<str>,
    on_event: OnEvent<'a, Message>,
    name: &'static str,
    naming: Naming,
    options: Options,
    widget: Widget,
    unit: Option<String>,
    marked: bool,
    empty_row: bool,
    empty_text: Option<String>,
}

impl<Message> FormField<'_, Message> {
    /// Kutunun altındaki açıklama.\
    /// The explanation below the box.
    #[must_use]
    pub fn help(mut self, text: impl Into<String>) -> Self {
        self.own.naming = self.own.naming.help(text);
        self
    }

    /// Seçim alanının seçenekleri: kısa adı ve ekrandaki yazısı.\
    /// The options of a choice field: the short name and the text on the screen.
    #[must_use]
    pub fn options(mut self, options: Options) -> Self {
        self.own.options = options;
        self
    }

    /// Seçim alanının parçası; verilmezse türüne göre seçilir.\
    /// The part of a choice field; if it is not given it is chosen by the kind.
    #[must_use]
    pub fn widget(mut self, widget: Widget) -> Self {
        self.own.widget = widget;
        self
    }

    /// Açılan seçim listesinin başında seçimi kaldıran boş satır bulunsun mu? Verilmezse bulunur.\
    /// Should the drop-down list start with an empty row that removes the choice? It does if this is
    /// not given.
    #[must_use]
    pub fn empty_row(mut self, shown: bool) -> Self {
        self.own.empty_row = shown;
        self
    }

    /// Açılan seçim listesinde seçim yokken görünen metin. Verilmezse “Seçin” yazar.\
    /// The text shown in the drop-down list while nothing is chosen. “Choose” if it is not given.
    #[must_use]
    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.own.empty_text = Some(text.into());
        self
    }

    /// Değerin yanında duran birim, örneğin `%`.\
    /// The unit next to the value, for example `%`.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.own.unit = Some(unit.into());
        self
    }

    /// Zorunlu değilse etiketinde “isteğe bağlı” yazsın mı?\
    /// If it is not required, should “optional” be written in its label?
    #[must_use]
    pub fn marked(mut self, marked: bool) -> Self {
        self.own.marked = marked;
        self
    }

    /// Bütün satırı kaplasın mı? Verilmezse uzun metin, IBAN, dosya ve çoklu seçim kaplar.\
    /// Should it take the whole row? If it is not given, long text, an IBAN, files and a
    /// multiple choice do.
    #[must_use]
    pub fn wide(mut self, wide: bool) -> Self {
        self.wide = wide;
        self
    }
}

impl<'a, Message: Clone + 'a> From<FormField<'a, Message>> for Element<'a, Message> {
    fn from(field: FormField<'a, Message>) -> Self {
        field.own.draw(field.form)
    }
}

impl<'a, Message: Clone + 'a> Shape<'a, Message> {
    pub(crate) fn new(
        ui: &Ui,
        form: &Form,
        id: &Arc<str>,
        on_event: OnEvent<'a, Message>,
        explain: Option<&Explain<'a>>,
        name: &'static str,
        label: impl Into<String>,
    ) -> Self {
        let error = form.error(name).map(|error| {
            let own = explain.and_then(|explain| explain(error));
            let ready = || Messages::of(&ui.locale).text(&error, &ui.locale);
            own.or_else(ready)
                .unwrap_or_else(|| error.code.id().to_owned())
        });
        Self {
            ui: *ui,
            id: Arc::clone(id),
            on_event,
            name,
            naming: Naming::new(label)
                .error(error)
                .id(field_id(id, name))
                .locked(form.is_sending()),
            options: Vec::new(),
            widget: Widget::default(),
            unit: None,
            marked: !matches!(form.field(name).kind(), Kind::Slider(_)),
            empty_row: true,
            empty_text: None,
        }
    }

    /// Zorunlu olup olmadığı yazılmaz.\
    /// Whether it is required is not written.
    pub(crate) fn unmarked(mut self) -> Self {
        self.marked = false;
        self
    }

    pub(crate) fn draw(self, form: &Form) -> Element<'a, Message> {
        let own = self;
        let (ui, name) = (&own.ui, own.name);
        let field = form.field(name);
        let naming = if own.marked {
            own.naming.required(field.is_required())
        } else {
            own.naming
        };
        let (id, on_event) = (own.id, own.on_event);
        let send = move |what| {
            on_event(FormEvent {
                form: Arc::clone(&id),
                what,
            })
        };
        let submit = send(What::Submit);
        let watch = send.clone();
        let edit = {
            let send = send.clone();
            move |input| send(What::Edit(name, input))
        };
        let choose = {
            let send = send.clone();
            move |one| send(What::Choose(name, one))
        };
        let (options, chosen) = (own.options, form.chosen(name));
        let one = chosen.first().map(String::as_str);
        let content: Element<'a, Message> = match field.kind() {
            Kind::Checkbox => {
                let change = move |on| send(What::Tick(name, on));
                let checkbox = Checkbox::new(ui, &naming, form.is_on(name), change);
                if own.widget == Widget::Switch {
                    checkbox.switch().into()
                } else {
                    checkbox.into()
                }
            }
            Kind::Choice => match own.widget {
                Widget::Radios => {
                    let choose = move |one| choose(Some(one));
                    Radios::new(ui, &naming, options, one, choose).into()
                }
                Widget::Search => SearchSelect::new(ui, &naming, options, one, choose)
                    .on_submit(submit)
                    .into(),
                _ => {
                    let list = Select::new(ui, &naming, options, one, choose);
                    let list = list.empty_row(own.empty_row);
                    match own.empty_text {
                        Some(text) => list.empty_text(text).into(),
                        None => list.into(),
                    }
                }
            },
            Kind::Choices(_) => {
                let every = send.clone();
                let change = move |all| every(What::ChooseAll(name, all));
                match own.widget {
                    Widget::Search => {
                        SearchChecks::new(ui, &naming, options, chosen, change).into()
                    }
                    Widget::Transfer => Transfer::new(ui, &naming, options, chosen, change).into(),
                    _ => {
                        let toggle = move |one| send(What::Toggle(name, one));
                        Checks::new(ui, &naming, options, chosen, toggle).into()
                    }
                }
            }
            Kind::Files(..) => {
                let on_event = move |event| send(What::File(name, event));
                FilePicker::new(ui, &naming, form.files(name), on_event).into()
            }
            Kind::Slider(slider) => {
                let slide = move |value| send(What::Slide(name, value));
                let mut range = Range::new(ui, &naming, *slider, form.position(name), slide);
                if let Some(unit) = own.unit {
                    range = range.unit(unit);
                }
                range.into()
            }
            Kind::Color => {
                let value = form.value(name);
                let color = match &value {
                    Some(turevia_form::Value::Text(color)) => Some(color.as_str()),
                    _ => None,
                };
                ColorBox::new(ui, &naming, form.input(name), color, edit)
                    .on_submit(submit)
                    .into()
            }
            kind @ (Kind::Date(_) | Kind::DateTime(_) | Kind::Time(_)) => {
                let change = move |moment| send(What::Moment(name, moment));
                let mut dates = DateBox::new(ui, &naming, form.input(name), change);
                if let Some(limits) = kind.days() {
                    dates = dates.day(form.day(name), limits);
                }
                if !matches!(kind, Kind::Date(_)) {
                    dates = dates.time(form.time(name));
                }
                dates.on_submit(submit).into()
            }
            Kind::LongText(_) => LongText::new(ui, &naming, form.text(name), edit).into(),
            Kind::Password(_) => PasswordBox::new(ui, &naming, form.input(name), edit)
                .on_submit(submit)
                .into(),
            kind => {
                let mut text = TextBox::new(ui, &naming, form.input(name), edit).on_submit(submit);
                if matches!(kind, Kind::Number(_) | Kind::Money(_)) {
                    text = text.number();
                }
                if let Kind::Money(rule) = kind {
                    text = text.sign(rule.currency().symbol);
                }
                if let Some(unit) = own.unit {
                    text = text.unit(unit);
                }
                text.into()
            }
        };
        let id = naming.id.clone().expect("formun verdiği kimlik");
        Watch::new(id, content, move |inside| {
            watch(if inside {
                What::Enter(name)
            } else {
                What::Leave(name)
            })
        })
        .into()
    }
}

impl Ui {
    /// Salt okunur bölüm: etiketler ve değerleri. Boş değerin yerinde “Boş” yazar.\
    /// A read-only section: labels and their values. “Empty” is written in place of an empty
    /// value.
    #[must_use]
    pub fn details<'a, Message: Clone + 'a>(
        &self,
        rows: impl IntoIterator<Item = (String, String)>,
    ) -> Element<'a, Message> {
        const LABEL: f32 = 128.0;
        let empty = Words::of(&self.locale).empty;
        let rows = rows.into_iter().map(|(label, value)| {
            let nothing = value.trim().is_empty();
            let value = if nothing { empty.to_owned() } else { value };
            let name = format!("{label}: {value}");
            let words = if nothing {
                self.muted(value)
            } else {
                self.text(value)
            };
            let row = self.row(vec![
                self.leaned(self.muted(label), LABEL).into(),
                self.leaned(words, iced::Length::Fill).into(),
            ]);
            Part::new(Role::ListItem, name, row.spacing(size::GAP * 2.0)).into()
        });
        Part::new(Role::List, "", self.column(rows.collect())).into()
    }
}
