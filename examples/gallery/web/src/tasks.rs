//! İş panosu: sorumluya ve yazıya göre süzülen kartlar, aynı işlerin listesi ve düzenleme penceresi.
//! The task board: cards filtered by owner and text, the list of the same tasks and the window that
//! edits them.

use gallery_common::GalleryTexts;
use leptos::prelude::*;
use turevia::data::{Cell, Column, Row, Table};
use turevia::form::{Field, Form, Value, Values, Widget};
use turevia::locale::{Date, DateTime, Locale, Time, fill};
use turevia::messages::Words;
use turevia::screens::{Priority, TaskBoard};
use turevia::theme::{ButtonKind, Icon, Tone};
use turevia::validation::{DateRule, Input, TextRule};
use turevia::web::{
    Actions, Badge, Button, Checkbox, ConfirmDelete, Dialog, FormField, FormView, Moment, Notice,
    People, PeopleFilter, Person, SearchBox, Segments, TableView, Tag, TaskBoardView, TaskCard,
    TextBox, Timeline, text, use_locale, use_notices,
};

use crate::work::{TODAY, at, day};

/// Örneklerin kişileri ve resimleri.
/// The people of the examples and their pictures.
const TEAM: [(&str, &str); 5] = [
    ("Ada Brook", "people/ada.svg"),
    ("Omar Salim", "people/omar.svg"),
    ("Deniz Kaya", "people/deniz.svg"),
    ("Grace Field", "people/grace.svg"),
    ("Lina Noor", "people/lina.svg"),
];

/// Ekipteki kişi, resmiyle.
/// A person of the team with the picture.
pub fn person(name: &str) -> Person {
    TEAM.iter().find(|one| one.0 == name).map_or_else(
        || name.into(),
        |(name, face)| Person::pictured(*name, *face),
    )
}

/// Ekipteki herkes.
/// Everyone in the team.
pub fn team() -> Vec<Person> {
    TEAM.iter()
        .map(|(name, face)| Person::pictured(*name, *face))
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
struct Task {
    id: String,
    /// Kullanıcının yazdığı başlık; yoksa kısa adın dildeki karşılığı.
    /// The title the user typed; if there is none, the text of the short name in the language.
    title: Option<String>,
    number: u32,
    priority: Priority,
    tags: Vec<&'static str>,
    people: Vec<String>,
    due: Option<Date>,
    /// Adımlar ve bitip bitmedikleri.
    /// The steps and whether they are done.
    steps: Vec<(&'static str, bool)>,
    comments: Vec<(String, String, DateTime)>,
}

impl Task {
    fn title(&self, texts: &GalleryTexts) -> String {
        if let Some(title) = &self.title {
            return title.clone();
        }
        let title = match self.id.as_str() {
            "offer" => texts.task_offer,
            "contract" => texts.task_contract,
            "prices" => texts.task_prices,
            "server" => texts.task_server,
            "report" => texts.task_report,
            "site" => texts.task_site,
            "invoice" => texts.task_invoice,
            "training" => texts.task_training,
            _ => texts.task_backup,
        };
        title.to_owned()
    }

    fn code(&self) -> String {
        format!("TRV-{}", self.number)
    }

    fn card(&self, texts: &GalleryTexts) -> TaskCard {
        let tag = |id: &&'static str| match *id {
            "sales" => Tag::new(*id, texts.label_sales, 0),
            "legal" => Tag::new(*id, texts.legal, 4),
            "design" => Tag::new(*id, texts.label_design, 3),
            "finance" => Tag::new(*id, texts.label_finance, 1),
            _ => Tag::new(*id, texts.computing, 2),
        };
        let count = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
        let done = self.steps.iter().filter(|step| step.1).count();
        TaskCard {
            title: self.title(texts),
            tags: self.tags.iter().map(tag).collect(),
            due: self.due,
            people: self.people.iter().map(|name| person(name)).collect(),
            code: Some(self.code()),
            priority: Some(self.priority),
            steps: (!self.steps.is_empty()).then(|| (count(done), count(self.steps.len()))),
            comments: count(self.comments.len()),
        }
    }
}

fn tasks() -> Vec<Task> {
    const STEPS: [&str; 4] = ["draft", "ask", "check", "share"];
    let task = |id: &str, number, priority, tags: &[&'static str], people: &[&str], due| Task {
        id: id.to_owned(),
        title: None,
        number,
        priority,
        tags: tags.to_vec(),
        people: people.iter().map(|&name| name.to_owned()).collect(),
        due: Some(day(due)),
        steps: Vec::new(),
        comments: Vec::new(),
    };
    let with = |task: Task, done: usize, comments: &[(&str, &str, DateTime)]| Task {
        steps: STEPS
            .iter()
            .enumerate()
            .map(|(at, step)| (*step, at < done))
            .collect(),
        comments: comments
            .iter()
            .map(|(who, text, at)| ((*who).to_owned(), (*text).to_owned(), *at))
            .collect(),
        ..task
    };
    let ready = ("Ada Brook", "ready", at(24, 16, 10));
    let fine = ("Omar Salim", "fine", at(25, 9, 40));
    let (low, normal) = (Priority::Low, Priority::Normal);
    let (high, urgent) = (Priority::High, Priority::Urgent);
    vec![
        with(
            task("offer", 104, high, &["sales"], &["Ada Brook"], 28),
            1,
            &[ready, fine],
        ),
        with(
            task(
                "contract",
                106,
                normal,
                &["legal", "sales"],
                &["Omar Salim", "Deniz Kaya"],
                30,
            ),
            0,
            &[ready],
        ),
        task("prices", 109, low, &["finance"], &["Lina Noor"], 31),
        with(
            task(
                "server",
                98,
                urgent,
                &["it"],
                &["Deniz Kaya", "Ada Brook", "Omar Salim", "Grace Field"],
                26,
            ),
            2,
            &[ready, fine, ready],
        ),
        with(
            task("report", 101, normal, &["finance"], &["Grace Field"], 29),
            3,
            &[],
        ),
        with(
            task(
                "site",
                95,
                high,
                &["design"],
                &["Lina Noor", "Ada Brook"],
                27,
            ),
            3,
            &[ready, fine],
        ),
        task(
            "invoice",
            97,
            normal,
            &["finance", "legal"],
            &["Omar Salim"],
            28,
        ),
        with(
            task("training", 88, low, &[], &["Grace Field"], 22),
            4,
            &[fine],
        ),
        task("backup", 90, normal, &["it"], &["Deniz Kaya"], 21),
    ]
}

/// Panonun açılıştaki hâli.
/// The board as it opens.
fn first_board() -> TaskBoard {
    TaskBoard::new([
        ("todo", vec!["offer", "contract", "prices"]),
        ("doing", vec!["server", "report"]),
        ("review", vec!["site", "invoice"]),
        ("done", vec!["training", "backup"]),
    ])
}

fn column_title(id: &str, texts: &GalleryTexts) -> &'static str {
    match id {
        "todo" => texts.column_todo,
        "doing" => texts.column_doing,
        "review" => texts.column_review,
        _ => texts.column_done,
    }
}

fn priority_title(priority: Priority, words: &Words) -> &'static str {
    match priority {
        Priority::Low => words.priority_low,
        Priority::Normal => words.priority_normal,
        Priority::High => words.priority_high,
        Priority::Urgent => words.priority_urgent,
    }
}

/// Bir alanın seçenekleri.
/// The options of a field.
fn options(field: &str, locale: &Locale) -> Vec<(String, String)> {
    let texts = GalleryTexts::of(locale);
    let words = Words::of(locale);
    let owned = |id: &str, label: &str| (id.to_owned(), label.to_owned());
    match field {
        "state" => ["todo", "doing", "review", "done"]
            .map(|id| owned(id, column_title(id, texts)))
            .to_vec(),
        "priority" => Priority::ALL
            .map(|one| owned(one.id(), priority_title(one, words)))
            .to_vec(),
        _ => TEAM.map(|(name, _)| owned(name, name)).to_vec(),
    }
}

/// Penceredeki iş: var olanın kısa adı ya da yeni işin gireceği sütun.
/// The task in the window: the short name of an existing one or the column of a new one.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Editing {
    Old(String),
    New(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum View {
    Board,
    List,
}

/// İşlerin panosu ve listesi.
/// The board and the list of the tasks.
#[component]
pub fn Tasks() -> impl IntoView {
    let locale = use_locale();
    let all = RwSignal::new(tasks());
    let board = RwSignal::new(first_board());
    let view = RwSignal::new(View::Board);
    let chosen = RwSignal::new(Vec::<String>::new());
    let search = RwSignal::new(String::new());
    let editing = RwSignal::new(None::<Editing>);
    let is_shown = move |id: &str| {
        let texts = GalleryTexts::of(&locale.get());
        let wanted = search.get().to_lowercase();
        all.with(|all| {
            all.iter().find(|task| task.id == id).is_some_and(|task| {
                let own = chosen.with(|chosen| {
                    chosen.is_empty() || task.people.iter().any(|name| chosen.contains(name))
                });
                let words = format!("{} {}", task.title(texts), task.code()).to_lowercase();
                own && words.contains(wanted.trim())
            })
        })
    };
    let count = Signal::derive(move || {
        let ids = all.with(|all| all.iter().map(|task| task.id.clone()).collect::<Vec<_>>());
        let count = ids.iter().filter(|id| is_shown(id)).count();
        let locale = locale.get();
        let count = i64::try_from(count).unwrap_or(i64::MAX);
        let text = GalleryTexts::of(&locale).task_count;
        fill(text, &locale, &[("count", count.into())])
    });
    let views = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        vec![
            (View::Board, texts.board_view.to_owned()),
            (View::List, texts.list.to_owned()),
        ]
    });
    let title = move |id: String| column_title(&id, GalleryTexts::of(&locale.get())).to_owned();
    let card = move |id: String| {
        let texts = GalleryTexts::of(&locale.get());
        all.with(|all| {
            let task = all.iter().find(|task| task.id == id);
            task.map(|task| task.card(texts)).unwrap_or_default()
        })
    };
    let open = move |id: String| editing.set(Some(Editing::Old(id)));
    let add = move |column: String| editing.set(Some(Editing::New(column)));
    view! {
        <div class="stack">
            <div class="work-bar">
                <span class="tv-muted" role="status">{move || count.get()}</span>
                <PeopleFilter
                    label=text(|t: &GalleryTexts| t.assignees)
                    people=Signal::stored(team())
                    chosen
                    on_change=move |names| chosen.set(names)
                />
                <SearchBox value=search on_search=move |typed| search.set(typed) />
                <Segments
                    name="work-view"
                    label=text(|w: &Words| w.look)
                    options=views
                    selected=view
                    on_select=move |chosen| view.set(chosen)
                    icon=|view| if view == View::Board { Icon::Columns } else { Icon::Menu }
                />
                <Button
                    label=text(|t: &GalleryTexts| t.add_task)
                    icon=Icon::Add
                    kind=ButtonKind::Primary
                    on_press=move || add("todo".to_owned())
                />
            </div>
            {move || match view.get() {
                View::Board => {
                    view! {
                        <TaskBoardView
                            label=text(|t: &GalleryTexts| t.work)
                            board
                            title
                            card
                            filter=move |id: String| is_shown(&id)
                            on_open=open
                            on_add=add
                        />
                    }
                        .into_any()
                }
                View::List => {
                    let rows = Signal::derive(move || {
                        let locale = locale.get();
                        let board = board.get();
                        let all = all.get();
                        let shown = all.iter().filter(|task| is_shown(&task.id));
                        shown.map(|task| row(task, &board, &locale)).collect::<Vec<_>>()
                    });
                    view! { <TaskList rows all on_open=open /> }.into_any()
                }
            }}
            <TaskWindow all board editing />
        </div>
    }
    .into_any()
}

fn row(task: &Task, board: &TaskBoard, locale: &Locale) -> Row {
    let texts = GalleryTexts::of(locale);
    let column = board.place(&task.id).map(|place| place.0);
    let column = column.map_or("todo", |at| board.columns()[at].id.as_str());
    let priority = priority_title(task.priority, Words::of(locale));
    Row::new(
        task.id.clone(),
        [
            Some(task.code()).into(),
            Some(task.title(texts)).into(),
            Cell::choice(column, column_title(column, texts)),
            Cell::choice(task.priority.id(), priority),
            Some(task.people.join(", ")).into(),
            task.due.into(),
        ],
    )
}

#[component]
fn TaskList(
    #[prop(into)] rows: Signal<Vec<Row>>,
    all: RwSignal<Vec<Task>>,
    #[prop(into)] on_open: Callback<String>,
) -> impl IntoView {
    let locale = use_locale();
    let table = RwSignal::new(Table::new([
        Column::text("code"),
        Column::text("title"),
        Column::choice("state"),
        Column::choice("priority"),
        Column::text("owner"),
        Column::date("due"),
    ]));
    let heading = move |column: &'static str| {
        let locale = locale.get();
        let texts = GalleryTexts::of(&locale);
        let heading = match column {
            "code" => "No",
            "title" => texts.task,
            "state" => texts.state,
            "priority" => texts.priority,
            "owner" => texts.owner,
            _ => texts.due,
        };
        heading.to_owned()
    };
    let draw = move |(column, row): (&'static str, Row)| {
        if column == "owner" {
            let people = all.with(|all| {
                let task = all.iter().find(|task| task.id == row.id)?;
                Some(
                    task.people
                        .iter()
                        .map(|name| person(name))
                        .collect::<Vec<_>>(),
                )
            })?;
            return Some(view! { <People people /> }.into_any());
        }
        let place = match column {
            "state" => 2,
            "priority" => 3,
            _ => return None,
        };
        let Cell::Choice(id, label) = row.cells[place].clone() else {
            return None;
        };
        let tone = match id.as_str() {
            "done" | "low" => Tone::Success,
            "doing" | "normal" => Tone::Info,
            "review" | "high" => Tone::Warning,
            "urgent" => Tone::Danger,
            _ => Tone::Plain,
        };
        Some(view! { <Badge label tone /> }.into_any())
    };
    view! { <TableView label=text(|t: &GalleryTexts| t.work) table rows heading draw on_open /> }
}

fn task_form(locale: Locale, task: Option<(&Task, &str)>, column: &str) -> Form {
    let mut form = Form::new(
        locale,
        [
            Field::text_with("title", TextRule::new().min(3).max(80)).required(),
            Field::choice("state").required(),
            Field::choice("priority").required(),
            Field::choice("owner"),
            Field::date("due", DateRule::new()),
        ],
    );
    let choice = |id: &str| Value::Choice(id.to_owned());
    if let Some((task, column)) = task {
        form.set("title", task.title(GalleryTexts::of(&locale)));
        form.set("state", choice(column));
        form.set("priority", choice(task.priority.id()));
        if let Some(name) = task.people.first() {
            form.set("owner", choice(name));
        }
        if let Some(due) = task.due {
            form.set("due", due);
        }
    } else {
        form.set("state", choice(column));
        form.set("priority", choice(Priority::Normal.id()));
    }
    form
}

/// İşin eklendiği, düzenlendiği, adımlarının işaretlendiği ve yorum yazılan pencere.
/// The window where a task is added and edited, its steps are ticked and comments are written.
#[component]
fn TaskWindow(
    all: RwSignal<Vec<Task>>,
    board: RwSignal<TaskBoard>,
    editing: RwSignal<Option<Editing>>,
) -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let form = RwSignal::new(task_form(locale.get_untracked(), None, "todo"));
    let deleting = RwSignal::new(None::<(String, String)>);
    let close = move || editing.set(None);
    let save = move |values: Values| {
        let Some(own) = editing.get_untracked() else {
            return;
        };
        let priority = values.choice("priority").unwrap_or_default();
        let priority = Priority::ALL.into_iter().find(|one| one.id() == priority);
        let title = values.text("title").unwrap_or_default().to_owned();
        let owner = values.choice("owner").map(str::to_owned);
        let state = values.choice("state").unwrap_or("todo").to_owned();
        let texts = GalleryTexts::of(&locale.get_untracked());
        let id = match own {
            Editing::Old(id) => id,
            Editing::New(_) => {
                let number = all.with_untracked(|all| all.iter().map(|one| one.number).max());
                let number = number.unwrap_or(0) + 1;
                let id = format!("new-{number}");
                all.update(|all| {
                    all.push(Task {
                        id: id.clone(),
                        title: Some(title.clone()),
                        number,
                        priority: Priority::Normal,
                        tags: Vec::new(),
                        people: Vec::new(),
                        due: None,
                        steps: Vec::new(),
                        comments: Vec::new(),
                    });
                });
                board.update(|board| board.add(&id, &state));
                id
            }
        };
        all.update(|all| {
            if let Some(task) = all.iter_mut().find(|task| task.id == id) {
                if task.title(texts) != title {
                    task.title = Some(title);
                }
                task.priority = priority.unwrap_or(task.priority);
                task.due = values.date("due");
                if task.people.first() != owner.as_ref() {
                    task.people.retain(|name| Some(name) != owner.as_ref());
                    if !task.people.is_empty() {
                        task.people.remove(0);
                    }
                    task.people.splice(0..0, owner);
                }
            }
        });
        let stays = board.with_untracked(|board| {
            board
                .place(&id)
                .is_some_and(|place| board.columns()[place.0].id == state)
        });
        if !stays {
            board.update(|board| {
                board.move_to(&id, &state, 0);
            });
        }
        close();
        notices.show(Notice::success(texts.notice_saved));
    };
    let field = move |name: &'static str| {
        let label = Signal::derive(move || {
            let texts = GalleryTexts::of(&locale.get());
            let label = match name {
                "title" => texts.task,
                "state" => texts.state,
                "priority" => texts.priority,
                "owner" => texts.owner,
                _ => texts.due,
            };
            label.to_owned()
        });
        let options = Signal::derive(move || options(name, &locale.get()));
        view! { <FormField name label options widget=Widget::Auto /> }
    };
    let content = move || {
        editing.get().map(|own| {
            let (id, column) = match &own {
                Editing::Old(id) => (Some(id.clone()), String::new()),
                Editing::New(column) => (None, column.clone()),
            };
            form.set(all.with_untracked(|all| {
                let task = all.iter().find(|task| Some(&task.id) == id.as_ref());
                let place = task.and_then(|task| {
                    board.with_untracked(|board| {
                        let place = board.place(&task.id)?;
                        Some(board.columns()[place.0].id.clone())
                    })
                });
                let old = task.zip(place.as_deref());
                task_form(locale.get_untracked(), old, &column)
            }));
            let more = id.clone().map(|id| view! { <TaskMore all id /> });
            let remove = id.map(|id| {
                let ask = move || {
                    let texts = GalleryTexts::of(&locale.get_untracked());
                    let title = all.with_untracked(|all| {
                        all.iter()
                            .find(|one| one.id == id)
                            .map(|one| one.title(texts))
                    });
                    deleting.set(title.map(|title| (id.clone(), title)));
                };
                view! {
                    <Button
                        label=text(|w: &Words| w.delete)
                        icon=Icon::Delete
                        kind=ButtonKind::Quiet
                        on_press=ask
                    />
                }
            });
            view! {
                <FormView id="task" form on_submit=save>
                    {["title", "state", "priority", "owner", "due"].map(field).collect_view()}
                    <Actions>
                        {remove}
                        <Button
                            label=text(|w: &Words| w.cancel)
                            kind=ButtonKind::Quiet
                            on_press=close
                        />
                        <Button
                            label=text(|w: &Words| w.save)
                            kind=ButtonKind::Primary
                            icon=Icon::Save
                            submit=true
                        />
                    </Actions>
                </FormView>
                {more}
            }
        })
    };
    view! {
        <Dialog
            open=Signal::derive(move || editing.with(Option::is_some))
            title=Signal::derive(move || {
                let texts = GalleryTexts::of(&locale.get());
                let is_new = !matches!(editing.get(), Some(Editing::Old(_)));
                if is_new { texts.add_task } else { texts.edit_task }.to_owned()
            })
            wide=true
            on_close=close
        >
            {content}
        </Dialog>
        <ConfirmDelete
            asked=deleting
            on_delete=move |id: String| {
                close();
                board.update(|board| board.remove(&id));
                all.update(|all| all.retain(|one| one.id != id));
            }
        />
    }
}

/// İşin adımları ve yorumları; değişen hemen saklanır.
/// The steps and the comments of a task; a change is kept at once.
#[component]
fn TaskMore(all: RwSignal<Vec<Task>>, id: String) -> impl IntoView {
    let locale = use_locale();
    let id = StoredValue::new(id);
    let typed = RwSignal::new(String::new());
    let task = Memo::new(move |_| {
        all.with(|all| {
            all.iter()
                .find(|one| id.with_value(|id| *id == one.id))
                .cloned()
        })
    });
    let change = move |change: &dyn Fn(&mut Task)| {
        all.update(|all| {
            if let Some(task) = all.iter_mut().find(|one| one.id == id.get_value()) {
                change(task);
            }
        });
    };
    let step = move |(place, step): (usize, &'static str)| {
        view! {
            <Checkbox
                label=text(match step {
                    "draft" => |t: &GalleryTexts| t.work_draft,
                    "ask" => |t: &GalleryTexts| t.work_ask,
                    "check" => |t: &GalleryTexts| t.work_check,
                    _ => |t: &GalleryTexts| t.work_share,
                })
                checked=Signal::derive(move || {
                    task.with(|task| task.as_ref().is_some_and(|task| task.steps[place].1))
                })
                on_change=move |on| change(&|task| task.steps[place].1 = on)
            />
        }
    };
    let steps = task.with_untracked(|task| {
        let steps = task.iter().flat_map(|task| &task.steps);
        steps.map(|step| step.0).enumerate().collect::<Vec<_>>()
    });
    let steps = (!steps.is_empty()).then(|| {
        view! {
            <section class="stack">
                <h3>{text(|w: &Words| w.todos)}</h3>
                {steps.into_iter().map(step).collect_view()}
            </section>
        }
    });
    let records = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        let one = |(who, words, at): &(String, String, DateTime)| {
            let words = match words.as_str() {
                "ready" => texts.comment_ready,
                "fine" => texts.comment_fine,
                words => words,
            };
            Moment::new(Icon::Comment, texts.did_comment, *at)
                .person(person(who))
                .comment(words)
        };
        task.with(|task| {
            let comments = task.iter().flat_map(|task| &task.comments);
            comments.map(one).collect::<Vec<_>>()
        })
    });
    let send = move || {
        let words = typed.get_untracked().trim().to_owned();
        if !words.is_empty() {
            typed.set(String::new());
            let count =
                task.with_untracked(|task| task.as_ref().map_or(0, |one| one.comments.len()));
            // Örneklerin günü sabittir; yeni yorum günün en yeni kaydı olur.
            // The day of the examples is fixed; a new comment is the newest record of the day.
            let minute = u8::try_from(count.min(59)).unwrap_or(59);
            let now = Time::new(15, minute).map(|time| DateTime::new(TODAY, time));
            let now = now.unwrap_or_else(|| at(25, 15, 0));
            change(&|task| {
                task.comments
                    .push(("Ada Brook".to_owned(), words.clone(), now));
            });
        }
    };
    view! {
        <div class="stack work-more">
            {steps} <section class="stack">
                <h3>{text(|t: &GalleryTexts| t.comments)}</h3>
                <div class="work-write">
                    <TextBox
                        label=text(|t: &GalleryTexts| t.write_comment)
                        value=typed
                        on_edit=move |input: Input| {
                            typed.set(input.text.clone());
                            input
                        }
                    />
                    <Button label=text(|w: &Words| w.send) icon=Icon::Send on_press=send />
                </div>
                <Timeline records today=TODAY />
            </section>
        </div>
    }
}
