use std::time::Duration;

use leptos::context::Provider;
use leptos::ev::FocusEvent;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_form::{Form, Kind, Submit, Values, Widget};
use turevia_locale::fill;
use turevia_messages::{Messages, Words};
use turevia_theme::{ButtonKind, Icon, Tone};
use turevia_validation::{Error, Input};
use web_sys::{HtmlElement, Node};

use crate::choice::Options;
use crate::search_list::left;
use crate::{
    Alert, Button, CalendarButton, CalendarButtonProps, Checkbox, Checks, ColorBox, FieldFrame,
    FilePicker, FilePickerProps, IconView, Radios, Range, SearchChecks, SearchSelect, Select,
    TextBox, Transfer, text, use_locale, use_store,
};

/// `FormView` içindeki form.\
/// The form inside `FormView`.
#[derive(Clone, Copy)]
struct Current {
    id: StoredValue<String>,
    form: RwSignal<Form>,
    explain: Option<Callback<Error, Option<String>>>,
}

fn current() -> Current {
    use_context().expect("form parçası `FormView` içinde durmalı")
}

/// Alanları, adımları ve gönderme düğmesini taşıyan form. Dili `ThemeRoot`tan alır.\
/// The form that holds the fields, the steps and the submit button. It takes its language from
/// `ThemeRoot`.
///
/// Son adımda değilse gönderme düğmesi sonraki adıma geçer.\
/// If it is not on the last step, the submit button goes to the next one.
///
/// Gönderilince alanlar denetlenir. Hata varsa klavye odağı ilk hatalı alana gider, yoksa
/// `on_submit` değerleri alır. Kayıt bitince sonucu `Form::finish` ile bildirin; form o zamana
/// kadar kilitli kalır.\
/// The fields are checked when the form is submitted. If there is an error, the keyboard focus goes
/// to the first wrong field; otherwise `on_submit` receives the values. When saving ends, report
/// the result with `Form::finish`; the form stays locked until then.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_form::{Field, Form, Values};
/// use turevia_locale::Locale;
/// use turevia_messages::Words;
/// use turevia_theme::ButtonKind;
/// use turevia_web::{Actions, Button, FormField, FormView, text};
///
/// #[component]
/// fn Join() -> impl IntoView {
///     let form = RwSignal::new(Form::new(Locale::ENGLISH, [Field::email("email").required()]));
///     view! {
///         <FormView id="join" form on_submit=move |values: Values| {
///             let _email = values.text("email");
///             form.update(|form| form.finish(true));
///         }>
///             <FormField name="email" label=text(|w: &Words| w.email) />
///             <Actions>
///                 <Button label=text(|w: &Words| w.save) kind=ButtonKind::Primary submit=true />
///             </Actions>
///         </FormView>
///     }
/// }
/// ```
#[component]
pub fn FormView(
    /// Formun sayfada tek olan kimliği. Kutunun kimliği `kimlik-alan` olur.\
    /// The identity of the form, unique on the page. The identity of a box is `identity-field`.
    #[prop(into)]
    id: String,
    /// Formun durumu.\
    /// The state of the form.
    form: RwSignal<Form>,
    /// Bütün alanlar doğru olunca değerleri alır. Kayıt bitince `Form::finish` çağrılır.\
    /// Takes the values once all fields are right. `Form::finish` is called when saving ends.
    #[prop(into)]
    on_submit: Callback<Values>,
    /// Uygulamanın kendi hata kodlarının cümlesi; `None` verirse hazır cümle kullanılır.\
    /// The sentence for the app's own error codes; the ready one is used if it gives `None`.
    #[prop(optional, into)]
    explain: Option<Callback<Error, Option<String>>>,
    /// Yarım kalan formun saklanacağı ad; verilmezse form saklanmaz. Saklanan bir taslak varsa
    /// formun başında kullanıcıya sorulur. Kayıt düzenleyen formda ad, kaydın kısa adını da
    /// içermelidir.\
    /// The name under which the unfinished form is kept; it is not kept if it is not given. If there
    /// is a kept draft, the user is asked at the top of the form. In a form that edits a record the
    /// name must also have the short name of the record.
    #[prop(optional, into)]
    draft: Option<String>,
    /// Alanlar ve düğmeler.\
    /// The fields and buttons.
    children: Children,
) -> impl IntoView {
    let locale = use_locale();
    form.update_untracked(|form| form.change_locale(locale.get_untracked()));
    Effect::new(move |_| {
        let locale = locale.get();
        if form.with_untracked(|form| *form.locale() != locale) {
            form.update(|form| form.change_locale(locale));
        }
    });
    if let Some(name) = draft {
        let store = use_store();
        Effect::new(move |before: Option<Option<String>>| {
            if before.is_none()
                && let Some(kept) = store.read_draft(&name)
            {
                form.update(|form| form.offer_draft(Some(&kept)));
            }
            let now = form.with(Form::draft);
            if before.is_some_and(|before| before != now) {
                store.write_draft(&name, now.as_deref());
            }
            now
        });
    }
    let id = StoredValue::new(id);
    let press = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let last = form.with_untracked(Form::is_last_step);
        if !last {
            if let Some(Err(name)) = form.try_update(Form::next_step) {
                focus_later(id, name);
            }
            return;
        }
        match form.try_update(Form::submit) {
            Some(Submit::Ready(values)) => on_submit.run(values),
            Some(Submit::Wrong(name)) => focus_later(id, name),
            _ => {}
        }
    };
    view! {
        <form class="tv-form" novalidate on:submit=press>
            <Show when=move || form.with(Form::has_draft)>
                <Alert tone=Tone::Info text=text(|w: &Words| w.draft_found)>
                    <Button
                        label=text(|w: &Words| w.draft_drop)
                        on_press=move || form.update(Form::drop_draft)
                    />
                    <Button
                        label=text(|w: &Words| w.draft_continue)
                        kind=ButtonKind::Primary
                        on_press=move || form.update(Form::continue_draft)
                    />
                </Alert>
            </Show>
            <Provider value=Current { id, form, explain }>{children()}</Provider>
        </form>
    }
}

/// Sayfa yeni hâline gelince alanın kutusuna odaklanır.\
/// Focuses the box of the field once the page has its new state.
pub(crate) fn focus_later(id: StoredValue<String>, name: &'static str) {
    let id = id.with_value(|id| format!("{id}-{name}"));
    set_timeout(
        move || {
            let Some(item) = document().get_element_by_id(&id) else {
                return;
            };
            let inside = "input:checked, input, select, button";
            let item = if item.matches("input, select, textarea").unwrap_or(false) {
                Some(item)
            } else {
                item.query_selector(inside).ok().flatten()
            };
            if let Some(item) = item.and_then(|item| item.dyn_into::<HtmlElement>().ok()) {
                let _ = item.focus();
            }
        },
        Duration::ZERO,
    );
}

/// Formun bir alanı: etiketi, türüne uygun kutusu, açıklaması ve hatası.\
/// A field of the form: its label, the box that fits its kind, its explanation and its error.
#[component]
pub fn FormField(
    /// Alanın formdaki adı.\
    /// The name of the field in the form.
    name: &'static str,
    /// Etiketi.\
    /// Its label.
    #[prop(into)]
    label: Signal<String>,
    /// Zorunlu değilse etiketinde “isteğe bağlı” yazsın mı?\
    /// If it is not required, should “optional” be written in its label?
    #[prop(default = true)]
    marked: bool,
    /// Bütün satırı kaplasın mı? Verilmezse uzun metin, IBAN, dosya ve çoklu seçim kaplar.\
    /// Should it take the whole row? If it is not given, long text, an IBAN, files and multiple
    /// choice do.
    #[prop(optional)]
    wide: Option<bool>,
    /// Kutunun altındaki açıklama.\
    /// The explanation below the box.
    #[prop(optional, into)]
    help: MaybeProp<String>,
    /// Seçim alanının seçenekleri.\
    /// The options of a choice field.
    #[prop(optional, into)]
    options: Signal<Options>,
    /// Seçim alanının parçası.\
    /// The part of a choice field.
    #[prop(optional)]
    widget: Widget,
    /// Açılan seçim listesinin başında seçimi kaldıran boş satır bulunsun mu?\
    /// Should the drop-down list start with an empty row that removes the choice?
    #[prop(default = true)]
    empty_row: bool,
    /// Açılan seçim listesinde seçim yokken görünen metin. Verilmezse “Seçin” yazar.\
    /// The text shown in the drop-down list while nothing is chosen. “Choose” if it is not given.
    #[prop(optional, into)]
    empty_text: MaybeProp<String>,
    /// Yazının veya sürgü değerinin yanında duran birim. Parada kendiliğinden yazılır.\
    /// The unit next to the text or the slider's value. It is written by itself for money.
    #[prop(optional, into)]
    unit: MaybeProp<String>,
    /// Tarayıcının kendiliğinden dolduracağı bilgi: `given-name`, `new-password`.\
    /// What the browser fills in by itself: `given-name`, `new-password`.
    #[prop(optional, into)]
    autocomplete: MaybeProp<String>,
    /// Listeye giren her dosyanın sırasını ve kendisini alır; göndermek uygulamanın işidir.\
    /// Takes the number and the content of every file that enters the list; sending is the app's
    /// job.
    #[prop(optional, into)]
    on_file: Option<Callback<(u64, web_sys::File)>>,
    /// Gönderilemeyen dosya yeniden denenince yapılacak iş.\
    /// What to do when a file that could not be sent is tried again.
    #[prop(optional, into)]
    on_retry: Option<Callback<u64>>,
) -> impl IntoView {
    let Current { id, form, explain } = current();
    let locale = use_locale();
    let id = id.with_value(|id| format!("{id}-{name}"));
    let kind = form.with_untracked(|form| form.field(name).kind().clone());
    let is_required = form.with_untracked(|form| form.field(name).is_required());
    let locked = Signal::from(Memo::new(move |_| form.with(Form::is_sending)));
    let error = Memo::new(move |_| {
        let error = form.with(|form| form.error(name))?;
        let locale = locale.get();
        let own = explain.and_then(|explain| explain.run(error));
        let ready = || Messages::of(&locale).text(&error, &locale);
        Some(
            own.or_else(ready)
                .unwrap_or_else(|| error.code.id().to_owned()),
        )
    });
    let written = Memo::new(move |_| form.with(|form| form.text(name).to_owned()));
    let chosen = Memo::new(move |_| form.with(|form| form.chosen(name).to_vec()));
    let one = Signal::derive(move || chosen.get().into_iter().next());
    let edit = move |input: Input| {
        let now = form.try_update(|form| form.edit(name, input));
        now.unwrap_or_default()
    };
    let choose = move |one: Option<String>| form.update(|form| form.choose(name, one.as_deref()));
    let toggle = move |one: String| form.update(|form| form.toggle(name, &one));
    let long = matches!(kind, Kind::LongText(_));
    let secret = matches!(kind, Kind::Password(_));
    let is_checkbox = matches!(kind, Kind::Checkbox);
    let (keyboard, left_to_right) = (kind.keyboard(), kind.is_left_to_right());
    let usual = match kind {
        Kind::Email => Some("email"),
        Kind::Phone => Some("tel"),
        Kind::OneTimeCode(_) => Some("one-time-code"),
        Kind::CardNumber => Some("cc-number"),
        Kind::PostalCode => Some("postal-code"),
        _ => None,
    };
    let autocomplete =
        MaybeProp::derive(move || autocomplete.get().or_else(|| usual.map(str::to_owned)));
    let days = kind.days();
    let required = (marked && !matches!(kind, Kind::Slider(_))).then_some(is_required);
    let wide = wide.unwrap_or(kind.is_wide());
    let (list_id, group) = (format!("{id}-search"), id.clone());
    // Kutu çerçevenin içinde kurulur; dışarıda kurulsaydı kimliğini ve etiketini alamazdı.
    // The box is made inside the frame; made outside, it would not get its identity and label.
    let field = move || {
        match kind {
        Kind::Checkbox => {
            let checked = Signal::derive(move || form.with(|form| form.is_on(name)));
            let change = move |on| form.update(|form| form.tick(name, on));
            view! { <Checkbox label checked on_change=change switch=widget == Widget::Switch locked /> }
                .into_any()
        }
        Kind::Choice => match widget {
            Widget::Radios => view! {
                <Radios
                    name=group
                    options
                    selected=one
                    on_select=move |one| choose(Some(one))
                    locked
                />
            }
            .into_any(),
            Widget::Search => {
                view! { <SearchSelect id=list_id options selected=one on_select=choose locked /> }
                    .into_any()
            }
            _ => view! {
                <Select options selected=one on_select=choose locked empty_row empty_text />
            }
            .into_any(),
        },
        Kind::Choices(_) => match widget {
            Widget::Search => {
                view! { <SearchChecks id=list_id options selected=chosen on_toggle=toggle locked /> }
                    .into_any()
            }
            Widget::Transfer => {
                let change = move |all: Vec<String>| form.update(|form| form.choose_all(name, all));
                view! { <Transfer options selected=chosen on_change=change locked /> }.into_any()
            }
            _ => view! { <Checks options selected=chosen on_toggle=toggle locked /> }.into_any(),
        },
        Kind::Files(rule, count) => {
            let files = Memo::new(move |_| form.with(|form| form.files(name).to_vec()));
            let add = move |all: Vec<web_sys::File>| {
                let mut taken = Vec::new();
                form.update(|form| {
                    form.clear_refused(name);
                    for file in all {
                        if let Some(id) = form.add_file(name, file.name(), file.size() as u64) {
                            taken.push((id, file));
                        }
                    }
                });
                if let Some(on_file) = on_file {
                    for file in taken {
                        on_file.run(file);
                    }
                }
            };
            let remove = move |id| form.update(|form| form.remove_file(name, id));
            let picker = FilePickerProps {
                label: MaybeProp::default(),
                files: files.into(),
                kinds: rule.extensions(),
                many: count.largest() != Some(1),
                on_add: Callback::new(add),
                on_remove: Callback::new(remove),
                on_retry,
                locked,
            };
            FilePicker(picker).into_any()
        }
        Kind::Slider(slider) => {
            let value = Signal::derive(move || form.with(|form| form.position(name)));
            let change = move |value| form.update(|form| form.slide(name, value));
            view! { <Range slider value on_change=change unit /> }.into_any()
        }
        Kind::Color => {
            let color = Signal::derive(move || {
                form.with(|form| form.values().text(name).map(str::to_owned))
            });
            view! { <ColorBox value=written color on_edit=edit locked /> }.into_any()
        }
        Kind::Money(rule) => {
            let symbol = rule.currency().symbol;
            view! { <TextBox value=written on_edit=edit keyboard sign=symbol unit locked /> }.into_any()
        }
        Kind::Date(_) | Kind::DateTime(_) | Kind::Time(_) => {
            let selected = Signal::derive(move || form.with(|form| form.day(name)));
            let time = Signal::derive(move || form.with(|form| form.time(name)));
            let pick_day = move |day| form.update(|form| form.pick_day(name, day));
            let pick_time = move |time| form.update(|form| form.pick_time(name, time));
            let button = CalendarButtonProps {
                selected,
                limits: days.unwrap_or_default(),
                on_select: days.map(|_| Callback::new(pick_day)),
                time,
                on_time: (!matches!(kind, Kind::Date(_))).then(|| Callback::new(pick_time)),
                on_clear: Some(Callback::new(move |()| form.update(|form| form.write(name, "")))),
                disabled: locked,
            };
            view! {
                <TextBox value=written on_edit=edit locked>
                    {CalendarButton(button)}
                </TextBox>
            }
            .into_any()
        }
        _ => view! {
            <TextBox
                value=written
                on_edit=edit
                keyboard
                left_to_right
                secret
                long
                autocomplete
                unit
                locked
            />
        }
        .into_any(),
    }
    };
    let label = MaybeProp::derive(move || (!is_checkbox).then(|| label.get()));
    view! {
        <div
            class="tv-cell"
            class:tv-wide=wide
            on:focusin=move |event| {
                if came(&event) {
                    form.update(|form| form.enter(name));
                }
            }
            on:focusout=move |event| {
                if left(&event) {
                    form.update(|form| form.leave(name));
                }
            }
        >
            <FieldFrame id label help error=error required>
                {field()}
            </FieldFrame>
        </div>
    }
    .into_any()
}

/// Odak, olayı dinleyen öğenin dışından mı geldi?\
/// Did the focus come from outside the item that listens to the event?
fn came(event: &FocusEvent) -> bool {
    let inside = event
        .current_target()
        .and_then(|one| one.dyn_into::<Node>().ok());
    let before = event
        .related_target()
        .and_then(|one| one.dyn_into::<Node>().ok());
    !inside.is_some_and(|inside| before.is_some() && inside.contains(before.as_ref()))
}

/// Adımların listesi; bulunulan ve biten adım belli olur.\
/// The list of steps; the current and the finished ones can be told apart.
#[component]
pub fn FormSteps(
    /// Adımların adları, sırayla.\
    /// The names of the steps, in order.
    #[prop(into)]
    names: Signal<Vec<String>>,
) -> impl IntoView {
    let Current { form, .. } = current();
    let (locale, step) = (use_locale(), Memo::new(move |_| form.with(Form::step)));
    let row = move |index: usize| {
        let done = move || index < step.get();
        view! {
            <li
                class=move || if done() { "tv-step tv-done" } else { "tv-step" }
                aria-current=move || (index == step.get()).then_some("step")
            >
                <span class="tv-step-mark">
                    {move || {
                        if done() {
                            view! {
                                <IconView icon=Icon::Check />
                                <span class="tv-hidden">{Words::of(&locale.get()).done}</span>
                            }
                                .into_any()
                        } else {
                            (index + 1).to_string().into_any()
                        }
                    }}
                </span>
                <span dir="auto">{move || names.with(|names| names.get(index).cloned())}</span>
            </li>
        }
    };
    let told = move || {
        let (locale, number) = (locale.get(), |value| {
            i64::try_from(value).unwrap_or(i64::MAX)
        });
        let count = number(form.with(Form::step_count));
        let values = [
            ("step", number(step.get() + 1).into()),
            ("count", count.into()),
        ];
        fill(Words::of(&locale).step, &locale, &values)
    };
    view! {
        <ol class="tv-steps">
            <For each=move || 0..names.with(Vec::len) key=|index| *index children=row />
        </ol>
        <span class="tv-hidden" role="status">
            {told}
        </span>
    }
}

/// Formun yalnız sırası gelince görünen bölümü.\
/// The part of the form shown only when its turn comes.
#[component]
pub fn FormStep(
    /// Kaçıncı adım olduğu, 0'dan başlar.\
    /// Which step it is, starting from 0.
    index: usize,
    /// Adımın alanları.\
    /// The fields of the step.
    children: Children,
) -> impl IntoView {
    let Current { form, .. } = current();
    view! {
        <div class="tv-form tv-step-fields" hidden=move || form.with(Form::step) != index>
            {children()}
        </div>
    }
}

/// Salt okunur bölüm: etiketler ve değerleri.\
/// A read-only section: labels and their values.
#[component]
pub fn Details(
    /// Etiketler ve değerler. Boş değerin yerinde “Boş” yazar.\
    /// The labels and values. “Empty” is written in place of an empty value.
    #[prop(into)]
    rows: Signal<Vec<(String, String)>>,
) -> impl IntoView {
    let locale = use_locale();
    view! {
        <dl class="tv-details">
            {move || {
                let empty = Words::of(&locale.get()).empty;
                rows.get()
                    .into_iter()
                    .map(|(label, value)| {
                        let nothing = value.trim().is_empty();
                        let value = if nothing { empty.to_owned() } else { value };
                        view! {
                            <div>
                                <dt dir="auto">{label}</dt>
                                <dd dir="auto" class=if nothing { "tv-value tv-nothing" } else { "tv-value" }>
                                    {value}
                                </dd>
                            </div>
                        }
                    })
                    .collect_view()
            }}
        </dl>
    }
}
