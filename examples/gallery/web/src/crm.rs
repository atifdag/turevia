//! Müşteri ilişkileri: siparişler, adaylar, fırsatlar, görüşmeler ve kampanyalar. Değişiklikler
//! yalnız sayfada saklanır.
//! Customer relations: orders, leads, deals, meetings and campaigns. Changes are kept only on the
//! page.

use gallery_common::{
    DEALS, GalleryTexts, LEADS, Records, STAGES, campaign_chart, campaigns, deal_name, deal_row,
    lead_row, order_chart, orders, record_heading, record_options, stage_chart,
};
use leptos::prelude::*;
use turevia::data::{Cell, Row};
use turevia::export::Report;
use turevia::locale::{Currency, Locale, fill};
use turevia::messages::Words;
use turevia::screens::{Event, TaskBoard};
use turevia::theme::{Icon, Tone};
use turevia::web::{
    AgendaView, Badge, Card, ChartView, ExportMenu, FilterBar, Moment, Notice, People, RowAction,
    Segments, SummaryCard, TableView, Tag, TaskBoardView, TaskCard, Timeline, text, use_locale,
    use_notices,
};

use crate::tasks::person;
use crate::work::{TODAY, at, day};

type Name = fn(&GalleryTexts) -> &'static str;

fn money(amount: i64, locale: &Locale) -> String {
    Currency::LIRA.format(amount, locale.numbers)
}

/// Süzülen ve dosyaya aktarılan kayıt tablosu.
/// A table of records that is filtered and exported to a file.
#[component]
fn RecordTable(
    kind: Records,
    name: Name,
    #[prop(into)] rows: Signal<Vec<Row>>,
    #[prop(optional, into)] actions: Signal<Vec<RowAction>>,
    #[prop(optional, into)] on_action: Option<Callback<(&'static str, String)>>,
) -> impl IntoView {
    let locale = use_locale();
    let table = RwSignal::new(kind.table());
    let heading = move |column| record_heading(column, &locale.get()).to_owned();
    let draw = move |(column, row): (&'static str, Row)| match (column, row.cells.last()?) {
        ("stage" | "delivery" | "phase", Cell::Choice(id, label)) => {
            let tone = match id.as_str() {
                "won" | "done" => Tone::Success,
                "talk" | "road" | "running" => Tone::Info,
                _ => Tone::Plain,
            };
            let label = label.clone();
            Some(view! { <Badge label tone /> }.into_any())
        }
        ("owner", _) => match &row.cells[4] {
            Cell::Text(name) => {
                let people = vec![person(name)];
                Some(view! { <People people /> }.into_any())
            }
            _ => None,
        },
        _ => None,
    };
    let report = move |()| {
        let locale = locale.get_untracked();
        let heading = |id| record_heading(id, &locale).to_owned();
        let title = name(GalleryTexts::of(&locale));
        table.with_untracked(|table| {
            rows.with_untracked(|rows| Report::of_table(title, table, rows, heading, &locale))
        })
    };
    let on_action = move |chosen| {
        if let Some(on_action) = on_action {
            on_action.run(chosen);
        }
    };
    view! {
        <FilterBar
            table
            heading
            options=move |column| record_options(column, &locale.get())
        />
        <TableView label=text(name) table rows heading draw actions on_action>
            <ExportMenu report=report />
        </TableView>
    }
    .into_any()
}

/// Siparişlerin tablosu.
/// The table of the orders.
#[component]
pub fn Orders() -> impl IntoView {
    let locale = use_locale();
    let rows = Signal::derive(move || orders(&locale.get()));
    view! { <RecordTable kind=Records::Orders name=|t| t.order_list rows /> }
}

/// Bir sayı ve altındaki adı.
/// A number and its name.
fn number(name: Name, value: impl Fn(&Locale) -> String + Send + Sync + 'static) -> impl IntoView {
    let locale = use_locale();
    let value = Signal::derive(move || value(&locale.get()));
    view! { <SummaryCard label=text(name) value /> }
}

/// Başlığıyla bir grafik.
/// A chart with its title.
#[component]
fn Drawing(name: Name, #[prop(into)] chart: Signal<turevia::data::Chart>) -> impl IntoView {
    view! {
        <Card>
            <h2>{text(name)}</h2>
            <ChartView label=text(name) chart />
        </Card>
    }
}

/// Müşterilerin özeti.
/// The summary of the customers.
#[component]
pub fn Summary() -> impl IntoView {
    let locale = use_locale();
    let total = |locale: &Locale| {
        let totals = orders(locale).into_iter().map(|row| match row.cells[3] {
            Cell::Number(total) => total,
            _ => 0,
        });
        money(totals.sum(), locale)
    };
    let road = |locale: &Locale| {
        let rows = orders(locale);
        let road = rows
            .iter()
            .filter(|row| matches!(row.cells.last(), Some(Cell::Choice(id, _)) if id == "road"));
        road.count().to_string()
    };
    let won = |_: &Locale| {
        let won = LEADS.iter().filter(|lead| lead.state == "won");
        won.count().to_string()
    };
    view! {
        <div class="tiles">
            {number(|t| t.new_customers, won)} {number(|t| t.order_total, total)}
            {number(|t| t.on_road, road)}
        </div>
        <Drawing name=|t| t.order_chart chart=Signal::derive(move || order_chart(&locale.get())) />
    }
}

/// Müşteri adayları; durumu değişen aday öteki listeye geçer, bildirimden geri alınır.
/// The leads; a lead whose state changes moves to the other list and can be undone from the notice.
#[component]
pub fn Leads() -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let states = RwSignal::new(LEADS.map(|lead| lead.state));
    let shown = RwSignal::new("open");
    let options = Signal::derive(move || {
        let states = states.get();
        let all = record_options("lead", &locale.get()).into_iter();
        all.zip(["open", "won", "lost"])
            .map(|((_, label), id)| {
                let count = states.iter().filter(|state| **state == id).count();
                (id, format!("{label} ({count})"))
            })
            .collect::<Vec<_>>()
    });
    let rows = Signal::derive(move || {
        let (locale, states, shown) = (locale.get(), states.get(), shown.get());
        let all = LEADS.iter().zip(states);
        let own = all.filter(|(_, state)| *state == shown);
        own.map(|(lead, _)| lead_row(lead, &locale))
            .collect::<Vec<_>>()
    });
    let actions = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        let action = |id, label: &str, icon| RowAction {
            id,
            label: label.to_owned(),
            icon,
        };
        if shown.get() == "open" {
            vec![
                action("won", texts.make_won, Icon::Check),
                action("lost", texts.make_lost, Icon::Close),
            ]
        } else {
            vec![action("open", texts.reopen, Icon::Undo)]
        }
    });
    let act = move |(state, id): (&'static str, String)| {
        let Some(place) = LEADS.iter().position(|lead| lead.id == id) else {
            return;
        };
        let before = states.with_untracked(|states| states[place]);
        states.update(|states| states[place] = state);
        let locale = locale.get_untracked();
        let options = record_options("lead", &locale);
        let label = options.into_iter().find(|(id, _)| id == state);
        let label = label.map_or_else(String::new, |(_, label)| label);
        let values = [
            ("name", LEADS[place].name.into()),
            ("state", label.as_str().into()),
        ];
        let moved = fill(GalleryTexts::of(&locale).lead_moved, &locale, &values);
        let back = move || states.update(|states| states[place] = before);
        notices.show(Notice::success(moved).action(Words::of(&locale).undo, back));
    };
    view! {
        <section class="stack">
            <div class="row">
                <Segments
                    name="lead-state"
                    label=text(|t: &GalleryTexts| t.state)
                    options
                    selected=shown
                    on_select=move |state| shown.set(state)
                />
            </div>
            <RecordTable kind=Records::Leads name=|t| t.leads rows actions on_action=act />
        </section>
    }
    .into_any()
}

/// Fırsatların ilk panosu.
/// The first board of the deals.
pub fn deal_board() -> RwSignal<TaskBoard> {
    RwSignal::new(TaskBoard::new(STAGES.map(|stage| {
        let own = DEALS.iter().filter(|deal| deal.stage == stage);
        (stage, own.map(|deal| deal.id).collect::<Vec<_>>())
    })))
}

fn stage_of(board: &TaskBoard, id: &str) -> usize {
    board.place(id).map_or(0, |place| place.0)
}

/// Aşamaların toplam tutarı.
/// The total amount of the stages.
fn stage_totals(board: &TaskBoard) -> [i64; 4] {
    let mut totals = [0; 4];
    for deal in &DEALS {
        totals[stage_of(board, deal.id)] += deal.total;
    }
    totals
}

/// Aşama aşama fırsatların kartları.
/// The cards of the deals, stage by stage.
#[component]
pub fn DealCards(board: RwSignal<TaskBoard>) -> impl IntoView {
    let locale = use_locale();
    let title = move |id: String| {
        let stages = record_options("stage", &locale.get());
        let stage = stages.into_iter().find(|(stage, _)| *stage == id);
        stage.map_or(id, |(_, label)| label)
    };
    let card = move |id: String| {
        let locale = locale.get();
        let deal = DEALS.iter().find(|deal| deal.id == id);
        deal.map_or_else(TaskCard::default, |deal| TaskCard {
            title: deal_name(deal.id, &locale).to_owned(),
            code: Some(deal.company.to_owned()),
            tags: vec![Tag::new("total", money(deal.total, &locale), 0)],
            due: deal.due,
            people: vec![person(deal.owner)],
            ..TaskCard::default()
        })
    };
    view! { <TaskBoardView label=text(|t: &GalleryTexts| t.deals) board title card /> }
}

/// Fırsatların listesi; aşaması panodan gelir.
/// The list of the deals; the stage comes from the board.
#[component]
pub fn DealList(board: RwSignal<TaskBoard>) -> impl IntoView {
    let locale = use_locale();
    let rows = Signal::derive(move || {
        let locale = locale.get();
        board.with(|board| {
            let row = |deal| deal_row(deal, STAGES[stage_of(board, deal.id)], &locale);
            DEALS.iter().map(row).collect::<Vec<_>>()
        })
    });
    view! { <RecordTable kind=Records::Deals name=|t| t.deals rows /> }
}

/// Fırsatların özeti; pano değişince değişir.
/// The summary of the deals; it changes with the board.
#[component]
pub fn DealSummary(board: RwSignal<TaskBoard>) -> impl IntoView {
    let locale = use_locale();
    let count = move |_: &Locale| {
        board.with(|board| {
            let open = DEALS.iter().filter(|deal| stage_of(board, deal.id) < 3);
            open.count().to_string()
        })
    };
    let open = move |locale: &Locale| {
        let totals = board.with(stage_totals);
        money(totals[..3].iter().sum(), locale)
    };
    let won = move |locale: &Locale| money(board.with(stage_totals)[3], locale);
    view! {
        <div class="tiles">
            {number(|t| t.open_deals, count)} {number(|t| t.open_total, open)}
            {number(|t| t.won_total, won)}
        </div>
        <Drawing
            name=|t| t.stage_totals
            chart=Signal::derive(move || stage_chart(board.with(stage_totals), &locale.get()))
        />
    }
}

/// Görüşmelerin takvimi.
/// The calendar of the meetings.
#[component]
pub fn Meetings() -> impl IntoView {
    let locale = use_locale();
    let events = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        vec![
            Event::days("fair", texts.event_fair, day(10), day(15)),
            Event::at("tea", texts.event_call, at(4, 11, 0), at(4, 11, 30)),
            Event::at("care", texts.event_visit, at(17, 14, 0), at(17, 15, 0)),
            Event::at("hotel", texts.event_show, at(25, 10, 0), at(25, 11, 0)),
            Event::at("kitchen", texts.event_call, at(25, 15, 0), at(25, 15, 30)),
            Event::at("move", texts.event_visit, at(29, 13, 0), at(29, 14, 30)),
        ]
    });
    let color = |id: String| match id.as_str() {
        "fair" => 2,
        "care" | "move" => 1,
        "hotel" => 3,
        _ => 0,
    };
    view! { <AgendaView events day=TODAY today=TODAY color /> }
}

/// Yapılmış görüşmeler.
/// The meetings that took place.
#[component]
pub fn Past() -> impl IntoView {
    let locale = use_locale();
    let records = Signal::derive(move || {
        let locale = locale.get();
        let texts = GalleryTexts::of(&locale);
        let one = |icon, words: &str, at, who: &str, deal: &str| {
            let company = DEALS.iter().find(|one| one.id == deal);
            let company = company.map_or("", |deal| deal.company);
            let record = format!("{company}, {}", deal_name(deal, &locale));
            Moment::new(icon, words, at)
                .person(person(who))
                .record(deal, record)
        };
        let stage = |id: &str| {
            let stages = record_options("stage", &locale);
            let stage = stages.into_iter().find(|(stage, _)| stage == id);
            stage.map_or_else(String::new, |(_, label)| label)
        };
        vec![
            one(
                Icon::User,
                texts.did_visit,
                at(25, 11, 0),
                "Ada Brook",
                "hotel",
            )
            .tone(Tone::Info),
            one(
                Icon::Comment,
                texts.did_call,
                at(24, 15, 30),
                "Omar Salim",
                "kitchen",
            )
            .change(texts.stage, stage("first"), stage("offer")),
            one(
                Icon::Check,
                texts.did_sign,
                at(21, 16, 0),
                "Deniz Kaya",
                "lesson",
            )
            .tone(Tone::Success)
            .change(texts.stage, stage("talk"), stage("won")),
            one(
                Icon::User,
                texts.did_visit,
                at(17, 14, 0),
                "Ada Brook",
                "care",
            )
            .tone(Tone::Info),
        ]
    });
    view! {
        <Card>
            <Timeline records today=TODAY />
        </Card>
    }
}

/// Kampanyaların tablosu.
/// The table of the campaigns.
#[component]
pub fn CampaignList() -> impl IntoView {
    let locale = use_locale();
    let rows = Signal::derive(move || campaigns(&locale.get()));
    view! { <RecordTable kind=Records::Campaigns name=|t| t.campaigns rows /> }
}

/// Kampanyaların sonuçları.
/// The results of the campaigns.
#[component]
pub fn Results() -> impl IntoView {
    let locale = use_locale();
    let chart = Signal::derive(move || campaign_chart(&locale.get()));
    view! { <Drawing name=|t| t.results chart /> }
}
