//! Örneklerin günü, kişileri, işleri, olayları ve akışı. Gün, örnekler hep aynı görünsün diye
//! sabittir.
//! The day, the people, the tasks, the events and the stream of the examples. The day is fixed so
//! that the examples always look the same.

use turevia_locale::{Currency, Date, DateTime, Locale, Time};
use turevia_screens::{
    Event, Flow, FlowStep, Moment, Person, Priority, StepKind, Tag, TaskBoard, TaskCard,
};
use turevia_theme::{Icon, Tone};

use crate::GalleryTexts;

/// Örneklerin bugünü.
/// Today in the examples.
pub const TODAY: Date = day(25);

/// Ayın verilen günü.
/// The given day of the month.
pub const fn day(day: u8) -> Date {
    match Date::new(2026, 12, day) {
        Some(day) => day,
        None => panic!("geçerli gün"),
    }
}

/// Ayın verilen günü ve saati.
/// The given day of the month and the hour.
pub const fn at(on: u8, hour: u8, minute: u8) -> DateTime {
    match Time::new(hour, minute) {
        Some(time) => DateTime::new(day(on), time),
        None => panic!("geçerli saat"),
    }
}

/// Örneklerin kişileri ve resimleri.
/// The people of the examples and their pictures.
pub const TEAM: [(&str, &str); 5] = [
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

/// Örnek işlerden biri.
/// One of the sample tasks.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Kullanıcının yazdığı başlık; yoksa kısa adın dildeki karşılığı.
    /// The title the user typed; if there is none, the text of the short name in the language.
    pub title: Option<String>,
    /// Sıra numarası.
    /// The number.
    pub number: u32,
    /// Önceliği.
    /// The priority.
    pub priority: Priority,
    /// Etiketleri.
    /// The labels.
    pub tags: Vec<&'static str>,
    /// Sorumluları.
    /// Those responsible.
    pub people: Vec<String>,
    /// Bitiş günü.
    /// The day it is due.
    pub due: Option<Date>,
    /// Adımlar ve bitip bitmedikleri.
    /// The steps and whether they are done.
    pub steps: Vec<(&'static str, bool)>,
    /// Yorumlar: yazan, sözü ve zamanı.
    /// The comments: who wrote, what and when.
    pub comments: Vec<(String, String, DateTime)>,
}

impl Task {
    /// İşin dildeki başlığı.
    /// The title of the task in the language.
    pub fn title(&self, texts: &GalleryTexts) -> String {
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

    /// Kartta yazan numarası.
    /// The number written on the card.
    pub fn code(&self) -> String {
        format!("TRV-{}", self.number)
    }

    /// Panodaki kartı.
    /// Its card on the board.
    pub fn card(&self, texts: &GalleryTexts) -> TaskCard {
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

/// Örnek işler.
/// The sample tasks.
pub fn tasks() -> Vec<Task> {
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
pub fn first_board() -> TaskBoard {
    TaskBoard::new([
        ("todo", vec!["offer", "contract", "prices"]),
        ("doing", vec!["server", "report"]),
        ("review", vec!["site", "invoice"]),
        ("done", vec!["training", "backup"]),
    ])
}

/// Sütunun başlığı.
/// The title of a column.
pub fn column_title(id: &str, texts: &GalleryTexts) -> &'static str {
    match id {
        "todo" => texts.column_todo,
        "doing" => texts.column_doing,
        "review" => texts.column_review,
        _ => texts.column_done,
    }
}

/// Takvimin olayları.
/// The events of the calendar.
pub fn events(texts: &GalleryTexts) -> Vec<Event> {
    let meeting = |id: &str, on, hour| {
        Event::at(
            id,
            texts.event_meeting,
            at(on, hour, 0),
            at(on, hour + 1, 0),
        )
    };
    vec![
        Event::days("fair", texts.event_fair, day(10), day(15)),
        Event::days("leave", texts.event_leave, day(24), day(25)),
        meeting("first", 1, 10),
        meeting("second", 8, 10),
        meeting("third", 25, 10),
        Event::at("visit", texts.event_visit, at(25, 13, 0), at(25, 14, 30)),
        Event::at("call", texts.event_call, at(25, 15, 0), at(25, 15, 30)),
        Event::at("offer", texts.task_offer, at(25, 16, 0), at(25, 17, 0)),
    ]
}

/// Olayın rengi.
/// The color of an event.
pub fn event_color(id: &str) -> u8 {
    match id {
        "fair" => 2,
        "leave" => 3,
        "visit" | "call" => 1,
        _ => 0,
    }
}

/// Akışın kayıtları; `older` eski olanları da ekler.
/// The records of the timeline; `older` adds the old ones too.
pub fn moments(locale: &Locale, older: bool) -> Vec<Moment> {
    let texts = GalleryTexts::of(locale);
    let money = |amount| Currency::LIRA.format(amount, locale.numbers);
    let mut all = vec![
        Moment::new(Icon::Check, texts.did_approve, at(25, 14, 20))
            .tone(Tone::Success)
            .person(person("Grace Field"))
            .record("order", "SIP-2026-118"),
        Moment::new(Icon::Comment, texts.did_comment, at(25, 11, 45))
            .tone(Tone::Info)
            .person(person("Omar Salim"))
            .record("contract", texts.task_contract)
            .comment(texts.comment_fine),
        Moment::new(Icon::Attach, texts.did_attach, at(25, 9, 5))
            .person(person("Ada Brook"))
            .record("file", "teklif-2026.pdf"),
        Moment::new(Icon::Warning, texts.did_fail, at(25, 3, 0))
            .tone(Tone::Danger)
            .record("backup", texts.task_backup),
        Moment::new(Icon::Edit, texts.did_change, at(24, 16, 40))
            .tone(Tone::Warning)
            .person(person("Deniz Kaya"))
            .record("offer", texts.task_offer)
            .change(texts.state, texts.column_todo, texts.column_doing)
            .change(texts.total, money(1_250_000), money(1_425_000)),
        Moment::new(Icon::Comment, texts.did_comment, at(24, 16, 10))
            .tone(Tone::Info)
            .person(person("Ada Brook"))
            .record("offer", texts.task_offer)
            .comment(texts.comment_ready),
    ];
    if older {
        all.push(
            Moment::new(Icon::Edit, texts.did_change, at(21, 11, 0))
                .tone(Tone::Warning)
                .person(person("Lina Noor"))
                .record("site", texts.task_site)
                .change(texts.owner, "Ada Brook", "Lina Noor"),
        );
        all.push(
            Moment::new(Icon::User, texts.did_join, at(18, 10, 30))
                .tone(Tone::Success)
                .person(person("Lina Noor")),
        );
    }
    all
}

/// Uygulamayı kullanan kişi.
/// The person using the app.
pub const ME: &str = "Ada Brook";

fn step(id: &str, kind: StepKind, people: &[&str], days: u32) -> FlowStep {
    FlowStep {
        days,
        ..FlowStep::new(id, kind, people.iter().copied())
    }
}

/// Hazır akışlar.
/// The ready flows.
pub fn ready_flow(kind: &str) -> Flow {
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
