//! Müşteri ilişkileri sayfalarının uydurma kayıtları: adaylar, fırsatlar, siparişler ve
//! kampanyalar.
//! The made-up records of the customer relations pages: leads, deals, orders and campaigns.

use turevia_data::{Cell, Chart, ChartKind, Column, ColumnKind, Row, Table};
use turevia_locale::{Currency, Date, Locale};
use turevia_messages::Words;

use crate::GalleryTexts;

/// Müşteri ilişkilerinin tabloları.
/// The tables of customer relations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Records {
    /// Müşteri adayları.
    /// The leads.
    Leads,
    /// Fırsatlar.
    /// The deals.
    Deals,
    /// Siparişler.
    /// The orders.
    Orders,
    /// Kampanyalar.
    /// The campaigns.
    Campaigns,
}

impl Records {
    /// Tablonun sütunları.
    /// The columns of the table.
    #[must_use]
    pub fn table(self) -> Table {
        let money = Column::money("total", Currency::LIRA).filtered();
        match self {
            Self::Leads => Table::new([
                Column::text("name"),
                Column::text("company"),
                Column::choice("source").filtered(),
                money,
            ]),
            Self::Deals => Table::new([
                Column::text("deal"),
                Column::text("company"),
                money,
                Column::date("due").filtered(),
                Column::text("owner"),
                Column::choice("stage").filtered(),
            ]),
            Self::Orders => Table::new([
                Column::text("order"),
                Column::text("company"),
                Column::date("joined").filtered(),
                money,
                Column::choice("delivery").filtered(),
            ]),
            Self::Campaigns => Table::new([
                Column::text("campaign"),
                Column::choice("channel").filtered(),
                Column::number("sent", 0),
                Column::number("opened", 1),
                Column::choice("phase").filtered(),
            ]),
        }
    }
}

/// Sütunun başlığı.
/// The heading of the column.
#[must_use]
pub fn record_heading(column: &str, locale: &Locale) -> &'static str {
    let texts = GalleryTexts::of(locale);
    match column {
        "company" => texts.company,
        "source" => texts.source,
        "total" => texts.total,
        "deal" => texts.deal,
        "due" => texts.due,
        "owner" => texts.owner,
        "stage" => texts.stage,
        "order" => texts.order_number,
        "joined" => texts.order_date,
        "delivery" | "phase" => texts.state,
        "campaign" => texts.campaign,
        "channel" => texts.channel,
        "sent" => texts.sent,
        "opened" => texts.open_rate,
        _ => Words::of(locale).full_name,
    }
}

/// Seçenek sütunlarının seçenekleri.
/// The options of the choice columns.
#[must_use]
pub fn record_options(column: &str, locale: &Locale) -> Vec<(String, String)> {
    let texts = GalleryTexts::of(locale);
    let all: &[(&str, &str)] = match column {
        "source" => &[
            ("web", texts.website),
            ("phone", texts.phone),
            ("fair", texts.event_fair),
            ("advice", texts.advice),
        ],
        "lead" => &[
            ("open", texts.lead_open),
            ("won", texts.lead_won),
            ("lost", texts.lead_lost),
        ],
        "stage" => &[
            ("first", texts.stage_first),
            ("offer", texts.stage_offer),
            ("talk", texts.stage_talk),
            ("won", texts.stage_won),
        ],
        "delivery" => &[("road", texts.on_road), ("done", texts.delivered)],
        "channel" => &[("email", Words::of(locale).email), ("sms", texts.sms)],
        "phase" => &[
            ("planned", texts.planned),
            ("running", texts.column_doing),
            ("done", texts.column_done),
        ],
        _ => &[],
    };
    let owned = |(id, label): &(&str, &str)| ((*id).to_owned(), (*label).to_owned());
    all.iter().map(owned).collect()
}

fn option(column: &str, id: &str, locale: &Locale) -> Cell {
    let all = record_options(column, locale);
    let label = all.into_iter().find(|(own, _)| own == id);
    Cell::choice(id, label.map_or_else(String::new, |(_, label)| label))
}

/// Müşteri adayı. Tutar iki kesir basamağıyla yazılır.
/// A lead. The amount is written with two decimal places.
#[derive(Debug, Clone, Copy)]
pub struct Lead {
    /// Değişmeyen kısa adı.
    /// Its short name, which never changes.
    pub id: &'static str,
    /// Kişinin adı.
    /// The name of the person.
    pub name: &'static str,
    /// Firması.
    /// The company.
    pub company: &'static str,
    source: &'static str,
    total: i64,
    /// Baştaki durumu.
    /// The state at the start.
    pub state: &'static str,
}

const fn lead(
    id: &'static str,
    (name, company): (&'static str, &'static str),
    source: &'static str,
    total: i64,
    state: &'static str,
) -> Lead {
    Lead {
        id,
        name,
        company,
        source,
        total,
        state,
    }
}

/// Uydurma adaylar.
/// The made-up leads.
pub const LEADS: [Lead; 9] = [
    lead("l1", ("Ela Sunar", "Ova Otel"), "web", 18_000_000, "open"),
    lead("l2", ("Bora Tunç", "Liman Kafe"), "fair", 4_250_000, "open"),
    lead(
        "l3",
        ("Sena Uçar", "Yayla Süt"),
        "advice",
        9_600_000,
        "open",
    ),
    lead(
        "l4",
        ("Kaan Eren", "Tepe Klinik"),
        "phone",
        2_750_000,
        "open",
    ),
    lead(
        "l5",
        ("Lale Özen", "Köprü Lojistik"),
        "web",
        31_500_000,
        "open",
    ),
    lead(
        "l6",
        ("Mert Işıl", "Defter Kırtasiye"),
        "fair",
        1_980_000,
        "open",
    ),
    lead(
        "l7",
        ("Pınar Gök", "Mavi Kapı"),
        "advice",
        12_400_000,
        "won",
    ),
    lead("l8", ("Tuna Şen", "Kuzey Çay"), "phone", 7_300_000, "won"),
    lead("l9", ("Yaren Boz", "Ada Butik"), "web", 1_150_000, "lost"),
];

/// Adayın tablodaki satırı.
/// The row of the lead in the table.
#[must_use]
pub fn lead_row(lead: &Lead, locale: &Locale) -> Row {
    Row::new(
        lead.id,
        [
            lead.name.to_owned().into(),
            lead.company.to_owned().into(),
            option("source", lead.source, locale),
            lead.total.into(),
        ],
    )
}

/// Fırsat. Tutar iki kesir basamağıyla yazılır.
/// A deal. The amount is written with two decimal places.
#[derive(Debug, Clone, Copy)]
pub struct Deal {
    /// Değişmeyen kısa adı.
    /// Its short name, which never changes.
    pub id: &'static str,
    /// Müşterinin firması.
    /// The company of the customer.
    pub company: &'static str,
    /// Tutarı.
    /// Its amount.
    pub total: i64,
    /// Kapanması beklenen gün.
    /// The day it is expected to close.
    pub due: Option<Date>,
    /// İlgilenen kişi.
    /// The person who deals with it.
    pub owner: &'static str,
    /// Baştaki aşaması.
    /// The stage at the start.
    pub stage: &'static str,
}

const fn deal(
    id: &'static str,
    company: &'static str,
    total: i64,
    (month, day): (u8, u8),
    owner: &'static str,
    stage: &'static str,
) -> Deal {
    Deal {
        id,
        company,
        total,
        due: Date::new(2027, month, day),
        owner,
        stage,
    }
}

/// Uydurma fırsatlar.
/// The made-up deals.
pub const DEALS: [Deal; 7] = [
    deal(
        "hotel",
        "Ova Otel",
        18_000_000,
        (2, 12),
        "Ada Brook",
        "first",
    ),
    deal(
        "move",
        "Köprü Lojistik",
        31_500_000,
        (3, 5),
        "Deniz Kaya",
        "first",
    ),
    deal(
        "kitchen",
        "Liman Kafe",
        4_250_000,
        (1, 22),
        "Omar Salim",
        "offer",
    ),
    deal(
        "office",
        "Tepe Klinik",
        2_750_000,
        (1, 18),
        "Grace Field",
        "offer",
    ),
    deal("care", "Yayla Süt", 9_600_000, (1, 15), "Ada Brook", "talk"),
    deal("tea", "Kuzey Çay", 7_300_000, (1, 4), "Omar Salim", "won"),
    deal(
        "lesson",
        "Mavi Kapı",
        12_400_000,
        (1, 8),
        "Deniz Kaya",
        "won",
    ),
];

/// Fırsatın aşamaları, soldan sağa.
/// The stages of a deal, in order.
pub const STAGES: [&str; 4] = ["first", "offer", "talk", "won"];

/// Fırsatın adı.
/// The name of the deal.
#[must_use]
pub fn deal_name(id: &str, locale: &Locale) -> &'static str {
    let texts = GalleryTexts::of(locale);
    match id {
        "hotel" => texts.deal_hotel,
        "move" => texts.deal_move,
        "kitchen" => texts.deal_kitchen,
        "office" => texts.deal_office,
        "care" => texts.deal_care,
        "tea" => texts.deal_tea,
        _ => texts.deal_lesson,
    }
}

/// Fırsatın, verilen aşamadaki satırı.
/// The row of the deal at the given stage.
#[must_use]
pub fn deal_row(deal: &Deal, stage: &str, locale: &Locale) -> Row {
    Row::new(
        deal.id,
        [
            deal_name(deal.id, locale).to_owned().into(),
            deal.company.to_owned().into(),
            deal.total.into(),
            deal.due.into(),
            deal.owner.to_owned().into(),
            option("stage", stage, locale),
        ],
    )
}

/// Aşamaların toplam tutarı.
/// The total amount of the stages.
#[must_use]
pub fn stage_chart(totals: [i64; 4], locale: &Locale) -> Chart {
    let names = record_options("stage", locale)
        .into_iter()
        .map(|(_, name)| name);
    Chart::new(ChartKind::Columns, ColumnKind::Money(Currency::LIRA), names)
        .with(GalleryTexts::of(locale).total, totals)
}

/// Uydurma siparişler.
/// The made-up orders.
#[must_use]
pub fn orders(locale: &Locale) -> Vec<Row> {
    let row = |number: i64, company: &str, day, total: i64, delivery| {
        let cells = [
            format!("S-{number}").into(),
            company.to_owned().into(),
            Date::new(2026, 12, day).into(),
            total.into(),
            option("delivery", delivery, locale),
        ];
        Row::new(format!("s{number}"), cells)
    };
    vec![
        row(1_047, "Kuzey Çay", 24, 7_300_000, "road"),
        row(1_046, "Mavi Kapı", 23, 12_400_000, "road"),
        row(1_045, "Liman Kafe", 21, 1_260_000, "road"),
        row(1_044, "Yayla Süt", 17, 3_480_000, "done"),
        row(1_043, "Ova Otel", 14, 8_900_000, "done"),
        row(1_042, "Tepe Klinik", 9, 640_000, "done"),
        row(1_041, "Ada Butik", 3, 215_050, "done"),
    ]
}

/// Siparişlerin müşterilere göre tutarı.
/// The amount of the orders by customer.
#[must_use]
pub fn order_chart(locale: &Locale) -> Chart {
    let (names, totals): (Vec<_>, Vec<_>) = orders(locale)
        .into_iter()
        .filter_map(|row| match (&row.cells[1], &row.cells[3]) {
            (Cell::Text(name), Cell::Number(total)) => Some((name.clone(), *total)),
            _ => None,
        })
        .unzip();
    let money = ColumnKind::Money(Currency::LIRA);
    Chart::new(ChartKind::Columns, money, names).with(GalleryTexts::of(locale).total, totals)
}

/// Uydurma kampanyalar. Başlamamış kampanyanın sayıları boştur.
/// The made-up campaigns. The numbers of a campaign that has not started are empty.
#[must_use]
pub fn campaigns(locale: &Locale) -> Vec<Row> {
    let texts = GalleryTexts::of(locale);
    let row = |id: &str, name: &str, channel, sent: Option<i64>, opened: Option<i64>, phase| {
        let cells = [
            name.to_owned().into(),
            option("channel", channel, locale),
            sent.into(),
            opened.into(),
            option("phase", phase, locale),
        ];
        Row::new(id, cells)
    };
    let (sale, back) = (texts.campaign_sale, texts.campaign_back);
    let (news, fair) = (texts.campaign_news, texts.campaign_fair);
    vec![
        row("sale", sale, "email", None, None, "planned"),
        row("back", back, "sms", Some(1_240), Some(612), "running"),
        row("news", news, "email", Some(3_860), Some(418), "done"),
        row("fair", fair, "email", Some(2_150), Some(537), "done"),
    ]
}

/// Kampanyaların gönderilen ve açılan iletileri.
/// The messages of the campaigns that were sent and opened.
#[must_use]
pub fn campaign_chart(locale: &Locale) -> Chart {
    let texts = GalleryTexts::of(locale);
    let names = [
        texts.campaign_back,
        texts.campaign_news,
        texts.campaign_fair,
    ];
    Chart::new(ChartKind::Columns, ColumnKind::Number(0), names)
        .with(texts.sent, [1_240, 3_860, 2_150])
        .with(texts.opened, [759, 1_613, 1_155])
}
