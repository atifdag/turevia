use std::f64::consts::TAU;
use std::fmt::Write;

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use turevia_data::{Bar, Change, Chart, ChartKind, Entry, trend};
use turevia_locale::Direction;
use turevia_messages::Words;
use turevia_theme::Icon;

use crate::css::css;
use crate::measure::Probe;
use crate::status::percent;
use crate::{EmptyState, IconButton, IconView, text, use_locale};

/// Ölçülene kadar eksende yer olduğu varsayılan harf sayısı.\
/// The number of letters the axis is taken to have room for until it is measured.
const ROOM: f64 = 60.0;

/// Üstünde gezilince ve ok tuşlarıyla değerleri okunan grafik. Aynı değerler tablo olarak da
/// görünür.\
/// A chart whose values are read on hovering and with the arrow keys. The same values can also be
/// seen as a table.
#[component]
pub fn ChartView(
    /// Grafiğin ekran okuyucuda okunan adı.\
    /// The name of the chart read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Değerleri.\
    /// Its values.
    #[prop(into)]
    chart: Signal<Chart>,
) -> impl IntoView {
    let locale = use_locale();
    let as_table = RwSignal::new(false);
    let legend = move || {
        let entries = chart.with(|chart| chart.legend(&locale.get()));
        let entry = |entry: Entry| view! { <li>{entry_view(entry)}</li> };
        entries.into_iter().map(entry).collect_view()
    };
    let (table, drawing) = (
        text(|w: &Words| w.show_table),
        text(|w: &Words| w.show_chart),
    );
    let body = move || {
        if chart.with(Chart::is_empty) {
            view! { <EmptyState title=text(|w: &Words| w.no_records) /> }.into_any()
        } else if as_table.get() {
            view! { <Sheet label chart /> }.into_any()
        } else {
            view! { <Plot label chart /> }.into_any()
        }
    };
    view! {
        <div class="tv-chart">
            <div class="tv-chart-head">
                <ul class="tv-legend">{legend}</ul>
                <IconButton
                    icon=Signal::derive(move || {
                        if as_table.get() { Icon::Chart } else { Icon::Table }
                    })
                    label=Signal::derive(move || {
                        if as_table.get() { drawing.get() } else { table.get() }
                    })
                    on_press=move || as_table.update(|table| *table = !*table)
                />
            </div>
            {body}
        </div>
    }
    .into_any()
}

fn series_color(color: usize) -> String {
    format!("--series:var(--tv-series-{})", color + 1)
}

fn entry_view(entry: Entry) -> impl IntoView {
    view! {
        <span class="tv-series-key" style=css(series_color(entry.color))></span>
        <bdi>{entry.name}</bdi>
        {(!entry.value.is_empty())
            .then(|| view! { <bdi class="tv-entry-value">{entry.value}</bdi> })}
    }
}

#[component]
fn Sheet(label: Signal<String>, chart: Signal<Chart>) -> impl IntoView {
    let locale = use_locale();
    let head = move || {
        chart.with(|chart| {
            let ring = chart.kind() == ChartKind::Ring;
            let name = |name: &String| view! { <th scope="col" class="tv-number"><bdi>{name.clone()}</bdi></th> };
            (!ring).then(|| {
                let names = chart.series().iter().map(|one| name(&one.name));
                view! { <thead><tr><td></td>{names.collect_view()}</tr></thead> }
            })
        })
    };
    let rows = move || {
        let locale = locale.get();
        chart.with(|chart| {
            let row = |at: usize| {
                let (label, entries) = chart.read(at, &locale);
                let label = match entries.first() {
                    Some(entry) if label.is_empty() => entry.name.clone(),
                    _ => label,
                };
                let value =
                    |entry: Entry| view! { <td class="tv-number"><bdi>{entry.value}</bdi></td> };
                let values = entries.into_iter().map(value).collect_view();
                view! { <tr><th scope="row"><bdi>{label}</bdi></th>{values}</tr> }
            };
            (0..chart.count()).map(row).collect_view()
        })
    };
    view! {
        <div class="tv-table-scroll" tabindex="0">
            <table class="tv-table" aria-label=move || label.get()>
                {head}
                <tbody>{rows}</tbody>
            </table>
        </div>
    }
    .into_any()
}

/// Çizim ve üstünde gezinme. Ekran okuyucu, okunan yeri değişen bir değer gibi söyler.\
/// The drawing and walking on it. The screen reader tells the read place like a value that changes.
#[component]
fn Plot(label: Signal<String>, chart: Signal<Chart>) -> impl IntoView {
    let locale = use_locale();
    let active = RwSignal::new(None::<usize>);
    let count = move || chart.with(Chart::count);
    let on_key = move |event: KeyboardEvent| {
        let last = count().saturating_sub(1);
        let at = active.get_untracked();
        let back = locale.get_untracked().direction == Direction::RightToLeft;
        let next = match event.key().as_str() {
            "Escape" if at.is_some() => {
                event.stop_propagation();
                None
            }
            "Home" => Some(0),
            "End" => Some(last),
            key @ ("ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown") => {
                let forward = match key {
                    "ArrowRight" => !back,
                    "ArrowLeft" => back,
                    key => key == "ArrowDown",
                };
                Some(match at {
                    Some(at) if forward => (at + 1).min(last),
                    Some(at) => at.saturating_sub(1),
                    None => 0,
                })
            }
            _ => return,
        };
        event.prevent_default();
        active.set(next);
    };
    let kind = Memo::new(move |_| chart.with(Chart::kind));
    let drawing = move || match kind.get() {
        ChartKind::Ring => view! { <Ring chart active /> }.into_any(),
        _ => view! { <Axes chart active /> }.into_any(),
    };
    view! {
        <div
            class="tv-plot"
            role="slider"
            tabindex="0"
            aria-readonly="true"
            aria-label=move || label.get()
            aria-valuemin="1"
            aria-valuemax=move || count().to_string()
            aria-valuenow=move || (active.get().unwrap_or(0) + 1).to_string()
            aria-valuetext=move || {
                chart.with(|chart| chart.say(active.get().unwrap_or(0), &locale.get()))
            }
            on:keydown=on_key
            on:focus=move |_| active.update(|at| *at = at.or(Some(0)))
            on:blur=move |_| active.set(None)
            on:pointerleave=move |_| active.set(None)
        >
            {drawing}
        </div>
    }
    .into_any()
}

fn part(value: f64) -> f64 {
    (value * 100_000.0).round() / 1_000.0
}

#[component]
fn Axes(chart: Signal<Chart>, active: RwSignal<Option<usize>>) -> impl IntoView {
    let locale = use_locale();
    let room = RwSignal::new(ROOM);
    let step = Memo::new(move |_| chart.with(|chart| chart.label_step(room.get())));
    let body = move || {
        let locale = locale.get();
        let own = chart;
        chart.with(|chart| {
            let across = chart.kind() == ChartKind::Bars;
            // Tek serili çubuğun değeri ucunda yazar; eksene gerek kalmaz.
            // The value of a bar with one series is written at its end; no axis is needed.
            let tips = across && chart.series().len() == 1;
            let ticks = chart.ticks(&locale);
            let zero = ticks.iter().find(|tick| tick.zero).map_or(0.0, |tick| tick.place);
            let axis = ticks.iter().filter(|_| !tips).map(|tick| {
                let style = format!("--at:{}%", part(tick.place));
                view! { <span style=css(style)><bdi>{tick.text.clone()}</bdi></span> }
            });
            let grid = ticks.iter().filter(|tick| !tips || tick.zero).map(|tick| {
                let class = if tick.zero { "tv-grid tv-zero" } else { "tv-grid" };
                view! { <i class=class style=css(format!("--at:{}%", part(tick.place)))></i> }
            });
            let (axis, grid) = (axis.collect_view(), grid.collect_view());
            let labels = label_views(chart, step, across);
            let longest = |chart: &Chart| {
                let values = chart.series()[0].values.iter().flatten();
                let letters = values.map(|value| chart.write(*value, &locale).chars().count());
                letters.max().unwrap_or(0) + 1
            };
            let room = if tips { longest(chart) } else { 0 };
            let bands = band_views(chart, active, tips.then_some(&locale));
            let lines = matches!(chart.kind(), ChartKind::Lines | ChartKind::Areas)
                .then(|| line_views(chart, active, zero));
            let class = if across { "tv-axes tv-across" } else { "tv-axes" };
            view! {
                <div class=class style=css(format!("--count:{};--tips:{room}ch", chart.count()))>
                    <div class="tv-axis" aria-hidden="true">{axis}</div>
                    <div class="tv-labels" aria-hidden="true">{labels}</div>
                    <div class="tv-canvas">{grid}{bands}{lines}<Tip active chart=own hidden=tips /></div>
                </div>
            }
        })
    };
    view! {
        {body}
        <Probe room />
    }
    .into_any()
}

fn label_views(chart: &Chart, step: Memo<usize>, across: bool) -> impl IntoView + use<> {
    let count = chart.count();
    let label = |(at, label): (usize, &String)| {
        let label = label.clone();
        // Sona yakın başlık yarısıyla dışarı taşardı.
        // A label close to the end would stick out by half.
        let shown = move || {
            let step = step.get();
            across || (at % step == 0 && (step == 1 || at + step.div_ceil(2) <= count))
        };
        view! { <span><bdi>{move || shown().then(|| label.clone())}</bdi></span> }
    };
    let labels = chart.labels().iter().enumerate();
    labels.map(label).collect_view()
}

fn band_views(
    chart: &Chart,
    active: RwSignal<Option<usize>>,
    tips: Option<&turevia_locale::Locale>,
) -> impl IntoView + use<> {
    let bars = match chart.kind() {
        ChartKind::Lines | ChartKind::Areas => Vec::new(),
        _ => chart.bars(),
    };
    let stacked = chart.kind() == ChartKind::Stacked;
    let band = |label: usize| {
        let own = |series: Option<usize>| {
            let same =
                |bar: &&Bar| bar.label == label && series.is_none_or(|one| bar.series == one);
            let bar = |bar: &Bar| bar_view(chart, bar);
            bars.iter().filter(same).map(bar).collect_view()
        };
        let slots: Vec<_> = if stacked {
            vec![own(None)]
        } else if bars.is_empty() {
            Vec::new()
        } else {
            (0..chart.series().len())
                .map(|one| own(Some(one)))
                .collect()
        };
        let slots = slots
            .into_iter()
            .map(|bars| view! { <div class="tv-slot">{bars}</div> });
        let slots = slots.collect_view();
        let tip = tips.and_then(|locale| {
            let value = chart.series()[0].values.get(label).copied().flatten()?;
            let end = bars.iter().find(|bar| bar.label == label);
            let place = end.map_or(0.0, |bar| bar.end.max(bar.start));
            let style = format!("--at:{}%", part(place));
            let value = chart.write(value, locale);
            Some(view! { <span class="tv-bar-tip" style=css(style)><bdi>{value}</bdi></span> })
        });
        view! {
            <div
                class="tv-band"
                class:tv-active=move || active.get() == Some(label)
                style=css(format!("--label:{label}"))
                on:pointerenter=move |_| active.set(Some(label))
            >
                {slots}
                {tip}
            </div>
        }
    };
    (0..chart.count()).map(band).collect_view()
}

fn bar_view(chart: &Chart, bar: &Bar) -> impl IntoView + use<> {
    let mut class = "tv-bar".to_owned();
    if bar.end < bar.start {
        class.push_str(" tv-down");
    }
    if bar.outer {
        class.push_str(" tv-outer");
    }
    let style = format!(
        "{};--at:{}%;--long:{}%",
        series_color(chart.series()[bar.series].color),
        part(bar.start.min(bar.end)),
        part((bar.end - bar.start).abs()),
    );
    view! { <i class=class style=css(style)></i> }
}

/// Noktaları 1000 birimlik karede SVG yoluna çevirir.\
/// Turns the points into an SVG path in a square of 1000 units.
fn path(points: &[(f64, f64)]) -> String {
    let mut out = String::new();
    for (at, (x, y)) in points.iter().enumerate() {
        let letter = if at == 0 { 'M' } else { 'L' };
        let _ = write!(out, "{letter}{:.1} {:.1}", x * 1000.0, (1.0 - y) * 1000.0);
    }
    out
}

fn filled(points: &[(f64, f64)], base: f64) -> String {
    let ends = [points.last(), points.first()].into_iter().flatten();
    let floor = ends.map(|(x, _)| (*x, base));
    path(&points.iter().copied().chain(floor).collect::<Vec<_>>()) + "Z"
}

fn dot_view(color: usize, x: f64, y: f64) -> impl IntoView {
    let style = format!("{};--x:{}%;--y:{}%", series_color(color), part(x), part(y));
    view! { <i class="tv-point" style=css(style)></i> }
}

fn line_views(chart: &Chart, active: RwSignal<Option<usize>>, zero: f64) -> impl IntoView + use<> {
    let runs = chart.runs();
    let color = |series: usize| chart.series()[series].color;
    let washes = runs
        .iter()
        .filter(|_| chart.kind() == ChartKind::Areas)
        .map(|run| {
            let style = series_color(color(run.series));
            view! { <path class="tv-wash" style=css(style) d=filled(&run.points, zero)></path> }
        });
    let washes = washes.collect_view();
    let strokes = runs.iter().map(|run| {
        let style = series_color(color(run.series));
        view! { <path class="tv-stroke" style=css(style) d=path(&run.points)></path> }
    });
    let strokes = strokes.collect_view();
    let alone = runs.iter().filter(|run| run.points.len() == 1);
    let alone = alone.map(|run| dot_view(color(run.series), run.points[0].0, run.points[0].1));
    let alone = alone.collect_view();
    let colors: Vec<_> = chart.series().iter().map(|one| one.color).collect();
    let middles: Vec<_> = (0..chart.count()).map(|at| chart.middle(at)).collect();
    let points: Vec<_> = (0..chart.count()).map(|at| chart.points(at)).collect();
    // Gezilmiyorken her serinin son noktası görünür.
    // While not walking, the last point of each series is seen.
    let mut last = vec![None; colors.len()];
    for run in &runs {
        last[run.series] = run.points.last().copied();
    }
    let dots = move || match active.get().filter(|at| *at < middles.len()) {
        Some(at) => {
            let dot = |(series, y): &(usize, f64)| dot_view(colors[*series], middles[at], *y);
            let dots = points[at].iter().map(dot).collect_view();
            let style = format!("--x:{}%", part(middles[at]));
            view! { <i class="tv-cursor" style=css(style)></i>{dots} }.into_any()
        }
        None => {
            let own = last.iter().zip(&colors);
            let dot = own.filter_map(|(point, color)| point.map(|(x, y)| dot_view(*color, x, y)));
            dot.collect_view().into_any()
        }
    };
    view! {
        <svg viewBox="0 0 1000 1000" preserveAspectRatio="none" aria-hidden="true">
            {washes}
            {strokes}
        </svg>
        {alone}
        {dots}
    }
}

#[component]
fn Tip(active: RwSignal<Option<usize>>, chart: Signal<Chart>, hidden: bool) -> impl IntoView {
    let locale = use_locale();
    move || {
        let at = active.get().filter(|_| !hidden)?;
        chart.with(|chart| {
            if at >= chart.count() {
                return None;
            }
            let (label, entries) = chart.read(at, &locale.get());
            let entry = |entry: Entry| view! { <div>{entry_view(entry)}</div> };
            let entries = entries.into_iter().map(entry).collect_view();
            let middle = chart.middle(at);
            let (class, place) = if middle < 0.5 {
                ("tv-chart-tip", middle)
            } else {
                ("tv-chart-tip tv-before", 1.0 - middle)
            };
            let style = format!("--x:{}%;--y:{}%", part(place), part(middle));
            Some(view! {
                <div class=class style=css(style) aria-hidden="true">
                    <strong><bdi>{label}</bdi></strong>
                    {entries}
                </div>
            })
        })
    }
}

/// Dilimin yolu. Tam tur tek yayla çizilemediği için her dilim iki yaydan oluşur.\
/// The path of a slice. A full turn cannot be drawn with one arc, so each slice has two.
fn slice_path(start: f64, end: f64) -> String {
    const OUTER: f64 = 49.0;
    const INNER: f64 = 33.0;
    let middle = f64::midpoint(start, end);
    let mut out = String::new();
    let mut add = |mark: &str, radius: f64, turn: f64| {
        let (x, y) = (
            50.0 + radius * (turn * TAU).sin(),
            50.0 - radius * (turn * TAU).cos(),
        );
        let _ = write!(out, "{mark}{x:.3} {y:.3}");
    };
    let outer = format!("A{OUTER} {OUTER} 0 0 1 ");
    let inner = format!("A{INNER} {INNER} 0 0 0 ");
    add("M", OUTER, start);
    add(&outer, OUTER, middle);
    add(&outer, OUTER, end);
    add("L", INNER, end);
    add(&inner, INNER, middle);
    add(&inner, INNER, start);
    out + "Z"
}

#[component]
fn Ring(chart: Signal<Chart>, active: RwSignal<Option<usize>>) -> impl IntoView {
    let locale = use_locale();
    let slices = move || {
        chart.with(|chart| {
            let slice = |slice: turevia_data::Slice| {
                let own = slice.series;
                view! {
                    <path
                        class="tv-slice"
                        class:tv-active=move || active.get() == Some(own)
                        style=css(series_color(chart.series()[own].color))
                        d=slice_path(slice.start, slice.end)
                        on:pointerenter=move |_| active.set(Some(own))
                    ></path>
                }
            };
            chart.slices().into_iter().map(slice).collect_view()
        })
    };
    let middle = move || {
        let locale = locale.get();
        chart.with(|chart| {
            let own = active.get().and_then(|at| chart.read(at, &locale).1.pop());
            let (value, name) = own.map_or_else(
                || (chart.total(&locale), None),
                |entry| (entry.value, Some(entry.name)),
            );
            view! { <strong><bdi>{value}</bdi></strong>{name.map(|name| view! { <bdi>{name}</bdi> })} }
        })
    };
    view! {
        <div class="tv-ring">
            <svg class="tv-slices" viewBox="0 0 100 100" aria-hidden="true" class:tv-active=move || active.get().is_some()>
                {slices}
            </svg>
            <div class="tv-ring-middle" aria-hidden="true">{middle}</div>
        </div>
    }
    .into_any()
}

/// Tek bir değeri, değişimini ve eğilimini gösteren kart.\
/// A card that shows one value, its change and its trend.
#[component]
pub fn SummaryCard(
    /// Değerin adı.\
    /// The name of the value.
    #[prop(into)]
    label: Signal<String>,
    /// Yazılmış değer.\
    /// The written value.
    #[prop(into)]
    value: Signal<String>,
    /// Öncekine göre değişimi.\
    /// Its change compared with the one before.
    #[prop(optional, into)]
    change: Signal<Option<Change>>,
    /// Eğilim çizgisinin değerleri, eskiden yeniye.\
    /// The values of the trend line, from old to new.
    #[prop(optional, into)]
    values: Signal<Vec<i64>>,
) -> impl IntoView {
    let locale = use_locale();
    let change = move || {
        let locale = locale.get();
        change.get().map(|change| {
            let words = Words::of(&locale);
            let (class, icon, word) = match change.percent {
                0 => ("tv-change", None, ""),
                by => (
                    if change.good {
                        "tv-change tv-good"
                    } else {
                        "tv-change tv-bad"
                    },
                    Some(if by > 0 {
                        Icon::ArrowUp
                    } else {
                        Icon::ArrowDown
                    }),
                    if by > 0 {
                        words.increase
                    } else {
                        words.decrease
                    },
                ),
            };
            let written = percent(change.percent.saturating_abs(), &locale);
            view! {
                <p class="tv-summary-change">
                    <span class=class>
                        {icon.map(|icon| view! { <IconView icon /> })}
                        <span class="tv-hidden">{word}</span>
                        <bdi>{written}</bdi>
                    </span>
                    " "
                    <bdi>{change.about}</bdi>
                </p>
            }
        })
    };
    let line = move || {
        let points = values.with(|values| trend(values));
        let last = *points.last()?;
        let (line, wash) = (path(&points), filled(&points, 0.0));
        (points.len() > 1).then(|| {
            view! {
                <div class="tv-trend" aria-hidden="true">
                    <svg viewBox="0 0 1000 1000" preserveAspectRatio="none">
                        <path class="tv-wash" style=css(series_color(0)) d=wash></path>
                        <path class="tv-stroke" style=css(series_color(0)) d=line></path>
                    </svg>
                    {dot_view(0, last.0, last.1)}
                </div>
            }
        })
    };
    view! {
        <div class="tv-card tv-summary">
            <h3 dir="auto">{move || label.get()}</h3>
            <div>
                <strong><bdi>{move || value.get()}</bdi></strong>
                {change}
            </div>
            {line}
        </div>
    }
    .into_any()
}
