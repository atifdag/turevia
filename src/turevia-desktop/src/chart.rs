//! Grafik ve özet kartı. Yerleri ortak hesap verir; burada yalnız çizilir ve gezilir.
//! The chart and the summary card. The shared math gives the places; here they are only drawn and
//! walked through.

use std::fmt::Write as _;
use std::rc::Rc;

use iced::advanced::svg::{Renderer as _, Svg};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, renderer};
use iced::border::Radius;
use iced::keyboard::key::Named;
use iced::widget::{Space, container, svg};
use iced::{
    Border, Color, Element, Event, Length, Point, Rectangle, Shadow, Size, Theme, Vector, mouse,
};
use turevia_data::{Bar, Change, Chart, ChartKind, Entry, trend};
use turevia_messages::Words;
use turevia_theme::{HOVER, Icon, SERIES, size};

use crate::button::Button;
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::status::percent;
use crate::ui::{Ui, paint};
use crate::{Role, Row};

/// Çizim alanının yüksekliği.
/// The height of the drawing area.
const HEIGHT: f32 = 224.0;

/// Yatay çubuklarda bir satırın yüksekliği.
/// The height of one row of horizontal bars.
const ACROSS: f32 = 40.0;

/// Halkanın en büyük genişliği.
/// The largest width of the ring.
const RING: f32 = 256.0;

/// Çizginin taşan ucu kesilmesin diye bırakılan pay.
/// The room left so that the end of a line that sticks out is not cut.
const SPILL: f32 = 4.0;

/// Çizginin altındaki boyada serinin renginin payı.
/// The share of the color of the series in the paint under a line.
const WASH: f32 = 0.1;

/// Üstünde gezilince ve ok tuşlarıyla değerleri okunan grafik. Düğmesi aynı değerleri tablo olarak
/// gösterir.
/// A chart whose values are read on hovering and with the arrow keys. Its button shows the same
/// values as a table.
pub struct ChartView {
    ui: Ui,
    label: String,
    chart: Rc<Chart>,
    fill: bool,
}

impl ChartView {
    /// `label` grafiğin ekran okuyucuda okunan adıdır.
    /// `label` is the name of the chart read by the screen reader.
    pub fn new(ui: &Ui, label: impl Into<String>, chart: Chart) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            chart: Rc::new(chart),
            fill: false,
        }
    }

    /// Bulunduğu alanın yüksekliğini kaplar.
    /// Takes the whole height of the area it is in.
    #[must_use]
    pub const fn fill(mut self) -> Self {
        self.fill = true;
        self
    }
}

#[derive(Default)]
struct State {
    active: Option<usize>,
    table: bool,
}

#[derive(Debug, Clone, Copy)]
enum Act {
    Go(Option<usize>),
    Table,
}

impl<'a, Message: 'a> From<ChartView> for Element<'a, Message> {
    fn from(own: ChartView) -> Self {
        let view = move |state: &State| view(&own, state);
        let update = |state: &mut State, act, _: &mut Vec<Message>| {
            match act {
                Act::Go(at) => state.active = at,
                Act::Table => (state.table, state.active) = (!state.table, None),
            }
            Wish::NONE
        };
        Local::new(None, State::default, view, update).into()
    }
}

pub(crate) fn series(color: usize, dark: bool) -> turevia_theme::Color {
    let pair = SERIES[color];
    if dark { pair.dark } else { pair.light }
}

/// Serinin renkli karesi, adı ve varsa değeri.
/// The colored square of the series, its name and its value if there is one.
fn entry<'a, Message: 'a>(ui: &Ui, one: Entry) -> Row<'a, Message> {
    let ground = paint(series(one.color, ui.dark));
    let key = container(Space::new().width(12).height(12))
        .style(move |_| container::background(ground).border(iced::border::rounded(3)));
    let mut all = vec![key.into(), ui.muted(one.name).into()];
    if !one.value.is_empty() {
        all.push(ui.strong_text(one.value).into());
    }
    ui.row(all).spacing(size::GAP * 0.75)
}

fn view<'a>(own: &ChartView, state: &State) -> Element<'a, Act> {
    let (ui, chart) = (&own.ui, &own.chart);
    let words = Words::of(&ui.locale);
    let height = if own.fill {
        Length::Fill
    } else {
        Length::Shrink
    };
    let legend = chart.legend(&ui.locale).into_iter();
    let legend = legend.map(|one| entry(ui, one).into()).collect();
    let legend = ui.row(legend).wrap().spacing(size::GAP * 2.0);
    let (icon, name) = if state.table {
        (Icon::Chart, words.show_chart)
    } else {
        (Icon::Table, words.show_table)
    };
    let turn = Button::only_icon(ui, icon, name).on_press(Act::Table);
    let body = if chart.is_empty() {
        ui.empty(None, words.no_records, "", None)
    } else if state.table {
        table(ui, &own.label, chart)
    } else {
        plot(own, state.active)
    };
    ui.column(vec![
        ui.row(vec![ui.filling(legend), turn.into()]).into(),
        body,
    ])
    .height(height)
    .into()
}

/// Aynı değerlerin tablosu.
/// The table of the same values.
fn table<'a>(ui: &Ui, label: &str, chart: &Chart) -> Element<'a, Act> {
    let line = |name: Element<'a, Act>, values: Vec<Element<'a, Act>>| {
        let end = if ui.rtl() {
            iced::Alignment::Start
        } else {
            iced::Alignment::End
        };
        let value = |value| container(value).width(Length::Fill).align_x(end).into();
        let mut all = vec![ui.filling(name)];
        all.extend(values.into_iter().map(value));
        ui.row(all)
    };
    let mut rows: Vec<Element<'a, Act>> = Vec::new();
    if chart.kind() != ChartKind::Ring {
        let names = chart.series().iter();
        let names = names.map(|one| ui.strong_text(one.name.clone()).into());
        rows.push(line(Space::new().into(), names.collect()).into());
        rows.push(ui.separator());
    }
    for at in 0..chart.count() {
        let (name, entries) = chart.read(at, &ui.locale);
        let name = match entries.first() {
            Some(entry) if name.is_empty() => entry.name.clone(),
            _ => name,
        };
        let values = entries.into_iter().map(|one| ui.text(one.value).into());
        let row = line(ui.text(name).into(), values.collect());
        rows.push(Part::new(Role::ListItem, chart.say(at, &ui.locale), row).into());
    }
    Part::new(Role::List, label, ui.column(rows)).into()
}

fn plot<'a>(own: &ChartView, active: Option<usize>) -> Element<'a, Act> {
    let (ui, chart) = (&own.ui, &own.chart);
    let last = chart.count().saturating_sub(1);
    let active = active.filter(|at| *at <= last);
    let rtl = ui.rtl();
    let keys = move |key| {
        let next = match key {
            Named::Escape => return active.map(|_| Act::Go(None)),
            Named::Home => 0,
            Named::End => last,
            Named::ArrowLeft | Named::ArrowRight | Named::ArrowUp | Named::ArrowDown => {
                let forward = match key {
                    Named::ArrowRight => !rtl,
                    Named::ArrowLeft => rtl,
                    key => key == Named::ArrowDown,
                };
                match active {
                    Some(at) if forward => (at + 1).min(last),
                    Some(at) => at.saturating_sub(1),
                    None => 0,
                }
            }
            _ => return None,
        };
        Some(Act::Go(Some(next)))
    };
    let at = active.unwrap_or(0);
    let mut part =
        Part::new(Role::Slider, own.label.clone(), Plot::new(own, active)).keys(ui, keys);
    part.facts.value = Some(chart.say(at, &ui.locale));
    part.facts.range = Some([at as f64 + 1.0, 1.0, last as f64 + 1.0]);
    part.into()
}

/// Yazının veya kutunun grafikteki yeri.
/// The place of a text or a box in the chart.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Spot {
    /// Değer çizgisinin yazısı.
    /// The text of a line of the value axis.
    Tick(f32),
    /// Başlık.
    /// A label.
    Label(usize),
    /// Çubuğun ucundaki değer.
    /// The value at the end of a bar.
    End(usize, f32),
    /// Gezilen yerin değerleri.
    /// The values of the place being read.
    Tip(usize),
    /// Halkanın ortası.
    /// The middle of the ring.
    Middle,
}

struct Plot<'a> {
    ui: Ui,
    chart: Rc<Chart>,
    active: Option<usize>,
    fill: bool,
    /// Tek serili yatay çubuk: değeri ucunda yazar, eksene gerek kalmaz.
    /// A horizontal bar with one series: its value is written at its end, no axis is needed.
    tips: bool,
    kids: Vec<(Spot, Element<'a, Act>)>,
}

impl<'a> Plot<'a> {
    fn new(own: &ChartView, active: Option<usize>) -> Self {
        let (ui, chart) = (own.ui, own.chart.clone());
        let tips = chart.kind() == ChartKind::Bars && chart.series().len() == 1;
        let small = |words: String| ui.muted(words).size(size::SMALL_TEXT).into();
        let mut kids: Vec<(Spot, Element<'a, Act>)> = Vec::new();
        if chart.kind() == ChartKind::Ring {
            kids.push((Spot::Middle, middle(&ui, &chart, active)));
        } else {
            for tick in chart.ticks(&ui.locale).into_iter().filter(|_| !tips) {
                kids.push((Spot::Tick(tick.place as f32), small(tick.text)));
            }
            for (at, label) in chart.labels().iter().enumerate() {
                kids.push((Spot::Label(at), small(label.clone())));
            }
        }
        if tips {
            let bars = chart.bars();
            for (at, value) in chart.series()[0].values.iter().enumerate() {
                let Some(value) = value.filter(|_| at < chart.count()) else {
                    continue;
                };
                let bar = bars.iter().find(|bar| bar.label == at);
                let place = bar.map_or(0.0, |bar| bar.end.max(bar.start)) as f32;
                let words = ui.text(chart.write(value, &ui.locale));
                kids.push((Spot::End(at, place), words.size(size::SMALL_TEXT).into()));
            }
        } else if let Some(at) = active
            && chart.kind() != ChartKind::Ring
        {
            kids.push((Spot::Tip(at), tip(&ui, &chart, at)));
        }
        Self {
            ui,
            chart,
            active,
            fill: own.fill,
            tips,
            kids,
        }
    }

    fn across(&self) -> bool {
        self.chart.kind() == ChartKind::Bars
    }

    /// Baştan uzaklığın yatay yeri; sağdan sola dilde sağdan sayılır.
    /// The horizontal place of a distance from the start; counted from the right in a right to left
    /// language.
    fn x(&self, canvas: Rectangle, part: f32) -> f32 {
        let part = if self.ui.rtl() { 1.0 - part } else { part };
        canvas.x + canvas.width * part
    }

    /// Farenin altındaki yer.
    /// The place under the mouse.
    fn at(&self, canvas: Rectangle, point: Point) -> Option<usize> {
        if self.chart.kind() == ChartKind::Ring {
            let from = point - canvas.center();
            let radius = from.x.hypot(from.y) / canvas.width;
            if !(0.33..=0.5).contains(&radius) {
                return None;
            }
            let turn = f64::from(from.x.atan2(-from.y)) / std::f64::consts::TAU;
            let turn = turn.rem_euclid(1.0);
            let slices = self.chart.slices();
            let own = slices
                .iter()
                .find(|one| (one.start..one.end).contains(&turn));
            return own.map(|slice| slice.series);
        }
        if !canvas.contains(point) {
            return None;
        }
        let part = if self.across() {
            (point.y - canvas.y) / canvas.height
        } else if self.ui.rtl() {
            (canvas.x + canvas.width - point.x) / canvas.width
        } else {
            (point.x - canvas.x) / canvas.width
        };
        let count = self.chart.count();
        Some(((part * count as f32) as usize).min(count - 1))
    }

    /// Yazıların ölçülerine göre çizim alanı.
    /// The drawing area by the sizes of the texts.
    fn canvas(&self, room: Size, nodes: &[layout::Node]) -> Rectangle {
        // Aynı türden yazıların en genişi ve en yükseği.
        // The widest and the highest of the texts of the same kind.
        let most = |own: fn(&Spot) -> bool| {
            let kids = self.kids.iter().zip(nodes);
            let sizes = kids.filter(|((spot, _), _)| own(spot));
            sizes.fold(Size::ZERO, |most, (_, node)| most.max(node.size()))
        };
        let tick = most(|spot| matches!(spot, Spot::Tick(_)));
        let label = most(|spot| matches!(spot, Spot::Label(_)));
        let (start, end, top, bottom) = match self.chart.kind() {
            ChartKind::Ring => {
                let side = RING.min(room.width).min(room.height);
                return Rectangle::new(
                    Point::new((room.width - side) / 2.0, 0.0),
                    Size::new(side, side),
                );
            }
            ChartKind::Bars => {
                let end = most(|spot| matches!(spot, Spot::End(..))).width;
                let end = if self.tips { end + size::GAP } else { 0.0 };
                let axis = if self.tips {
                    0.0
                } else {
                    tick.height + size::GAP / 2.0
                };
                (label.width, end, 0.0, axis)
            }
            _ => (
                tick.width,
                0.0,
                size::GAP * 1.25,
                label.height + size::GAP / 2.0,
            ),
        };
        let start = start + size::GAP;
        let height = if room.height.is_finite() {
            room.height - top - bottom
        } else if self.across() {
            ACROSS * self.chart.count() as f32
        } else {
            HEIGHT
        };
        Rectangle {
            x: if self.ui.rtl() { end } else { start },
            y: top,
            width: (room.width - start - end).max(1.0),
            height: height.max(1.0),
        }
    }

    /// Yan yana sığması için kaç başlıktan birinin yazılacağı.
    /// One of how many labels is written so that they fit side by side.
    fn step(&self, canvas: Rectangle, nodes: &[layout::Node]) -> usize {
        let kids = self.kids.iter().zip(nodes);
        let labels = kids.filter(|((spot, _), _)| matches!(spot, Spot::Label(_)));
        let widest = labels.fold(0.0_f32, |most, (_, node)| most.max(node.size().width));
        let needed = (widest + size::GAP * 1.5) * self.chart.count() as f32 / canvas.width;
        (needed.ceil() as usize).max(1)
    }

    fn place(&self, spot: Spot, size: Size, canvas: Rectangle, step: usize) -> Option<Point> {
        let (rtl, across) = (self.ui.rtl(), self.across());
        let Size { width, height } = size;
        let middle = |at| self.chart.middle(at) as f32;
        let (right, bottom) = (canvas.x + canvas.width, canvas.y + canvas.height);
        let gap = turevia_theme::size::GAP;
        Some(match spot {
            Spot::Tick(place) if across => {
                Point::new(self.x(canvas, place) - width / 2.0, bottom + gap / 2.0)
            }
            Spot::Tick(place) => {
                let x = if rtl {
                    right + gap
                } else {
                    canvas.x - gap - width
                };
                Point::new(x, canvas.y + canvas.height * (1.0 - place) - height / 2.0)
            }
            Spot::Label(at) if across => {
                let x = if rtl {
                    right + gap
                } else {
                    canvas.x - gap - width
                };
                Point::new(x, canvas.y + canvas.height * middle(at) - height / 2.0)
            }
            Spot::Label(at) => {
                // Sona yakın başlık yarısıyla dışarı taşardı.
                // A label close to the end would stick out by half.
                let close = step > 1 && at + step.div_ceil(2) > self.chart.count();
                if at % step != 0 || close {
                    return None;
                }
                Point::new(self.x(canvas, middle(at)) - width / 2.0, bottom + gap / 2.0)
            }
            Spot::End(at, place) => {
                let x = self.x(canvas, place);
                let x = if rtl { x - gap - width } else { x + gap };
                Point::new(x, canvas.y + canvas.height * middle(at) - height / 2.0)
            }
            Spot::Tip(at) if across => {
                let x = if rtl { canvas.x } else { right - width };
                let y = canvas.y + canvas.height * middle(at) - height / 2.0;
                let end = (bottom - height).max(canvas.y);
                Point::new(x, y.clamp(canvas.y, end))
            }
            Spot::Tip(at) => {
                let before = (middle(at) >= 0.5) != rtl;
                let x = self.x(canvas, middle(at));
                let x = if before {
                    x - gap * 1.5 - width
                } else {
                    x + gap * 1.5
                };
                // Geniş kutu çizim alanından taşmaz.
                // A wide box does not go beyond the drawing area.
                let (least, most) = (canvas.x.min(right - width), canvas.x.max(right - width));
                Point::new(x.clamp(least, most), canvas.y)
            }
            Spot::Middle => {
                let center = canvas.center();
                Point::new(center.x - width / 2.0, center.y - height / 2.0)
            }
        })
    }

    fn draw_grid(&self, renderer: &mut iced::Renderer, canvas: Rectangle) {
        let colors = self.ui.colors();
        let ticks = self.chart.ticks(&self.ui.locale);
        for tick in ticks.iter().filter(|tick| !self.tips || tick.zero) {
            let color = if tick.zero {
                colors.control
            } else {
                colors.line
            };
            let place = tick.place as f32;
            let line = if self.across() {
                Rectangle {
                    x: self.x(canvas, place),
                    width: 1.0,
                    ..canvas
                }
            } else {
                let y = canvas.y + canvas.height * (1.0 - place) - 1.0;
                Rectangle {
                    y,
                    height: 1.0,
                    ..canvas
                }
            };
            fill(renderer, line, 0.0.into(), paint(color));
        }
    }

    fn draw_bars(&self, renderer: &mut iced::Renderer, canvas: Rectangle) {
        let (chart, across, rtl) = (&self.chart, self.across(), self.ui.rtl());
        let stacked = chart.kind() == ChartKind::Stacked;
        let slots = if stacked {
            1.0
        } else {
            chart.series().len() as f32
        };
        let all = if across { canvas.height } else { canvas.width };
        let band = all / chart.count() as f32;
        let inner = if across {
            band - size::GAP
        } else {
            band * 0.72
        };
        let thick = ((inner - 2.0 * (slots - 1.0)) / slots).clamp(1.0, 24.0);
        let used = thick * slots + 2.0 * (slots - 1.0);
        for bar in chart.bars() {
            let Bar {
                label,
                series: one,
                start,
                end,
                outer,
            } = bar;
            let slot = if stacked { 0.0 } else { one as f32 };
            // Yan yana duran sütunlar okuma yönünde sıralanır.
            // Columns side by side are in the reading order.
            let side = band * label as f32 + (band - used) / 2.0 + slot * (thick + 2.0);
            let (low, high) = (start.min(end) as f32, start.max(end) as f32);
            let up = end > start;
            // Üst üste duran parçaları ince bir aralık ayırır.
            // A thin gap parts the pieces on top of each other.
            let gap = |long: f32| if outer || long <= 3.0 { 0.0 } else { 2.0 };
            let round = if outer { 4.0 } else { 0.0 };
            let (shape, radius) = if across {
                let long = (canvas.width * (high - low)).max(1.0);
                let x = if rtl {
                    self.x(canvas, high)
                } else {
                    self.x(canvas, low)
                };
                let to_right = up != rtl;
                let radius = if to_right {
                    Radius::default().right(round)
                } else {
                    Radius::default().left(round)
                };
                let shape = Rectangle {
                    x,
                    y: canvas.y + side,
                    width: long,
                    height: thick,
                };
                (shape, radius)
            } else {
                let long = (canvas.height * (high - low)).max(1.0);
                let top = canvas.y + canvas.height * (1.0 - low) - long;
                let radius = if up {
                    Radius::default().top(round)
                } else {
                    Radius::default().bottom(round)
                };
                let x = if rtl {
                    canvas.x + canvas.width - side - thick
                } else {
                    canvas.x + side
                };
                let y = if up { top + gap(long) } else { top };
                let shape = Rectangle {
                    x,
                    y,
                    width: thick,
                    height: long - gap(long),
                };
                (shape, radius)
            };
            let color = series(chart.series()[one].color, self.ui.dark);
            fill(renderer, shape, radius, paint(color));
        }
    }

    fn draw_lines(&self, renderer: &mut iced::Renderer, canvas: Rectangle, clip: Rectangle) {
        let (chart, dark) = (&self.chart, self.ui.dark);
        let ticks = chart.ticks(&self.ui.locale);
        let zero = ticks.iter().find(|tick| tick.zero);
        let zero = zero.map_or(0.0, |tick| tick.place);
        let color = |one: usize| series(chart.series()[one].color, dark);
        let runs = chart.runs();
        let mut sketch = Sketch::new(canvas, self.ui.rtl());
        for run in runs.iter().filter(|_| chart.kind() == ChartKind::Areas) {
            sketch.wash(&run.points, zero, self.ui.washed(color(run.series)));
        }
        if chart.kind() == ChartKind::Areas {
            let below = std::mem::replace(&mut sketch, Sketch::new(canvas, self.ui.rtl()));
            below.draw(renderer, clip);
        }
        renderer.with_layer(clip, |renderer| self.draw_grid(renderer, canvas));
        for run in &runs {
            sketch.line(&run.points, color(run.series));
        }
        sketch.draw(renderer, clip);
        // Gezilmiyorken her serinin son noktası görünür.
        // While not walking, the last point of each series is seen.
        let mut dots: Vec<(usize, f64, f64)> = Vec::new();
        for run in &runs {
            if let (1, Some((x, y))) = (run.points.len(), run.points.first()) {
                dots.push((run.series, *x, *y));
            }
        }
        if let Some(at) = self.active {
            let x = chart.middle(at);
            dots.extend(chart.points(at).into_iter().map(|(one, y)| (one, x, y)));
        } else {
            for one in 0..chart.series().len() {
                let last = runs.iter().rfind(|run| run.series == one);
                let last = last.and_then(|run| run.points.last());
                dots.extend(last.map(|(x, y)| (one, *x, *y)));
            }
        }
        renderer.with_layer(clip, |renderer| {
            if let Some(at) = self.active {
                let x = self.x(canvas, chart.middle(at) as f32);
                let line = Rectangle {
                    x,
                    width: 1.0,
                    ..canvas
                };
                fill(renderer, line, 0.0.into(), paint(self.ui.colors().control));
            }
            for (one, x, y) in dots {
                let y = canvas.y + canvas.height * (1.0 - y as f32);
                let place = Point::new(self.x(canvas, x as f32), y);
                dot(renderer, &self.ui, place, color(one));
            }
        });
    }

    fn draw_ring(&self, renderer: &mut iced::Renderer, canvas: Rectangle, clip: Rectangle) {
        let mut paths = String::new();
        let edge = self.ui.colors().surface;
        for slice in self.chart.slices() {
            let color = series(self.chart.series()[slice.series].color, self.ui.dark);
            let faded = self.active.is_some_and(|at| at != slice.series);
            let color = if faded { edge.mix(color, 0.4) } else { color };
            let path = turn(slice.start, slice.end);
            let _ = write!(
                paths,
                "<path d=\"{path}\" fill=\"{color}\" stroke=\"{edge}\" stroke-width=\".8\"/>"
            );
        }
        let drawing = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 100\">{paths}</svg>"
        );
        let drawing = Svg::new(svg::Handle::from_memory(drawing.into_bytes()));
        renderer.draw_svg(drawing, canvas, clip);
    }
}

/// Dilimin yolu. Tam tur tek yayla çizilemediği için her dilim iki yaydan oluşur.
/// The path of a slice. A full turn cannot be drawn with one arc, so each slice has two.
fn turn(start: f64, end: f64) -> String {
    const OUTER: f64 = 49.0;
    const INNER: f64 = 33.0;
    let middle = f64::midpoint(start, end);
    let mut out = String::new();
    let mut add = |mark: &str, radius: f64, turn: f64| {
        let (sin, cos) = (turn * std::f64::consts::TAU).sin_cos();
        let (x, y) = (50.0 + radius * sin, 50.0 - radius * cos);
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

fn fill(renderer: &mut iced::Renderer, bounds: Rectangle, radius: Radius, color: Color) {
    let border = Border {
        radius,
        ..Border::default()
    };
    let quad = renderer::Quad {
        bounds,
        border,
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, color);
}

/// Çizginin noktası; zeminden ayrılsın diye kart renginde bir halkası vardır.
/// The dot of a line; it has a ring in the color of the card to stand apart from the ground.
fn dot(renderer: &mut iced::Renderer, ui: &Ui, place: Point, color: turevia_theme::Color) {
    let quad = renderer::Quad {
        bounds: Rectangle::new(place - Vector::new(6.0, 6.0), Size::new(12.0, 12.0)),
        border: Border {
            color: paint(ui.colors().surface),
            width: 2.0,
            radius: 6.0.into(),
        },
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, paint(color));
}

/// Noktaları verilen alanda çizgiye çevirir.
/// Turns points into lines in the given area.
struct Sketch {
    area: Rectangle,
    rtl: bool,
    paths: String,
}

impl Sketch {
    const fn new(area: Rectangle, rtl: bool) -> Self {
        Self {
            area,
            rtl,
            paths: String::new(),
        }
    }

    fn path(&self, points: impl Iterator<Item = (f64, f64)>) -> String {
        let mut out = String::new();
        for (at, (x, y)) in points.enumerate() {
            let letter = if at == 0 { 'M' } else { 'L' };
            let x = if self.rtl { 1.0 - x } else { x };
            let x = SPILL + self.area.width * x as f32;
            let y = SPILL + self.area.height * (1.0 - y as f32);
            let _ = write!(out, "{letter}{x:.2} {y:.2}");
        }
        out
    }

    fn line(&mut self, points: &[(f64, f64)], color: turevia_theme::Color) {
        let path = self.path(points.iter().copied());
        let _ = write!(
            self.paths,
            "<path d=\"{path}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>"
        );
    }

    /// Çizginin `base` yüksekliğine kadar altı.
    /// The lower side of the line down to the height `base`.
    fn wash(&mut self, points: &[(f64, f64)], base: f64, color: turevia_theme::Color) {
        let ends = [points.last(), points.first()].into_iter().flatten();
        let floor = ends.map(|(x, _)| (*x, base));
        let path = self.path(points.iter().copied().chain(floor));
        let _ = write!(self.paths, "<path d=\"{path}Z\" fill=\"{color}\"/>");
    }

    fn draw(self, renderer: &mut iced::Renderer, clip: Rectangle) {
        let area = self.area.expand(SPILL);
        let drawing = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{0}\" height=\"{1}\" viewBox=\"0 0 {0} {1}\">{2}</svg>",
            area.width, area.height, self.paths
        );
        let drawing = Svg::new(svg::Handle::from_memory(drawing.into_bytes()));
        renderer.draw_svg(drawing, area, clip);
    }
}

/// Gezilen yerin başlığı ve bütün değerleri.
/// The label and all the values of the place being read.
fn tip<'a>(ui: &Ui, chart: &Chart, at: usize) -> Element<'a, Act> {
    let (label, entries) = chart.read(at, &ui.locale);
    let mut lines = vec![ui.strong_text(label).into()];
    lines.extend(entries.into_iter().map(|one| entry(ui, one).into()));
    let colors = ui.colors();
    let (ground, line) = (paint(colors.surface), paint(colors.line));
    container(
        ui.column(lines)
            .spacing(size::GAP / 4.0)
            .width(Length::Shrink),
    )
    .padding([size::GAP, size::GAP * 1.5])
    .style(move |_| container::Style {
        background: Some(ground.into()),
        border: Border {
            color: line,
            width: 1.0,
            radius: size::CONTROL_RADIUS.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.16),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 16.0,
        },
        ..container::Style::default()
    })
    .into()
}

/// Halkanın ortası: toplam, gezilirken dilimin değeri ve adı.
/// The middle of the ring: the total, and the value and name of the slice while walking.
fn middle<'a>(ui: &Ui, chart: &Chart, active: Option<usize>) -> Element<'a, Act> {
    let own = active.and_then(|at| chart.read(at, &ui.locale).1.pop());
    let (value, name) = own.map_or_else(
        || (chart.total(&ui.locale), None),
        |entry| (entry.value, Some(entry.name)),
    );
    let mut lines = vec![ui.strong_text(value).size(20).into()];
    lines.extend(name.map(|name| ui.muted(name).into()));
    iced::widget::Column::with_children(lines)
        .align_x(iced::Alignment::Center)
        .into()
}

impl Widget<Act, Theme, iced::Renderer> for Plot<'_> {
    fn children(&self) -> Vec<Tree> {
        self.kids.iter().map(|(_, kid)| Tree::new(kid)).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let kids: Vec<_> = self.kids.iter().map(|(_, kid)| kid).collect();
        tree.diff_children(&kids);
    }

    fn size(&self) -> Size<Length> {
        let height = if self.fill {
            Length::Fill
        } else {
            Length::Shrink
        };
        Size::new(Length::Fill, height)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        let height = if self.fill {
            limits.max().height
        } else {
            f32::INFINITY
        };
        let across = self.across();
        let kids = self.kids.iter_mut().zip(&mut tree.children);
        let nodes: Vec<_> = kids
            .map(|((spot, kid), tree)| {
                let most = match spot {
                    Spot::Label(_) if across => width * 0.4,
                    Spot::Tip(_) => width,
                    _ => width,
                };
                let limits = layout::Limits::new(Size::ZERO, Size::new(most, f32::INFINITY));
                kid.as_widget_mut().layout(tree, renderer, &limits)
            })
            .collect();
        let canvas = self.canvas(Size::new(width, height), &nodes);
        let step = self.step(canvas, &nodes);
        let mut bottom = canvas.y + canvas.height;
        let mut all = vec![layout::Node::new(canvas.size()).move_to(canvas.position())];
        for ((spot, _), node) in self.kids.iter().zip(nodes) {
            let Some(place) = self.place(*spot, node.size(), canvas, step) else {
                all.push(layout::Node::new(Size::ZERO));
                continue;
            };
            if !matches!(spot, Spot::Tip(_)) {
                bottom = bottom.max(place.y + node.size().height);
            }
            all.push(node.move_to(place));
        }
        let height = if self.fill { height } else { bottom };
        layout::Node::with_children(Size::new(width, height), all)
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        _layout: Layout<'_>,
        _renderer: &iced::Renderer,
        _operation: &mut dyn Operation,
    ) {
        // Değerleri grafiğin kendisi okutur; yazılar ayrıca okunmaz.
        // The chart itself has the values read; the texts are not read on their own.
    }

    fn update(
        &mut self,
        _tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Act>,
        viewport: &Rectangle,
    ) {
        let moved = matches!(
            event,
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft)
        );
        if !moved {
            return;
        }
        let Some(canvas) = layout.children().next() else {
            return;
        };
        let point = cursor.position_over(layout.bounds());
        let point = point.filter(|point| viewport.contains(*point));
        let at = point.and_then(|point| self.at(canvas.bounds(), point));
        if at != self.active {
            shell.publish(Act::Go(at));
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let mut nodes = layout.children();
        let Some(canvas) = nodes.next().map(|node| node.bounds()) else {
            return;
        };
        let Some(clip) = layout.bounds().expand(SPILL * 2.0).intersection(viewport) else {
            return;
        };
        match self.chart.kind() {
            ChartKind::Ring => self.draw_ring(renderer, canvas, clip),
            ChartKind::Lines | ChartKind::Areas => {
                self.draw_lines(renderer, canvas, clip);
            }
            _ => {
                if let Some(at) = self.active {
                    let count = self.chart.count() as f32;
                    let own = if self.across() {
                        let height = canvas.height / count;
                        let y = canvas.y + height * at as f32;
                        Rectangle {
                            y,
                            height,
                            ..canvas
                        }
                    } else {
                        let width = canvas.width / count;
                        let x = self.x(canvas, self.chart.middle(at) as f32) - width / 2.0;
                        Rectangle { x, width, ..canvas }
                    };
                    let colors = self.ui.colors();
                    let shade = paint(colors.surface.mix(colors.text, HOVER));
                    fill(renderer, own, 0.0.into(), shade);
                }
                self.draw_grid(renderer, canvas);
                self.draw_bars(renderer, canvas);
            }
        }
        for (((spot, kid), tree), layout) in self.kids.iter().zip(&tree.children).zip(nodes) {
            if layout.bounds().width <= 0.0 {
                continue;
            }
            let draw = |renderer: &mut iced::Renderer| {
                let kid = kid.as_widget();
                kid.draw(tree, renderer, theme, style, layout, cursor, viewport);
            };
            // Değer kutusu çizgilerin ve noktaların üstündedir.
            // The box of the values is above the lines and the dots.
            if matches!(spot, Spot::Tip(_)) {
                renderer.with_layer(*viewport, draw);
            } else {
                draw(renderer);
            }
        }
    }
}

impl<'a> From<Plot<'a>> for Element<'a, Act> {
    fn from(own: Plot<'a>) -> Self {
        Element::new(own)
    }
}

/// Küçük eğilim çizgisi.
/// The small trend line.
struct Trend {
    ui: Ui,
    points: Vec<(f64, f64)>,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Trend {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(44.0))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fill, 44.0)
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let area = layout.bounds();
        let Some(clip) = area.expand(SPILL * 2.0).intersection(viewport) else {
            return;
        };
        let (color, rtl) = (series(0, self.ui.dark), self.ui.rtl());
        let mut sketch = Sketch::new(area, rtl);
        sketch.wash(&self.points, 0.0, self.ui.washed(color));
        sketch.line(&self.points, color);
        sketch.draw(renderer, clip);
        if let Some((_, y)) = self.points.last() {
            let x = if rtl { area.x } else { area.x + area.width };
            let place = Point::new(x, area.y + area.height * (1.0 - *y as f32));
            renderer.with_layer(clip, |renderer| dot(renderer, &self.ui, place, color));
        }
    }
}

impl Ui {
    /// Kart zeminine az miktarda katılmış renk. Yarı saydam boya koyu zeminde olduğundan parlak
    /// görünür; bu yüzden renk önceden karıştırılır.
    /// The color mixed into the ground of the card in a small amount. Half transparent paint looks
    /// brighter than it is on a dark ground, so the color is mixed beforehand.
    fn washed(&self, color: turevia_theme::Color) -> turevia_theme::Color {
        self.colors().surface.mix(color, WASH)
    }

    /// Tek bir değeri, öncekine göre değişimini ve eğilimini gösteren kart. `values` eğilimin
    /// değerleridir, eskiden yeniye.
    /// A card that shows one value, its change compared with the one before and its trend. `values`
    /// are the values of the trend, from old to new.
    pub fn summary<'a, Message: Clone + 'a>(
        &self,
        label: &str,
        value: &str,
        change: Option<&Change>,
        values: &[i64],
    ) -> Element<'a, Message> {
        let mut told = format!("{label}: {value}");
        let mut lines = vec![self.strong_text(value.to_owned()).size(26).into()];
        if let Some(change) = change {
            let (line, said) = self.change(change);
            let _ = write!(told, ", {said}");
            lines.push(line);
        }
        let own = self.column(lines).spacing(0).width(Length::Shrink);
        let points = trend(values);
        let mut inside = vec![own.into()];
        if points.len() > 1 {
            let trend = Element::new(Trend { ui: *self, points });
            inside.push(container(trend).padding(SPILL).width(Length::Fill).into());
        }
        let head = self.strong_text(label.to_owned()).size(16);
        let content = self.column(vec![
            head.color(paint(self.colors().accent)).into(),
            self.row(inside).spacing(size::GAP * 3.0).into(),
        ]);
        self.card(Part::new(Role::Status, told, content))
    }

    /// Değişimin satırı ve ekran okuyucuda okunan yazısı.
    /// The line of the change and its text read by the screen reader.
    fn change<'a, Message: 'a>(&self, change: &Change) -> (Element<'a, Message>, String) {
        let (words, colors) = (Words::of(&self.locale), self.colors());
        let written = percent(
            change.percent.unsigned_abs().try_into().unwrap_or(u32::MAX),
            &self.locale,
        );
        let color = match change.percent {
            0 => colors.muted,
            _ if change.good => colors.success,
            _ => colors.danger,
        };
        let by = match change.percent {
            0 => None,
            1.. => Some((Icon::ArrowUp, words.increase)),
            _ => Some((Icon::ArrowDown, words.decrease)),
        };
        let mut all = Vec::new();
        let mut said = String::new();
        if let Some((icon, word)) = by {
            all.push(self.sized_icon(icon, paint(color), 16.0));
            let _ = write!(said, "{word} ");
        }
        let _ = write!(said, "{written} {}", change.about);
        all.push(self.strong_text(written).color(paint(color)).into());
        all.push(self.muted(change.about.clone()).into());
        (self.row(all).spacing(size::GAP / 2.0).into(), said)
    }
}
