//! Belge akışları: belge ekleyip akış başlatma, süren akışlar, onay ve ret. Kayıtlar yalnız sayfada
//! saklanır.
//! Document flows: adding a document and starting a flow, the running flows, approval and rejection.
//! The records are kept only on the page.

use gallery_common::GalleryTexts;
use leptos::prelude::*;
use turevia::data::{Cell, Column, Row, Table};
use turevia::form::{Field, FileState, Form, Values};
use turevia::locale::{DateTime, Locale, Time, fill};
use turevia::messages::Words;
use turevia::screens::{Flow, FlowStep, StepKind};
use turevia::theme::{ButtonKind, Icon, Tone};
use turevia::validation::{CountRule, FileRule, TextRule};
use turevia::web::{
    Actions, Alert, Badge, Button, Card, Dialog, FlowEditor, FormField, FormView, Moment, Notice,
    Segments, TableView, Timeline, text, use_locale, use_notices,
};

use crate::app::Page;
use crate::tasks::{person, team};
use crate::work::{TODAY, at};

/// Uygulamayı kullanan kişi.
/// The person using the app.
const ME: &str = "Ada Brook";

type Say = fn(&GalleryTexts) -> &'static str;

#[derive(Clone)]
enum Name {
    Ready(Say),
    Typed(String),
}

impl Name {
    fn get(&self, texts: &GalleryTexts) -> String {
        match self {
            Self::Ready(name) => name(texts).to_owned(),
            Self::Typed(name) => name.clone(),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Act {
    Start,
    Pass,
    Return,
}

#[derive(Clone)]
struct Past {
    act: Act,
    who: String,
    at: DateTime,
    reason: Option<Name>,
}

#[derive(Clone)]
struct Paper {
    id: String,
    name: Name,
    author: &'static str,
    flow: Flow,
    past: Vec<Past>,
}

/// Belgelerin saklandığı ve açık olanın bilindiği yer; sayfalar arasında kaybolmaz.
/// Where the documents are kept and the open one is known; it is not lost between pages.
#[derive(Clone, Copy)]
pub struct Store {
    papers: RwSignal<Vec<Paper>>,
    opened: RwSignal<Option<String>>,
}

impl Store {
    pub fn new() -> Self {
        Self {
            papers: RwSignal::new(sample_papers()),
            opened: RwSignal::new(None),
        }
    }

    fn change(self, id: &str, change: impl FnOnce(&mut Paper)) {
        self.papers.update(|papers| {
            if let Some(paper) = papers.iter_mut().find(|paper| paper.id == id) {
                change(paper);
            }
        });
    }
}

fn step(id: &str, kind: StepKind, people: &[&str], days: u32) -> FlowStep {
    FlowStep {
        days,
        ..FlowStep::new(id, kind, people.iter().copied())
    }
}

/// Hazır akışlar.
/// The ready flows.
fn ready(kind: &str) -> Flow {
    use StepKind::{Approve, Inform, Review, Sign};
    match kind {
        "contract" => Flow::new([
            step("legal", Review, &["Deniz Kaya"], 5),
            FlowStep {
                everyone: true,
                back: Some("legal".to_owned()),
                ..step("sign", Sign, &[ME, "Grace Field"], 3)
            },
            step("tell", Inform, &["Lina Noor"], 0),
        ]),
        "invoice" => Flow::new([
            step("check", Approve, &["Omar Salim", "Lina Noor"], 2),
            step("tell", Inform, &[ME], 0),
        ]),
        _ => Flow::new([
            step("sales", Approve, &[ME], 1),
            step("finance", Review, &["Omar Salim", "Lina Noor"], 2),
            FlowStep {
                back: Some("finance".to_owned()),
                ..step("head", Sign, &["Grace Field"], 3)
            },
        ]),
    }
}

fn sample_papers() -> Vec<Paper> {
    let past = |act, who: &str, at| Past {
        act,
        who: who.to_owned(),
        at,
        reason: None,
    };
    let mut care = Paper {
        id: "care".to_owned(),
        name: Name::Ready(|t| t.paper_care),
        author: "Lina Noor",
        flow: ready("contract"),
        past: vec![
            past(Act::Pass, "Deniz Kaya", at(24, 16, 20)),
            past(Act::Start, "Lina Noor", at(23, 10, 0)),
        ],
    };
    care.flow.start();
    care.flow.approve("Deniz Kaya");
    let mut relocation = Paper {
        id: "move".to_owned(),
        name: Name::Ready(|t| t.paper_move),
        author: ME,
        flow: ready("offer"),
        past: vec![
            past(Act::Pass, ME, at(25, 9, 30)),
            past(Act::Start, ME, at(25, 9, 10)),
        ],
    };
    relocation.flow.start();
    relocation.flow.approve(ME);
    let mut bill = Paper {
        id: "bill".to_owned(),
        name: Name::Ready(|t| t.paper_bill),
        author: "Omar Salim",
        flow: ready("invoice"),
        past: vec![
            past(Act::Pass, "Lina Noor", at(22, 11, 5)),
            past(Act::Start, "Omar Salim", at(21, 14, 40)),
        ],
    };
    bill.flow.start();
    bill.flow.approve("Lina Noor");
    let mut returned = past(Act::Return, "Omar Salim", at(24, 13, 15));
    returned.reason = Some(Name::Ready(|t| t.paper_reason));
    let lesson = Paper {
        id: "lesson".to_owned(),
        name: Name::Ready(|t| t.paper_lesson),
        author: ME,
        flow: ready("offer"),
        past: vec![returned, past(Act::Start, ME, at(24, 9, 0))],
    };
    vec![care, relocation, lesson, bill]
}

/// Yeni kaydın anı. Örneklerin günü sabittir; her yeni kayıt bir dakika sonrasını alır.
/// The moment of a new record. The day of the examples is fixed; each new record takes the next
/// minute.
fn now(past: &[Past]) -> DateTime {
    let minute = u8::try_from(past.len().min(59)).unwrap_or(59);
    Time::new(15, minute).map_or_else(|| at(25, 15, 0), |time| DateTime::new(TODAY, time))
}

fn record(paper: &mut Paper, act: Act, reason: Option<Name>) {
    let at = now(&paper.past);
    let who = ME.to_owned();
    paper.past.insert(
        0,
        Past {
            act,
            who,
            at,
            reason,
        },
    );
}

fn state(flow: &Flow, texts: &GalleryTexts) -> (&'static str, &'static str, Tone) {
    if flow.is_finished() {
        ("done", texts.flow_approved, Tone::Success)
    } else if flow.is_started() {
        ("waiting", texts.pending, Tone::Info)
    } else {
        ("returned", texts.flow_returned, Tone::Warning)
    }
}

/// Belgenin beklediği, henüz yanıt vermemiş kişiler.
/// The people the document waits for, who have not answered yet.
fn waited(flow: &Flow) -> String {
    let people = flow.current().map(|step| step.people.as_slice());
    let people = people.unwrap_or_default().iter();
    let people = people.filter(|name| flow.waits_for(name));
    people.cloned().collect::<Vec<_>>().join(", ")
}

/// Belge akışlarının listesi; belgeye basınca akışı açılır.
/// The list of the document flows; pressing a document opens its flow.
#[component]
pub fn Flows(store: Store, go: Callback<Page>) -> impl IntoView {
    move || match store.opened.get() {
        Some(id) => view! { <PaperFlow store id /> }.into_any(),
        None => view! { <PaperList store go /> }.into_any(),
    }
}

#[component]
fn PaperList(store: Store, go: Callback<Page>) -> impl IntoView {
    let locale = use_locale();
    let table = RwSignal::new(Table::new([
        Column::text("paper"),
        Column::text("author"),
        Column::text("waits"),
        Column::choice("state"),
    ]));
    let heading = move |column: &'static str| {
        let texts = GalleryTexts::of(&locale.get());
        let heading = match column {
            "paper" => texts.flow_paper,
            "author" => texts.flow_author,
            "waits" => texts.flow_waits,
            _ => texts.state,
        };
        heading.to_owned()
    };
    let rows = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        let row = |paper: &Paper| {
            let (id, label, _) = state(&paper.flow, texts);
            let waited = waited(&paper.flow);
            let cells = [
                paper.name.get(texts).into(),
                paper.author.into(),
                (!waited.is_empty()).then_some(waited).into(),
                Cell::choice(id, label),
            ];
            Row::new(paper.id.clone(), cells)
        };
        store
            .papers
            .with(|papers| papers.iter().map(row).collect::<Vec<_>>())
    });
    let draw = move |(column, row): (&'static str, Row)| {
        let Some(Cell::Choice(id, label)) = row.cells.last().cloned() else {
            return None;
        };
        let tone = match id.as_str() {
            "done" => Tone::Success,
            "waiting" => Tone::Info,
            _ => Tone::Warning,
        };
        (column == "state").then(|| view! { <Badge label tone /> }.into_any())
    };
    view! {
        <TableView
            label=text(|t: &GalleryTexts| t.flows)
            table
            rows
            heading
            draw
            on_open=move |id| store.opened.set(Some(id))
        >
            <Button
                label=text(|t: &GalleryTexts| t.new_flow)
                icon=Icon::Add
                kind=ButtonKind::Primary
                on_press=move || go.run(Page::NewFlow)
            />
        </TableView>
    }
    .into_any()
}

/// Bir belgenin akışı: durumu, yanıt düğmeleri, noktaları ve geçmişi.
/// The flow of one document: its state, answer buttons, steps and history.
#[component]
fn PaperFlow(store: Store, id: String) -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let id = StoredValue::new(id);
    let first = store
        .papers
        .with_untracked(|all| all.iter().find(|one| one.id == id.get_value()).cloned());
    let Some(first) = first else {
        return ().into_any();
    };
    // Düzenleyici akışı kendi değerinde değiştirir; belge ondan güncellenir.
    // The editor changes the flow in its own value; the document is updated from it.
    let flow = RwSignal::new(first.flow.clone());
    Effect::new(move || {
        let flow = flow.get();
        store.change(&id.get_value(), |paper| paper.flow = flow);
    });
    let past = RwSignal::new(first.past.clone());
    let paper = StoredValue::new(first);
    let name = Signal::derive(move || {
        paper.with_value(|paper| paper.name.get(GalleryTexts::of(&locale.get())))
    });
    let keep = move |act: Act, reason: Option<Name>| {
        store.change(&id.get_value(), |own| {
            record(own, act, reason);
            past.set(own.past.clone());
        });
    };
    let done = move |label: Say| {
        let locale = locale.get_untracked();
        notices.show(Notice::success(label(GalleryTexts::of(&locale))));
    };
    let approve = move || {
        if flow.try_update(|flow| flow.approve(ME)) == Some(true) {
            keep(Act::Pass, None);
            done(|t| t.flow_approved);
        }
    };
    let rejecting = RwSignal::new(false);
    let reject = move |reason: String| {
        rejecting.set(false);
        if flow.try_update(|flow| flow.reject(ME)) == Some(true) {
            keep(Act::Return, Some(Name::Typed(reason)));
            done(|t| t.flow_returned);
        }
    };
    let again = move || {
        if flow.try_update(Flow::start) == Some(true) {
            keep(Act::Start, None);
        } else {
            let locale = locale.get_untracked();
            notices.show(Notice::error(GalleryTexts::of(&locale).flow_empty_step));
        }
    };
    let buttons = move || {
        let (waits, is_started) = flow.with(|flow| (flow.waits_for(ME), flow.is_started()));
        let is_own = paper.with_value(|paper| paper.author == ME);
        if waits {
            view! {
                <Button
                    label=text(|t: &GalleryTexts| t.reject)
                    icon=Icon::Reply
                    on_press=move || rejecting.set(true)
                />
                <Button
                    label=text(|t: &GalleryTexts| t.approve)
                    icon=Icon::Check
                    kind=ButtonKind::Primary
                    on_press=approve
                />
            }
            .into_any()
        } else if !is_started && is_own {
            view! {
                <Button
                    label=text(|t: &GalleryTexts| t.flow_again)
                    icon=Icon::Send
                    kind=ButtonKind::Primary
                    on_press=again
                />
            }
            .into_any()
        } else {
            ().into_any()
        }
    };
    let badge = move || {
        let texts = GalleryTexts::of(&locale.get());
        let (_, label, tone) = flow.with(|flow| state(flow, texts));
        view! { <Badge label tone /> }
    };
    let records = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        let one = |past: &Past| {
            let (icon, words, tone) = match past.act {
                Act::Start => (Icon::Send, texts.did_start, Tone::Info),
                Act::Pass => (Icon::Check, texts.did_pass, Tone::Success),
                Act::Return => (Icon::Reply, texts.did_return, Tone::Warning),
            };
            let moment = Moment::new(icon, words, past.at)
                .tone(tone)
                .person(person(&past.who));
            match &past.reason {
                Some(reason) => moment.comment(reason.get(texts)),
                None => moment,
            }
        };
        past.with(|past| past.iter().map(one).collect::<Vec<_>>())
    });
    view! {
        <div class="stack">
            <div class="row">
                <Button
                    label=text(|t: &GalleryTexts| t.flows)
                    icon=Icon::ChevronStart
                    kind=ButtonKind::Quiet
                    on_press=move || store.opened.set(None)
                />
            </div>
            <Card>
                <div class="work-bar">
                    <div class="flow-name">
                        <h2 dir="auto">{name}</h2>
                        {badge}
                    </div>
                    {buttons}
                </div>
            </Card>
            <FlowEditor
                label=name
                flow
                people=Signal::stored(team())
                start=name
                locked=Signal::derive(move || flow.with(Flow::is_finished))
            />
            <Card>
                <h2>{text(|t: &GalleryTexts| t.paper_past)}</h2>
                <Timeline records today=TODAY />
            </Card>
            <Dialog
                open=rejecting
                title=text(|t: &GalleryTexts| t.reject_title)
                on_close=move || rejecting.set(false)
            >
                <RejectForm on_reject=reject on_cancel=move || rejecting.set(false) />
            </Dialog>
        </div>
    }
    .into_any()
}

/// Reddin nedeni; nedensiz ret gönderilmez.
/// The reason for the rejection; a rejection without a reason is not sent.
#[component]
fn RejectForm(
    #[prop(into)] on_reject: Callback<String>,
    #[prop(into)] on_cancel: Callback<()>,
) -> impl IntoView {
    let locale = use_locale();
    let reason = Field::long_text("reason", TextRule::new().min(3).max(300)).required();
    let form = RwSignal::new(Form::new(locale.get_untracked(), [reason]));
    let send = move |values: Values| {
        on_reject.run(values.text("reason").unwrap_or_default().to_owned());
    };
    view! {
        <FormView id="reject" form on_submit=send>
            <FormField
                name="reason"
                label=text(|t: &GalleryTexts| t.reject_reason)
                help=text(|t: &GalleryTexts| t.reject_help)
            />
            <Actions>
                <Button
                    label=text(|w: &Words| w.cancel)
                    kind=ButtonKind::Quiet
                    on_press=on_cancel
                />
                <Button
                    label=text(|t: &GalleryTexts| t.reject)
                    icon=Icon::Reply
                    kind=ButtonKind::Primary
                    submit=true
                />
            </Actions>
        </FormView>
    }
}

fn paper_form(locale: Locale) -> Form {
    let file = FileRule::new()
        .max_size(10 * 1024 * 1024)
        .kinds(&["pdf", "docx", "png", "jpg"]);
    Form::new(
        locale,
        [
            Field::files("file", file, CountRule::new().max(1)).required(),
            Field::text_with("name", TextRule::new().min(3).max(80)).required(),
        ],
    )
}

/// Belge ekleyip akış başlatma: önce belge, sonra akış.
/// Adding a document and starting a flow: first the document, then the flow.
#[component]
pub fn NewFlow(store: Store, go: Callback<Page>) -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let form = RwSignal::new(paper_form(locale.get_untracked()));
    let named = RwSignal::new(None::<String>);
    let kind = RwSignal::new("offer");
    let flow = RwSignal::new(ready("offer"));
    let missing = RwSignal::new(false);
    let kinds = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        vec![
            ("offer", texts.flow_offer.to_owned()),
            ("contract", texts.flow_contract.to_owned()),
            ("invoice", texts.flow_invoice.to_owned()),
        ]
    });
    // Dosya gönderilmiş gibi yapılır; ad boşsa dosyanın adı yazılır.
    // The file is treated as sent; if the name is empty the name of the file is written.
    let take = move |(id, file): (u64, leptos::web_sys::File)| {
        form.update(|form| {
            form.set_file("file", id, FileState::Done);
            if form.text("name").trim().is_empty() {
                let name = file.name();
                let name = name
                    .rsplit_once('.')
                    .map_or(name.as_str(), |(name, _)| name);
                form.write("name", name);
            }
        });
    };
    let next = move |values: Values| {
        form.update(|form| form.finish(true));
        named.set(values.text("name").map(str::to_owned));
    };
    let begin = move || {
        let mut own = flow.get_untracked();
        if !own.start() {
            missing.set(true);
            return;
        }
        let Some(name) = named.get_untracked() else {
            return;
        };
        let id = store
            .papers
            .with_untracked(|papers| format!("paper-{}", papers.len()));
        let mut paper = Paper {
            id: id.clone(),
            name: Name::Typed(name.clone()),
            author: ME,
            flow: own,
            past: Vec::new(),
        };
        record(&mut paper, Act::Start, None);
        store.papers.update(|papers| papers.insert(0, paper));
        store.opened.set(Some(id));
        let locale = locale.get_untracked();
        let values = [("name", name.as_str().into())];
        let begun = fill(GalleryTexts::of(&locale).flow_begun, &locale, &values);
        notices.show(Notice::success(begun));
        go.run(Page::Flows);
    };
    let has_fault = move || missing.get() && flow.with(|flow| !flow.without_people().is_empty());
    let step = Signal::derive(move || {
        let locale = locale.get();
        let step = if named.with(Option::is_some) { 2 } else { 1 };
        let values = [("step", step.into()), ("count", 2.into())];
        fill(Words::of(&locale).step, &locale, &values)
    });
    let paper = move || {
        view! {
            <Card>
                <FormView id="paper" form on_submit=next>
                    <FormField
                        name="file"
                        label=text(|t: &GalleryTexts| t.flow_file)
                        help=text(|t: &GalleryTexts| t.flow_file_help)
                        on_file=take
                    />
                    <FormField name="name" label=text(|t: &GalleryTexts| t.flow_title) wide=true />
                    <Actions>
                        <Button
                            label=text(|w: &Words| w.next)
                            kind=ButtonKind::Primary
                            submit=true
                        />
                    </Actions>
                </FormView>
            </Card>
        }
        .into_any()
    };
    let steps = move || {
        view! {
            <div class="row">
                <Segments
                    name="flow-kind"
                    label=text(|t: &GalleryTexts| t.flow_ready)
                    options=kinds
                    selected=kind
                    on_select=move |chosen| {
                        kind.set(chosen);
                        flow.set(ready(chosen));
                        missing.set(false);
                    }
                />
            </div>
            <FlowEditor
                label=text(|t: &GalleryTexts| t.new_flow)
                flow
                people=Signal::stored(team())
                start=named
            />
            <Show when=has_fault>
                <Alert tone=Tone::Danger text=text(|t: &GalleryTexts| t.flow_empty_step) />
            </Show>
            <Actions>
                <Button
                    label=text(|w: &Words| w.back)
                    kind=ButtonKind::Quiet
                    on_press=move || named.set(None)
                />
                <Button
                    label=text(|t: &GalleryTexts| t.flow_begin)
                    icon=Icon::Send
                    kind=ButtonKind::Primary
                    on_press=begin
                />
            </Actions>
        }
        .into_any()
    };
    let has_paper = Memo::new(move |_| named.with(Option::is_some));
    view! {
        <div class="stack">
            <p class="muted" role="status">
                {step}
            </p>
            {move || if has_paper.get() { steps() } else { paper() }}
        </div>
    }
    .into_any()
}
