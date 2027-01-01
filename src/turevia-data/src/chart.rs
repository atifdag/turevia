use turevia_locale::Locale;

use crate::ColumnKind;

/// Grafikte ayırt edilebilen en çok seri sayısı.\
/// The most series that can be told apart in a chart.
pub const MOST_SERIES: usize = 8;

const UNKNOWN: &str = "-";

/// Grafiğin türü.\
/// The kind of the chart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartKind {
    /// Yan yana sütunlar.\
    /// Columns side by side.
    Columns,
    /// Üst üste sütunlar; bütünü ve bölümlerini gösterir.\
    /// Columns on top of each other; shows the whole and its parts.
    Stacked,
    /// Yatay çubuklar; adları uzun olan şeyleri karşılaştırır.\
    /// Horizontal bars; compares things with long names.
    Bars,
    /// Zamanla değişen değerler.\
    /// Values that change over time.
    Lines,
    /// Altı boyanan çizgi.\
    /// A line whose lower side is filled.
    Areas,
    /// Bir bütünün bölümleri. Her serinin değerlerinin toplamı bir dilimdir.\
    /// The parts of a whole. The total of the values of each series is one slice.
    Ring,
}

/// Grafikte aynı renkle çizilen değerler.\
/// The values drawn with the same color in a chart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Series {
    /// Görünen adı.\
    /// Its name on the screen.
    pub name: String,
    /// Başlıkların sırasıyla değerleri; bilinmeyen değer `None` olur.\
    /// Its values in the order of the labels; an unknown value is `None`.
    pub values: Vec<Option<i64>>,
    /// Renginin sırası, 0 ile 7 arasında.\
    /// The place of its color, between 0 and 7.
    pub color: usize,
}

impl Series {
    fn total(&self) -> i64 {
        let known = self.values.iter().flatten();
        known.fold(0, |sum: i64, value| sum.saturating_add(*value))
    }
}

/// Grafiğin değerleri. Çizilecek yerleri 0 ile 1 arasında verir; ekran kendi ölçüsüne çevirir.\
/// The values of a chart. It gives the places to draw between 0 and 1; the screen turns them into
/// its own sizes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chart {
    kind: ChartKind,
    values: ColumnKind,
    unit: String,
    labels: Vec<String>,
    series: Vec<Series>,
}

/// Değer çizgisi.\
/// A line of the value axis.
#[derive(Debug, Clone, PartialEq)]
pub struct Tick {
    /// Yeri, 0 ile 1 arasında.\
    /// Its place, between 0 and 1.
    pub place: f64,
    /// Yazısı.\
    /// Its text.
    pub text: String,
    /// Sıfır çizgisi mi?\
    /// Is it the line of zero?
    pub zero: bool,
}

/// Bir sütun veya çubuk.\
/// A column or a bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bar {
    /// Başlığın sırası.\
    /// The place of the label.
    pub label: usize,
    /// Serinin sırası.\
    /// The place of the series.
    pub series: usize,
    /// Değer ekseninde başladığı yer.\
    /// Where it starts on the value axis.
    pub start: f64,
    /// Değer ekseninde bittiği yer; eksi değerde başladığı yerden küçüktür.\
    /// Where it ends on the value axis; smaller than its start for a negative value.
    pub end: f64,
    /// Ucu yuvarlak mı? Üst üste sütunlarda yalnız en dıştaki parçanın ucu yuvarlaktır.\
    /// Is its end round? In stacked columns only the outermost part has a round end.
    pub outer: bool,
}

/// Aralıksız bir çizgi parçası.\
/// A part of a line without a gap.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    /// Serinin sırası.\
    /// The place of the series.
    pub series: usize,
    /// Noktaları: başından uzaklığı ve değer eksenindeki yeri.\
    /// Its points: the distance from the start and the place on the value axis.
    pub points: Vec<(f64, f64)>,
}

/// Halkanın bir dilimi; uçları tam turun 0 ile 1 arasındaki yerleridir.\
/// A slice of the ring; its ends are places between 0 and 1 of a full turn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slice {
    /// Serinin sırası.\
    /// The place of the series.
    pub series: usize,
    /// Başladığı yer.\
    /// Where it starts.
    pub start: f64,
    /// Bittiği yer.\
    /// Where it ends.
    pub end: f64,
}

/// Bir serinin adı, rengi ve yazılmış değeri.\
/// The name, the color and the written value of a series.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Renginin sırası.\
    /// The place of its color.
    pub color: usize,
    /// Adı.\
    /// Its name.
    pub name: String,
    /// Değeri; bilinmiyorsa “-”.\
    /// Its value; “-” if it is not known.
    pub value: String,
}

impl Chart {
    /// Değerlerinin türü verilen, serisi olmayan grafik. Halkada `labels` boş bırakılır.\
    /// A chart without series whose values are of the given kind. For a ring `labels` is left
    /// empty.
    ///
    /// # Panics
    ///
    /// `values` sayı veya para değilse durur.\
    /// Stops if `values` is not a number or money.
    #[must_use]
    pub fn new<Label: Into<String>>(
        kind: ChartKind,
        values: ColumnKind,
        labels: impl IntoIterator<Item = Label>,
    ) -> Self {
        assert!(values.is_number(), "grafiğin değeri sayı veya paradır");
        Self {
            kind,
            values,
            unit: String::new(),
            labels: labels.into_iter().map(Into::into).collect(),
            series: Vec::new(),
        }
    }

    /// Değerin arkasına yazılan birim: `kg`.\
    /// The unit written after the value: `kg`.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    /// Bir seri ekler; rengi, eklenme sırasına göredir.\
    /// Adds a series; its color follows the order of adding.
    #[must_use]
    pub fn with<Value: Into<Option<i64>>>(
        self,
        name: impl Into<String>,
        values: impl IntoIterator<Item = Value>,
    ) -> Self {
        let color = self.series.len();
        self.with_color(color, name, values)
    }

    /// Rengi verilen bir seri ekler. Serileri değişen grafikte her seri kendi rengini korur.\
    /// Adds a series with the given color. In a chart whose series change, each keeps its color.
    ///
    /// # Panics
    ///
    /// Sekizden çok seride veya 7'den büyük renkte durur; kalanlar “Diğer” adıyla toplanmalıdır.\
    /// Stops with more than eight series or a color above 7; the rest must be added up as “Other”.
    #[must_use]
    pub fn with_color<Value: Into<Option<i64>>>(
        mut self,
        color: usize,
        name: impl Into<String>,
        values: impl IntoIterator<Item = Value>,
    ) -> Self {
        assert!(
            color < MOST_SERIES && self.series.len() < MOST_SERIES,
            "grafikte en çok sekiz seri ve renk olur"
        );
        self.series.push(Series {
            name: name.into(),
            values: values.into_iter().map(Into::into).collect(),
            color,
        });
        self
    }

    /// Türü.\
    /// Its kind.
    #[must_use]
    pub const fn kind(&self) -> ChartKind {
        self.kind
    }

    /// Başlıkları.\
    /// Its labels.
    #[must_use]
    pub fn labels(&self) -> &[String] {
        &self.labels
    }

    /// Serileri.\
    /// Its series.
    #[must_use]
    pub fn series(&self) -> &[Series] {
        &self.series
    }

    /// Gezilen yerlerin sayısı: halkada dilimler, ötekilerde başlıklar.\
    /// The number of places to walk through: slices in a ring, labels in the others.
    #[must_use]
    pub fn count(&self) -> usize {
        if self.kind == ChartKind::Ring {
            self.series.len()
        } else {
            self.labels.len()
        }
    }

    /// Çizilecek değer yok mu?\
    /// Is there no value to draw?
    #[must_use]
    pub fn is_empty(&self) -> bool {
        match self.kind {
            ChartKind::Ring => self.slices().is_empty(),
            _ => (0..self.series.len()).all(|series| self.known(series).next().is_none()),
        }
    }

    /// Değerin yazımı.\
    /// The value as written.
    #[must_use]
    pub fn write(&self, value: i64, locale: &Locale) -> String {
        self.write_with(value, self.values, locale)
    }

    fn write_with(&self, value: i64, kind: ColumnKind, locale: &Locale) -> String {
        let number = match kind {
            ColumnKind::Money(currency) => currency.format(value, locale.numbers),
            ColumnKind::Number(decimals) => locale.numbers.format(value, decimals),
            _ => String::new(),
        };
        if self.unit.is_empty() {
            number
        } else {
            format!("{number} {}", self.unit)
        }
    }

    fn known(&self, series: usize) -> impl Iterator<Item = (usize, i64)> {
        let values = self.series[series].values.iter().take(self.labels.len());
        let values = values.enumerate();
        values.filter_map(|(label, value)| Some((label, (*value)?)))
    }

    fn scale(&self) -> Scale {
        let all = 0..self.series.len();
        let values: Vec<i64> = if self.kind == ChartKind::Stacked {
            let mut ends = vec![[0_i64; 2]; self.labels.len()];
            for (label, value) in all.flat_map(|series| self.known(series)) {
                let end = &mut ends[label][usize::from(value > 0)];
                *end = end.saturating_add(value);
            }
            ends.into_iter().flatten().collect()
        } else {
            let values = all.flat_map(|series| self.known(series));
            values.map(|(_, value)| value).collect()
        };
        let low = values.iter().copied().min().unwrap_or(0);
        let high = values.iter().copied().max().unwrap_or(0);
        // Birbirine yakın değerlerin çizgisi sıfırdan başlatılırsa değişim görünmez. Boyu değeri
        // anlatan sütun ve alan her zaman sıfırdan başlar.
        // If the line of values close to each other starts from zero, the change is not seen. A
        // column or an area, whose length tells the value, always starts from zero.
        let close = high.saturating_sub(low) < low.saturating_abs() / 4;
        if self.kind == ChartKind::Lines && low > 0 && close {
            Scale::new(low, high)
        } else {
            Scale::new(low.min(0), high.max(0))
        }
    }

    /// Değer çizgileri. Yuvarlak sayılarda durur; hepsi tam sayıysa kesir yazılmaz.\
    /// The lines of the value axis. They stand at round numbers; if all of them are whole numbers,
    /// decimals are not written.
    #[must_use]
    pub fn ticks(&self, locale: &Locale) -> Vec<Tick> {
        let scale = self.scale();
        let decimals = match self.values {
            ColumnKind::Money(currency) => currency.decimals,
            ColumnKind::Number(decimals) => decimals,
            _ => 0,
        };
        let one = 10_i64.saturating_pow(decimals.into());
        let whole = scale.steps().all(|value| value % one == 0);
        let write = |value: i64| match self.values {
            ColumnKind::Money(mut currency) if whole => {
                currency.decimals = 0;
                self.write_with(value / one, ColumnKind::Money(currency), locale)
            }
            ColumnKind::Number(_) if whole => {
                self.write_with(value / one, ColumnKind::Number(0), locale)
            }
            kind => self.write_with(value, kind, locale),
        };
        let tick = |value| Tick {
            place: scale.place(value),
            text: write(value),
            zero: value == 0,
        };
        scale.steps().map(tick).collect()
    }

    /// Sütunlar ve çubuklar.\
    /// The columns and bars.
    #[must_use]
    pub fn bars(&self) -> Vec<Bar> {
        let scale = self.scale();
        let mut bars: Vec<Bar> = Vec::new();
        let mut ends = vec![[0_i64; 2]; self.labels.len()];
        for series in 0..self.series.len() {
            for (label, value) in self.known(series).filter(|(_, value)| *value != 0) {
                let up = value > 0;
                let from = if self.kind == ChartKind::Stacked {
                    let end = &mut ends[label][usize::from(up)];
                    let from = *end;
                    *end = end.saturating_add(value);
                    let same = |bar: &&mut Bar| bar.label == label && (bar.end > bar.start) == up;
                    if let Some(below) = bars.iter_mut().rev().find(same) {
                        below.outer = false;
                    }
                    from
                } else {
                    0
                };
                bars.push(Bar {
                    label,
                    series,
                    start: scale.place(from),
                    end: scale.place(from.saturating_add(value)),
                    outer: true,
                });
            }
        }
        bars
    }

    /// Bilinmeyen değerlerde kesilen çizgiler. Tek noktalı parça yalnız nokta olarak çizilir.\
    /// The lines, cut at unknown values. A part with one point is drawn only as a dot.
    #[must_use]
    pub fn runs(&self) -> Vec<Run> {
        let scale = self.scale();
        let mut runs = Vec::new();
        for series in 0..self.series.len() {
            let mut last = None;
            for (label, value) in self.known(series) {
                if last.is_none_or(|last| last + 1 != label) {
                    let points = Vec::new();
                    runs.push(Run { series, points });
                }
                last = Some(label);
                if let Some(run) = runs.last_mut() {
                    run.points.push((self.middle(label), scale.place(value)));
                }
            }
        }
        runs
    }

    /// Başlığın ortasının baştan uzaklığı.\
    /// The distance of the middle of a label from the start.
    #[must_use]
    pub fn middle(&self, label: usize) -> f64 {
        (label as f64 + 0.5) / self.labels.len().max(1) as f64
    }

    /// Bu başlıkta noktası olan seriler ve noktanın değer eksenindeki yeri.\
    /// The series that have a point at this label and the place of the point on the value axis.
    #[must_use]
    pub fn points(&self, label: usize) -> Vec<(usize, f64)> {
        let scale = self.scale();
        let point = |series: usize| {
            let value = self.series[series].values.get(label).copied().flatten()?;
            Some((series, scale.place(value)))
        };
        (0..self.series.len()).filter_map(point).collect()
    }

    /// Halkanın dilimleri. Sıfır ve eksi değerin dilimi olmaz.\
    /// The slices of the ring. A zero or negative value has no slice.
    #[must_use]
    pub fn slices(&self) -> Vec<Slice> {
        let parts = self.series.iter().map(|one| one.total().max(0) as f64);
        let total: f64 = parts.clone().sum();
        let mut start = 0.0;
        let slice = |(series, part): (usize, f64)| {
            let end = start + part / total;
            let slice = Slice { series, start, end };
            start = end;
            slice
        };
        let shown = parts.enumerate().filter(|(_, part)| *part > 0.0);
        shown.map(slice).collect()
    }

    /// Halkanın ortasında yazan toplam.\
    /// The total written in the middle of the ring.
    #[must_use]
    pub fn total(&self, locale: &Locale) -> String {
        let totals = self.series.iter().map(|one| one.total().max(0));
        self.write(totals.fold(0, i64::saturating_add), locale)
    }

    /// Serilerin adları ve renkleri; halkada değerleri de yazar. Tek serili grafikte boştur, onu
    /// grafiğin başlığı anlatır.\
    /// The names and colors of the series; in a ring also their values. It is empty in a chart
    /// with one series, which the title of the chart explains.
    #[must_use]
    pub fn legend(&self, locale: &Locale) -> Vec<Entry> {
        let ring = self.kind == ChartKind::Ring;
        if self.series.len() < 2 && !ring {
            return Vec::new();
        }
        let entry = |one: &Series| Entry {
            color: one.color,
            name: one.name.clone(),
            value: if ring {
                self.write(one.total(), locale)
            } else {
                String::new()
            },
        };
        self.series.iter().map(entry).collect()
    }

    /// Bir yerde okunan başlık ve değerler. Halkada başlık boştur.\
    /// The label and the values read at a place. In a ring the label is empty.
    #[must_use]
    pub fn read(&self, at: usize, locale: &Locale) -> (String, Vec<Entry>) {
        if self.kind == ChartKind::Ring {
            let own = self.legend(locale).into_iter().nth(at);
            return (String::new(), own.into_iter().collect());
        }
        let entry = |one: &Series| {
            let value = one.values.get(at).copied().flatten();
            Entry {
                color: one.color,
                name: one.name.clone(),
                value: value.map_or(UNKNOWN.to_owned(), |value| self.write(value, locale)),
            }
        };
        let label = self.labels.get(at).cloned().unwrap_or_default();
        (label, self.series.iter().map(entry).collect())
    }

    /// Bir yerin ekran okuyucuda okunan yazısı: “Mart, Satış: 40, İade: 2”.\
    /// The text of a place read by the screen reader: “March, Sales: 40, Returns: 2”.
    #[must_use]
    pub fn say(&self, at: usize, locale: &Locale) -> String {
        let (label, entries) = self.read(at, locale);
        let entry = |entry: Entry| format!("{}: {}", entry.name, entry.value);
        let label = Some(label).filter(|label| !label.is_empty());
        let all: Vec<_> = label
            .into_iter()
            .chain(entries.into_iter().map(entry))
            .collect();
        all.join(", ")
    }

    /// Yan yana sığması için kaç başlıktan birinin yazılacağı. `room`, eksenin harf sayısıyla
    /// genişliğidir.\
    /// One of how many labels is written so that they fit side by side. `room` is the width of the
    /// axis in letters.
    #[must_use]
    pub fn label_step(&self, room: f64) -> usize {
        let letters = |label: &String| label.chars().count();
        let longest = self.labels.iter().map(letters).max().unwrap_or(0) + 2;
        let needed = (longest * self.labels.len()) as f64 / room.max(1.0);
        (needed.ceil() as usize).max(1)
    }
}

/// Uçları ve araları yuvarlak sayılar olan değer ekseni.\
/// A value axis whose ends and steps are round numbers.
#[derive(Debug, Clone, Copy)]
struct Scale {
    low: i64,
    high: i64,
    step: i64,
}

impl Scale {
    const MOST_STEPS: f64 = 5.0;

    fn new(low: i64, high: i64) -> Self {
        let high = high.max(low.saturating_add(1));
        let least = (high as f64 - low as f64) / Self::MOST_STEPS;
        let mut step = 1_i64;
        // 1, 2, 5, 10, 20, 50 diye büyür.
        // Grows as 1, 2, 5, 10, 20, 50.
        for by in [2.0, 2.5, 2.0].into_iter().cycle() {
            if step as f64 >= least || step > i64::MAX / 3 {
                break;
            }
            step = (step as f64 * by) as i64;
        }
        let floor = |value: i64| value.div_euclid(step).saturating_mul(step);
        let top = floor(high);
        Self {
            low: floor(low),
            high: if top < high {
                top.saturating_add(step)
            } else {
                top
            },
            step,
        }
    }

    fn steps(self) -> impl Iterator<Item = i64> {
        let next = move |value: &i64| value.checked_add(self.step);
        std::iter::successors(Some(self.low), next).take_while(move |value| *value <= self.high)
    }

    fn place(self, value: i64) -> f64 {
        (value as f64 - self.low as f64) / (self.high as f64 - self.low as f64)
    }
}

#[cfg(test)]
mod tests {
    use turevia_locale::Currency;

    use super::*;

    const TR: Locale = Locale::TURKISH;

    fn sales(kind: ChartKind) -> Chart {
        Chart::new(
            kind,
            ColumnKind::Money(Currency::LIRA),
            ["Ocak", "Şubat", "Mart"],
        )
        .with("Satış", [120_000, 340_050, 90_000])
        .with("İade", [Some(-10_000), None, Some(5_000)])
    }

    /// Neyi: eksendeki sayıların yuvarlak olması ve sıfırın yeri. Niçin: sütun sıfırdan başlamazsa
    /// farklar olduğundan büyük görünür. Nasıl: dar, eksili, boş ve en geniş aralıklar verilir;
    /// yakın değerler çizgide ve alanda karşılaştırılır.
    /// What: the numbers of the axis are round, and the place of zero. Why: if a column does not
    /// start from zero, differences look larger than they are. How: narrow, negative, empty and the
    /// widest ranges are given, and close values are compared as a line and as an area.
    #[test]
    fn the_axis_stands_at_round_numbers() {
        let steps = |low, high| Scale::new(low, high).steps().collect::<Vec<_>>();
        assert_eq!(steps(0, 97), [0, 20, 40, 60, 80, 100]);
        assert_eq!(steps(0, 3), [0, 1, 2, 3]);
        assert_eq!(steps(-30, 45), [-40, -20, 0, 20, 40, 60]);
        assert_eq!(steps(0, 0), [0, 1]);
        assert!(steps(i64::MIN, i64::MAX).len() > 1);

        let ticks = sales(ChartKind::Columns).ticks(&TR);
        let texts: Vec<_> = ticks.iter().map(|tick| tick.text.as_str()).collect();
        assert_eq!(
            texts,
            ["-₺1.000", "₺0", "₺1.000", "₺2.000", "₺3.000", "₺4.000"]
        );
        assert!(ticks[1].zero);

        // Yakın değerlerin yalnız çizgisi sıfırdan başlamaz.
        // Only the line of close values does not start from zero.
        let near = |kind| Chart::new(kind, ColumnKind::Number(0), ["a", "b"]).with("x", [95, 99]);
        assert!(near(ChartKind::Lines).ticks(&TR)[0].text != "0");
        assert_eq!(near(ChartKind::Areas).ticks(&TR)[0].text, "0");
    }

    /// Neyi: grafikteki noktanın sözle anlatılması. Niçin: grafiği göremeyen değeri yalnız bu
    /// cümleden öğrenir. Nasıl: bilinmeyen değeri olan bir ay ve birimi olan tek serili grafik
    /// okutulur.
    /// What: a point of a chart told in words. Why: a person who cannot see the chart learns the
    /// value only from this sentence. How: a month with an unknown value and a chart of one series
    /// with a unit are read.
    #[test]
    fn values_are_read_with_their_names() {
        let chart = sales(ChartKind::Lines);
        assert_eq!(chart.say(1, &TR), "Şubat, Satış: ₺3.400,50, İade: -");
        assert_eq!(chart.legend(&TR).len(), 2);
        let one = Chart::new(ChartKind::Bars, ColumnKind::Number(1), ["a"]).with("x", [15]);
        assert!(one.legend(&TR).is_empty());
        assert_eq!(one.unit("kg").say(0, &TR), "a, x: 1,5 kg");
    }

    /// Neyi: üst üste sütunlarda artıların yukarı, eksilerin aşağı birikmesi. Niçin: hepsi aynı
    /// yöne eklenirse eksi değer artı gibi görünür. Nasıl: iki artı ve bir eksi değer verilir;
    /// başlangıçlara ve köşesi yuvarlanacak uçlara bakılır.
    /// What: in stacked columns positive values pile up and negative ones pile down. Why: if all
    /// were added the same way, a negative value would look positive. How: two positive values and
    /// a negative one are given; their starts and the ends to be rounded are looked at.
    #[test]
    fn stacked_columns_grow_on_both_sides_of_zero() {
        let chart = Chart::new(ChartKind::Stacked, ColumnKind::Number(0), ["a"])
            .with("x", [30])
            .with("y", [-20])
            .with("z", [30]);
        let bars = chart.bars();
        assert_eq!(bars[2].start, bars[0].end);
        assert_eq!(bars[1].start, bars[0].start);
        assert!(bars[1].end < bars[1].start);
        let outer: Vec<_> = bars.iter().map(|bar| bar.outer).collect();
        assert_eq!(outer, [false, true, true]);
    }

    /// Neyi: bilinmeyen değerde çizginin kesilmesi. Niçin: kesilmezse grafik olmayan bir değeri
    /// varmış gibi gösterir. Nasıl: ortasında boşluk olan serinin kaç parçaya ayrıldığına bakılır.
    /// What: an unknown value cuts the line. Why: otherwise the chart would show a value that does
    /// not exist. How: a series with a gap in the middle is read and its parts are counted.
    #[test]
    fn an_unknown_value_cuts_the_line() {
        let runs = sales(ChartKind::Lines).runs();
        let sizes = runs.iter().map(|run| (run.series, run.points.len()));
        assert_eq!(sizes.collect::<Vec<_>>(), [(0, 3), (1, 1), (1, 1)]);
        let points = sales(ChartKind::Lines).points(1);
        assert_eq!(points.len(), 1);
    }

    /// Neyi: halkanın serilerin toplamına göre bölünmesi. Niçin: sıfır olan dilim çizilirse
    /// görünmeyen bir parçaya basılabilir. Nasıl: biri sıfır olan üç seri verilir; dilimlerin
    /// sonuna ve toplama bakılır.
    /// What: a ring is split by the totals of the series. Why: if a slice of zero were drawn, a
    /// part that is not seen could be pressed. How: three series are given, one of them zero; the
    /// ends of the slices and the total are looked at.
    #[test]
    fn a_ring_is_split_by_totals() {
        let ring = Chart::new(ChartKind::Ring, ColumnKind::Number(0), [""; 0])
            .with("a", [20, 30])
            .with("b", [0])
            .with("c", [150]);
        let ends: Vec<_> = ring
            .slices()
            .iter()
            .map(|one| (one.series, one.end))
            .collect();
        assert_eq!(ends, [(0, 0.25), (2, 1.0)]);
        assert_eq!(ring.total(&TR), "200");
        assert_eq!(ring.say(2, &TR), "c: 150");
        assert!(!ring.is_empty());
        assert!(Chart::new(ChartKind::Ring, ColumnKind::Number(0), [""; 0]).is_empty());
    }

    /// Neyi: sığmayan etiketlerin seyreltilmesi. Niçin: üst üste binen ay adları okunmaz. Nasıl: on
    /// iki uzun ad geniş ve dar yerde denenir.
    /// What: labels that do not fit are thinned out. Why: month names on top of each other cannot
    /// be read. How: twelve long names are tried in a wide and in a narrow place.
    #[test]
    fn long_labels_are_thinned() {
        let chart = Chart::new(ChartKind::Columns, ColumnKind::Number(0), ["Ağustos"; 12]);
        assert_eq!(chart.label_step(120.0), 1);
        assert_eq!(chart.label_step(40.0), 3);
    }
}
