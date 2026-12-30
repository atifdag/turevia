//! Yavaş bağlantı örnekleri: beklerken tablo, sayfa ve uzun iş ne gösterir. Yanıtlar taklittir ve
//! seçilen hızda gelir.
//! Slow connection examples: what a table, a page and long work show while waiting. The answers are
//! imitated and come at the chosen speed.

use std::time::Duration;

use gallery_common::{GalleryTexts, customer_heading, customer_table, customers};
use leptos::prelude::*;
use turevia::data::{Cell, Row, Table};
use turevia::locale::fill;
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Tone};
use turevia::web::{
    Alert, Button, Card, Details, Loading, Notice, PersonCard, Progress, Segments, SettingRow,
    SettingsCard, Skeleton, TableView, Tabs, text, use_locale, use_notices,
};

use crate::work::Stream;

/// Rapora yazılacak müşteri sayısı ve bir adımda yazılan.
/// The number of customers to write to the report and the ones written in a step.
const TOTAL: i64 = 120;
const PART: i64 = 4;

/// Taklit bağlantının hızı.
/// The speed of the imitated connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Speed {
    Fast,
    Slow,
    Lost,
}

impl Speed {
    const fn time(self) -> Duration {
        match self {
            Self::Fast => Duration::from_millis(150),
            Self::Slow => Duration::from_secs(3),
            Self::Lost => Duration::from_millis(1500),
        }
    }
}

/// İsteğin durumu.
/// The state of a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Idle,
    Busy,
    Failed,
    Done,
}

/// Taklit sunucuya giden istek.
/// A request to the imitated server.
#[derive(Clone, Copy)]
struct Request {
    speed: RwSignal<Speed>,
    state: RwSignal<State>,
    turn: StoredValue<usize>,
}

impl Request {
    fn new(speed: RwSignal<Speed>, state: State) -> Self {
        Self {
            speed,
            state: RwSignal::new(state),
            turn: StoredValue::new(0),
        }
    }

    fn is(self, state: State) -> bool {
        self.state.get() == state
    }

    /// İsteği gönderir, yanıt gelince `done` çalışır. `slower`, yanıtın kaç kat geç geleceğidir.
    /// Sends the request and runs `done` when the answer comes. `slower` tells how many times later
    /// the answer comes.
    fn send(self, slower: u32, done: impl FnOnce() + 'static) {
        let turn = self.turn.get_value() + 1;
        self.turn.set_value(turn);
        self.state.set(State::Busy);
        let speed = self.speed.get_untracked();
        let answer = move || {
            // Bu arada yeni istek gittiyse veya sekme kapandıysa eski yanıt kullanılmaz.
            // An old answer is not used if a new request was sent or the tab was closed meanwhile.
            if self.turn.try_get_value() != Some(turn) {
                return;
            }
            if speed == Speed::Lost {
                self.state.set(State::Failed);
            } else {
                self.state.set(State::Done);
                done();
            }
        };
        set_timeout(answer, speed.time() * slower);
    }
}

/// Yükleme örneklerinin sayfası: üstte bağlantının hızı, altında sekmeler.
/// The page of the loading examples: the speed of the connection above, the tabs below.
#[component]
pub fn Loads() -> impl IntoView {
    let locale = use_locale();
    let speed = RwSignal::new(Speed::Slow);
    let tab = RwSignal::new(0_usize);
    let speeds = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        vec![
            (Speed::Fast, texts.load_fast.to_owned()),
            (Speed::Slow, texts.load_slow.to_owned()),
            (Speed::Lost, texts.load_lost.to_owned()),
        ]
    });
    let tabs = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        let names = [texts.load_table, texts.load_page, texts.load_work];
        names
            .map(ToOwned::to_owned)
            .into_iter()
            .enumerate()
            .collect()
    });
    // Sekme açılınca yeniden yüklenir; beklerken görünen, her seferinde baştan izlenir.
    // A tab loads again when it is opened; what is seen while waiting is watched from the start
    // every time.
    let inside = move || match tab.get() {
        0 => view! { <SlowTable speed /> }.into_any(),
        1 => view! { <SlowPage speed /> }.into_any(),
        _ => view! { <LongWork speed /> }.into_any(),
    };
    view! {
        <SettingsCard>
            <SettingRow
                label=text(|t: &GalleryTexts| t.load_speed)
                help=text(|t: &GalleryTexts| t.load_speed_help)
            >
                <Segments
                    name="load-speed"
                    label=text(|t: &GalleryTexts| t.load_speed)
                    options=speeds
                    selected=speed
                    on_select=move |one| speed.set(one)
                />
            </SettingRow>
        </SettingsCard>
        <Tabs
            id="loads"
            label=text(|t: &GalleryTexts| t.loads)
            options=tabs
            selected=tab
            on_select=move |index| tab.set(index)
        >
            <div class="stack">{inside}</div>
        </Tabs>
    }
}

/// İstek olmadıysa görünen uyarı; düğmesi isteği yineler.
/// The alert seen when a request failed; its button sends the request again.
#[component]
fn Failed(request: Request, #[prop(into)] on_retry: Callback<()>) -> impl IntoView {
    view! {
        <Show when=move || request.is(State::Failed)>
            <Alert tone=Tone::Danger text=text(|t: &GalleryTexts| t.load_failed)>
                <Button label=text(|w: &Words| w.retry) icon=Icon::Refresh on_press=on_retry />
            </Alert>
        </Show>
    }
}

/// Sayfası ve sıralaması sunucudan gelen tablo. İlk yüklemede taslak görünür; sonrakilerde eski
/// satırlar yerinde kalır.
/// A table whose pages and order come from the server. A placeholder is seen at the first loading;
/// later the old rows stay in place.
#[component]
fn SlowTable(speed: RwSignal<Speed>) -> impl IntoView {
    let locale = use_locale();
    let table = RwSignal::new(customer_table());
    let request = Request::new(speed, State::Busy);
    // Sunucunun son yanıtladığı istek; ilk yanıta kadar boştur.
    // The request that the server answered last; empty until the first answer.
    let answered = RwSignal::new(None::<Table>);
    let load = move || {
        let asked = table.get_untracked();
        request.send(1, move || answered.set(Some(asked)));
    };
    let asked = Memo::new(move |_| table.with(Table::query));
    Effect::new(move |_| {
        asked.track();
        load();
    });
    let found = Memo::new(move |_| {
        let Some(asked) = answered.get() else {
            return (Vec::<Row>::new(), 0);
        };
        let locale = locale.get();
        let all = customers(&locale);
        let found = asked.found(&all, &locale);
        let page = found[asked.range(found.len())].iter();
        (page.map(|index| all[*index].clone()).collect(), found.len())
    });
    let first = move || {
        answered.set(None);
        load();
    };
    let busy = Signal::derive(move || request.is(State::Busy));
    // İlk istek olmadıysa gösterilecek tablo da yoktur.
    // If the first request failed there is no table to show either.
    let has_table = move || answered.with(Option::is_some) || !request.is(State::Failed);
    view! {
        <Failed request on_retry=load />
        <div hidden=move || !has_table()>
            <TableView
                label=text(|t: &GalleryTexts| t.customers)
                table
                rows=Signal::derive(move || found.get().0)
                total=Signal::derive(move || found.get().1)
                heading=move |column| customer_heading(column, &locale.get()).to_owned()
                busy
            >
                <Button label=text(|t: &GalleryTexts| t.load_first) on_press=first />
                <Button
                    label=text(|w: &Words| w.refresh)
                    icon=Icon::Refresh
                    disabled=busy
                    on_press=load
                />
            </TableView>
        </div>
    }
}

/// Bölümleri ayrı ayrı gelen sayfa: gelen bölüm ötekini beklemeden görünür.
/// A page whose parts come one by one: a part that has come is seen without waiting for the other.
#[component]
fn SlowPage(speed: RwSignal<Speed>) -> impl IntoView {
    let locale = use_locale();
    let own = Request::new(speed, State::Busy);
    let stream = Request::new(speed, State::Busy);
    let load_own = move || own.send(1, || ());
    let load_stream = move || stream.send(2, || ());
    let load = move || {
        load_own();
        load_stream();
    };
    Effect::new(move |_| load());
    let customer = Memo::new(move |_| customers(&locale.get()).into_iter().next());
    let details = Signal::derive(move || {
        let locale = locale.get();
        let table = customer_table();
        let cells = customer.get().map(|row| row.cells).unwrap_or_default();
        let detail = |(column, cell): (&turevia::data::Column, Cell)| {
            let label = customer_heading(column.id(), &locale).to_owned();
            (label, cell.format(column.kind(), &locale))
        };
        table
            .columns()
            .zip(cells)
            .skip(1)
            .map(detail)
            .collect::<Vec<_>>()
    });
    let name = move || match customer.get().and_then(|row| row.cells.into_iter().next()) {
        Some(Cell::Text(name)) => name,
        _ => String::new(),
    };
    let busy = Signal::derive(move || own.is(State::Busy) || stream.is(State::Busy));
    view! {
        <div class="row">
            <Button
                label=text(|w: &Words| w.refresh)
                icon=Icon::Refresh
                disabled=busy
                on_press=load
            />
        </div>
        <Card>
            <div class="stack">
                <Failed request=own on_retry=load_own />
                <Show when=move || own.is(State::Busy)>
                    <Loading label=text(|t: &GalleryTexts| t.load_customer) />
                    <Skeleton rows=5 />
                </Show>
                <Show when=move || own.is(State::Done)>
                    {move || view! { <PersonCard name=name() /> }}
                    <Details rows=details />
                </Show>
            </div>
        </Card>
        <section class="stack">
            <h2>{text(|t: &GalleryTexts| t.stream)}</h2>
            <Failed request=stream on_retry=load_stream />
            <Show when=move || stream.is(State::Busy)>
                <Loading label=text(|t: &GalleryTexts| t.load_stream) />
                <Skeleton rows=3 />
            </Show>
            <Show when=move || stream.is(State::Done)>
                <Stream />
            </Show>
        </section>
    }
}

/// Uzun işler: ne kadarının bittiği bilinen rapor ve ne kadar süreceği bilinmeyen bağlantı.
/// Long work: a report whose finished part is known and a connection whose length is not.
#[component]
fn LongWork(speed: RwSignal<Speed>) -> impl IntoView {
    let locale = use_locale();
    let notices = use_notices();
    let say = move |pick: fn(&GalleryTexts) -> &'static str| {
        let text = pick(GalleryTexts::of(&locale.get_untracked()));
        notices.show(Notice::success(text));
    };
    // Yazılan müşteri sayısı; iş başlamadıysa boştur.
    // The number of customers written; empty if the work has not started.
    let written = RwSignal::new(None::<i64>);
    let stopped = RwSignal::new(false);
    let timer = StoredValue::new_local(None::<IntervalHandle>);
    let step = move || {
        let Some(count) = written.get_untracked().filter(|_| !stopped.get_untracked()) else {
            return;
        };
        // Kopuk bağlantıda iş yarıda durur; yeniden denenince kaldığı yerden sürer.
        // On a lost connection the work stops halfway; it goes on from there when tried again.
        if count >= TOTAL / 2 && speed.get_untracked() == Speed::Lost {
            stopped.set(true);
        } else if count + PART < TOTAL {
            written.set(Some(count + PART));
        } else {
            written.set(None);
            say(|t| t.load_report_done);
        }
    };
    Effect::new(move |_| {
        timer.set_value(set_interval_with_handle(step, Duration::from_millis(200)).ok());
    });
    on_cleanup(move || {
        if let Some(timer) = timer.try_get_value().flatten() {
            timer.clear();
        }
    });
    let start = move || {
        stopped.set(false);
        written.set(Some(0));
    };
    let retry = move || {
        speed.set(Speed::Slow);
        stopped.set(false);
    };
    let is_running = move || written.with(Option::is_some);
    let share = Signal::derive(move || {
        let count = written.get().unwrap_or_default();
        u8::try_from(count * 100 / TOTAL).ok()
    });
    let count = move || {
        let locale = locale.get();
        let text = GalleryTexts::of(&locale).load_report_count;
        let count = written.get().unwrap_or_default();
        let values = [("done", count.into()), ("total", TOTAL.into())];
        fill(text, &locale, &values)
    };
    let connection = Request::new(speed, State::Idle);
    let connect = move || connection.send(1, move || say(|t| t.load_connected));
    let connecting = Signal::derive(move || connection.is(State::Busy));
    view! {
        <Card>
            <div class="stack" id="report">
                <h2>{text(|t: &GalleryTexts| t.load_report)}</h2>
                <Show
                    when=is_running
                    fallback=move || {
                        view! {
                            <div class="row">
                                <Button
                                    label=text(|t: &GalleryTexts| t.load_report_start)
                                    kind=ButtonKind::Primary
                                    on_press=start
                                />
                            </div>
                        }
                    }
                >
                    <Progress label=text(|t: &GalleryTexts| t.exporting) value=share />
                    <p class="muted">{count}</p>
                    <Show when=move || stopped.get()>
                        <Alert text=text(|t: &GalleryTexts| t.load_report_failed)>
                            <Button
                                label=text(|w: &Words| w.retry)
                                icon=Icon::Refresh
                                on_press=retry
                            />
                        </Alert>
                    </Show>
                    <div class="row">
                        <Button
                            label=text(|w: &Words| w.cancel)
                            on_press=move || written.set(None)
                        />
                    </div>
                </Show>
            </div>
        </Card>
        <Card>
            <div class="stack" id="connection">
                <h2>{text(|t: &GalleryTexts| t.load_connection)}</h2>
                <p class="plain">{text(|t: &GalleryTexts| t.load_connection_help)}</p>
                <Failed request=connection on_retry=connect />
                <Show when=move || connecting.get()>
                    <Progress label=text(|t: &GalleryTexts| t.connecting) />
                </Show>
                <div class="row">
                    <Button
                        label=text(|t: &GalleryTexts| t.load_connect)
                        icon=Icon::Refresh
                        disabled=connecting
                        on_press=connect
                    />
                </div>
            </div>
        </Card>
    }
}
