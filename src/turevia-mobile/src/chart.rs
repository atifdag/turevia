//! Grafiğin ve özet kartının hesabını telefonun ekranına açar; ekran yalnız çizer ve gezer.
//! Opens the math of the chart and the summary card to the phone's screen; the screen only draws
//! and walks through it.

use turevia_data::{Change, Chart, ChartKind, Entry, trend};
use turevia_locale::Locale;

/// Grafiğin türü.
/// The kind of the chart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum PhoneChartKind {
    /// Yan yana sütunlar.
    /// Columns side by side.
    Columns,
    /// Üst üste sütunlar.
    /// Columns on top of each other.
    Stacked,
    /// Yatay çubuklar.
    /// Horizontal bars.
    Bars,
    /// Çizgiler.
    /// Lines.
    Lines,
    /// Altı boyanan çizgiler.
    /// Lines whose lower side is filled.
    Areas,
    /// Halka.
    /// Ring.
    Ring,
}

/// Değer çizgisi.
/// A line of the value axis.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ChartTick {
    /// Yeri, 0 ile 1 arasında.
    /// Its place, between 0 and 1.
    pub place: f32,
    /// Yazısı.
    /// Its text.
    pub text: String,
    /// Sıfır çizgisi mi?
    /// Is it the line of zero?
    pub zero: bool,
}

/// Bir sütun veya çubuk.
/// A column or a bar.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct ChartBar {
    /// Başlığın sırası.
    /// The place of the label.
    pub label: i32,
    /// Yan yana duranların kaçıncısı olduğu.
    /// Its place among those side by side.
    pub slot: i32,
    /// Renginin sırası.
    /// The place of its color.
    pub color: i32,
    /// Değer ekseninde başladığı yer.
    /// Where it starts on the value axis.
    pub start: f32,
    /// Değer ekseninde bittiği yer.
    /// Where it ends on the value axis.
    pub end: f32,
    /// Ucu yuvarlak mı?
    /// Is its end round?
    pub outer: bool,
}

/// Çizim alanındaki nokta: baştan uzaklığı ve yüksekliği, 0 ile 1 arasında.
/// A point in the drawing area: the distance from the start and the height, between 0 and 1.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct ChartPoint {
    /// Baştan uzaklığı.
    /// The distance from the start.
    pub x: f32,
    /// Yüksekliği.
    /// The height.
    pub y: f32,
}

/// Aynı renkle çizilen noktalar: aralıksız bir çizgi veya okunan yerdeki noktalar.
/// Points drawn with the same color: a line without a gap or the points at the place being read.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ChartRun {
    /// Renginin sırası.
    /// The place of its color.
    pub color: i32,
    /// Noktaları.
    /// Its points.
    pub points: Vec<ChartPoint>,
}

/// Halkanın bir dilimi; uçları tam turun 0 ile 1 arasındaki yerleridir.
/// A slice of the ring; its ends are places between 0 and 1 of a full turn.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct ChartSlice {
    /// Okunan yerler arasındaki sırası.
    /// Its place among the places that are read.
    pub spot: i32,
    /// Renginin sırası.
    /// The place of its color.
    pub color: i32,
    /// Başladığı yer.
    /// Where it starts.
    pub start: f32,
    /// Bittiği yer.
    /// Where it ends.
    pub end: f32,
}

/// Bir serinin adı, rengi ve yazılmış değeri.
/// The name, the color and the written value of a series.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ChartEntry {
    /// Renginin sırası.
    /// The place of its color.
    pub color: i32,
    /// Adı.
    /// Its name.
    pub name: String,
    /// Değeri; bilinmiyorsa “-”.
    /// Its value; “-” if it is not known.
    pub value: String,
}

/// Dokununca okunan bir yer.
/// A place that is read when touched.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ChartSpot {
    /// Başlığı; halkada boştur.
    /// Its label; empty in a ring.
    pub label: String,
    /// Oradaki değerler.
    /// The values there.
    pub entries: Vec<ChartEntry>,
    /// Ekran okuyucunun okuduğu yazı.
    /// The text the screen reader reads.
    pub said: String,
    /// Ortasının baştan uzaklığı.
    /// The distance of its middle from the start.
    pub middle: f32,
    /// Çizgilerin oradaki noktaları.
    /// The points of the lines there.
    pub dots: Vec<ChartRun>,
}

/// Çizilmeye hazır grafik. Uygulamanın Rust bölümü `Chart` ile kurar.
/// A chart ready to be drawn. The Rust part of the app builds it from a `Chart`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct PhoneChart {
    /// Türü.
    /// Its kind.
    pub kind: PhoneChartKind,
    /// Gösterecek değeri yok mu?
    /// Does it have no value to show?
    pub empty: bool,
    /// Yan yana duran sütunların sayısı.
    /// The number of columns side by side.
    pub slots: i32,
    /// Değer çizgileri.
    /// The lines of the value axis.
    pub ticks: Vec<ChartTick>,
    /// Sütunlar ve çubuklar.
    /// The columns and bars.
    pub bars: Vec<ChartBar>,
    /// Çizgiler.
    /// The lines.
    pub runs: Vec<ChartRun>,
    /// Halkanın dilimleri.
    /// The slices of the ring.
    pub slices: Vec<ChartSlice>,
    /// Renklerin açıklaması.
    /// What the colors mean.
    pub legend: Vec<ChartEntry>,
    /// Halkanın ortasında yazan toplam.
    /// The total written in the middle of the ring.
    pub total: String,
    /// Okunan yerler, sırasıyla.
    /// The places that are read, in order.
    pub spots: Vec<ChartSpot>,
}

/// Sıra numaraları küçüktür; yine de sığmayan sayı en büyüğe iner.
/// The place numbers are small; even so a number that does not fit goes down to the greatest.
pub(crate) fn number(at: usize) -> i32 {
    at.try_into().unwrap_or(i32::MAX)
}

#[allow(clippy::cast_possible_truncation)]
const fn point((x, y): (f64, f64)) -> ChartPoint {
    ChartPoint {
        x: x as f32,
        y: y as f32,
    }
}

fn entry(entry: Entry) -> ChartEntry {
    ChartEntry {
        color: number(entry.color),
        name: entry.name,
        value: entry.value,
    }
}

impl PhoneChart {
    /// Grafiğin verilen dilde yazılmış hâli.
    /// The chart written in the given language.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn new(chart: &Chart, locale: &Locale) -> Self {
        let kind = match chart.kind() {
            ChartKind::Columns => PhoneChartKind::Columns,
            ChartKind::Stacked => PhoneChartKind::Stacked,
            ChartKind::Bars => PhoneChartKind::Bars,
            ChartKind::Lines => PhoneChartKind::Lines,
            ChartKind::Areas => PhoneChartKind::Areas,
            ChartKind::Ring => PhoneChartKind::Ring,
        };
        let ring = kind == PhoneChartKind::Ring;
        let lined = matches!(kind, PhoneChartKind::Lines | PhoneChartKind::Areas);
        let stacked = kind == PhoneChartKind::Stacked;
        let color = |series: usize| number(chart.series()[series].color);
        let ticks = chart.ticks(locale).into_iter().map(|tick| ChartTick {
            place: tick.place as f32,
            text: tick.text,
            zero: tick.zero,
        });
        let bars = chart.bars().into_iter().map(|bar| ChartBar {
            label: number(bar.label),
            slot: if stacked { 0 } else { number(bar.series) },
            color: color(bar.series),
            start: bar.start as f32,
            end: bar.end as f32,
            outer: bar.outer,
        });
        let runs = chart.runs().into_iter().map(|run| ChartRun {
            color: color(run.series),
            points: run.points.into_iter().map(point).collect(),
        });
        let slices = chart.slices().into_iter().map(|slice| ChartSlice {
            spot: number(slice.series),
            color: color(slice.series),
            start: slice.start as f32,
            end: slice.end as f32,
        });
        let spot = |at: usize| {
            let (label, entries) = chart.read(at, locale);
            let middle = chart.middle(at);
            let dots = if lined { chart.points(at) } else { Vec::new() };
            let dots = dots.into_iter().map(|(series, height)| ChartRun {
                color: color(series),
                points: vec![point((middle, height))],
            });
            ChartSpot {
                label,
                entries: entries.into_iter().map(entry).collect(),
                said: chart.say(at, locale),
                middle: middle as f32,
                dots: dots.collect(),
            }
        };
        Self {
            kind,
            empty: chart.is_empty(),
            slots: if stacked {
                1
            } else {
                number(chart.series().len())
            },
            ticks: ticks.filter(|_| !ring).collect(),
            bars: bars.filter(|_| !ring && !lined).collect(),
            runs: if lined { runs.collect() } else { Vec::new() },
            slices: if ring { slices.collect() } else { Vec::new() },
            legend: chart.legend(locale).into_iter().map(entry).collect(),
            total: if ring {
                chart.total(locale)
            } else {
                String::new()
            },
            spots: (0..chart.count()).map(spot).collect(),
        }
    }
}

/// Özet kartındaki değerin öncekine göre değişimi.
/// The change of the value in a summary card compared with the one before.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PhoneChange {
    /// Yüzdesi; azalışta eksidir.
    /// Its percentage; negative for a decrease.
    pub percent: i64,
    /// İyi bir değişim mi?
    /// Is it a good change?
    pub good: bool,
    /// Neye göre olduğu: “geçen aya göre”.
    /// What it is compared with: “than last month”.
    pub about: String,
}

impl From<Change> for PhoneChange {
    fn from(change: Change) -> Self {
        Self {
            percent: change.percent,
            good: change.good,
            about: change.about,
        }
    }
}

/// İki değerin farkı. Önceki değer sıfırsa veya eksiyse yüzde hesaplanamaz.
/// The difference of two values. There is no percentage if the value before is zero or negative.
#[must_use]
#[uniffi::export]
pub fn change_between(
    before: i64,
    now: i64,
    about: &str,
    lower_is_better: bool,
) -> Option<PhoneChange> {
    let change = Change::between(before, now, about)?;
    let change = if lower_is_better {
        change.lower_is_better()
    } else {
        change
    };
    Some(change.into())
}

/// Küçük eğilim çizgisinin noktaları.
/// The points of a small trend line.
#[must_use]
#[uniffi::export]
pub fn trend_points(values: &[i64]) -> Vec<ChartPoint> {
    trend(values).into_iter().map(point).collect()
}

#[cfg(test)]
mod tests {
    use turevia_data::ColumnKind;

    use super::*;

    /// Telefonun yalnız kendi türünün çizimini aldığını sınar: aynı değerlerle sütun, çizgi ve
    /// halka kurulur; her birinde hangi bölümlerin dolu olduğuna bakılır.
    /// Tests that the phone gets only the drawing of its own kind: columns, lines and a ring are
    /// built with the same values, and which parts are filled is looked at in each.
    #[test]
    fn each_kind_brings_only_its_own_drawing() {
        let chart = |kind| {
            let labels: &[&str] = if kind == ChartKind::Ring {
                &[]
            } else {
                &["Ocak", "Şubat"]
            };
            let chart = Chart::new(kind, ColumnKind::Number(0), labels.iter().copied())
                .with("Satış", [40, 60])
                .with("İade", [10, 5]);
            PhoneChart::new(&chart, &Locale::TURKISH)
        };
        let columns = chart(ChartKind::Columns);
        assert_eq!((columns.bars.len(), columns.slots), (4, 2));
        assert!(columns.runs.is_empty() && columns.slices.is_empty());
        assert_eq!(columns.spots[1].said, "Şubat, Satış: 60, İade: 5");
        assert_eq!(chart(ChartKind::Stacked).slots, 1);
        let lines = chart(ChartKind::Lines);
        assert!(lines.bars.is_empty());
        assert_eq!((lines.runs.len(), lines.spots[0].dots.len()), (2, 2));
        let ring = chart(ChartKind::Ring);
        assert!(ring.ticks.is_empty() && ring.bars.is_empty());
        assert_eq!((ring.slices.len(), ring.spots.len()), (2, 2));
        assert_eq!(ring.total, "115");
    }

    /// Azalışı iyi olan değerde yönün tersine döndüğünü sınar.
    /// Tests that the direction turns around for a value whose decrease is good.
    #[test]
    fn fewer_complaints_is_a_good_change() {
        let change = change_between(100, 80, "geçen aya göre", true).unwrap();
        assert_eq!((change.percent, change.good), (-20, true));
        assert_eq!(change_between(0, 80, "", false), None);
    }
}
