//! Grafiğin klavye, fare ve ekran okuyucuyla davranışı.
//! How the chart behaves with a keyboard, a mouse and a screen reader.

mod common;

use common::{Screen, find, ui};
use iced::keyboard::key::Named;
use iced::{Element, Event, Point, mouse};
use turevia_data::{Chart, ChartKind, ColumnKind};
use turevia_desktop::{ChartView, Role};
use turevia_locale::Locale;

fn sales<'a>(locale: Locale) -> Element<'a, u8> {
    let chart = Chart::new(
        ChartKind::Columns,
        ColumnKind::Number(0),
        ["Oca", "Şub", "Mar"],
    )
    .with("İzmir", [10, 20, 30])
    .with("Konya", [Some(5), None, Some(15)]);
    ChartView::new(&ui(locale), "Satış", chart).into()
}

fn said(screen: &mut Screen, locale: Locale) -> String {
    let tree = screen.read(sales(locale));
    let (_, node) = find(&tree, "Satış");
    assert_eq!(node.role(), Role::Slider);
    node.value().unwrap_or_default().to_owned()
}

fn press(screen: &mut Screen, locale: Locale, key: Named) -> String {
    assert!(screen.key(sales(locale), key).is_empty());
    said(screen, locale)
}

/// Neyi: ok tuşları, Home ve End ile gezilen yerin ekran okuyucuda okunan değerleri. Niçin: grafiği
/// görmeyen, değerleri yalnız buradan öğrenir; sağdan sola dilde ters çalışan ok yanlış ayı okutur.
/// Nasıl: aynı grafik Türkçe ve Arapça açılır, her tuştan sonra okunan yazıya bakılır.
/// What: the values the screen reader reads at the place reached with the arrow keys, Home and End.
/// Why: someone who cannot see the chart learns the values only from here; an arrow that works the
/// other way round in a right to left language reads the wrong month. How: the same chart is opened
/// in Turkish and in Arabic and the text read after every key is checked.
#[test]
fn the_keys_read_the_values_in_the_reading_direction() {
    for (locale, forward) in [
        (Locale::TURKISH, Named::ArrowRight),
        (Locale::ARABIC, Named::ArrowLeft),
    ] {
        let mut screen = Screen::new();
        screen.tab(sales(locale));
        screen.tab(sales(locale));
        let first = press(&mut screen, locale, Named::Home);
        assert!(first.contains("Oca") && first.contains("10"), "{first}");
        let next = press(&mut screen, locale, forward);
        assert!(next.contains("Şub") && next.contains("20"), "{next}");
        let last = press(&mut screen, locale, Named::End);
        assert!(last.contains("Mar") && last.contains("15"), "{last}");
        assert_eq!(press(&mut screen, locale, forward), last);
    }
}

/// Neyi: farenin üstünde durduğu sütunun okunması. Niçin: yerleşimdeki bir kayma komşu ayın
/// değerini gösterir ve kimse fark etmez. Nasıl: fare çizim alanının sonuna yakın bir yere
/// götürülür, son ayın okunduğuna bakılır; Türkçede son sağda, Arapçada soldadır.
/// What: reading the column the mouse is over. Why: a shift in the layout shows the value of the
/// next month and nobody notices. How: the mouse is taken close to the end of the drawing area and
/// the last month must be read; the end is on the right in Turkish and on the left in Arabic.
#[test]
fn the_mouse_reads_the_column_under_it() {
    for (locale, x) in [(Locale::TURKISH, 560.0), (Locale::ARABIC, 40.0)] {
        let mut screen = Screen::new();
        let place = Point::new(x, 150.0);
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: place });
        assert!(screen.at(sales(locale), moved, place).is_empty());
        let read = said(&mut screen, locale);
        assert!(read.contains("Mar"), "{read}");
    }
}

/// Neyi: tabloya geçince her satırın okunması ve bilinmeyen değerin boş sayılmaması. Niçin: renkleri
/// ayırt edemeyen kullanıcı değerleri tablodan okur; sıfır yazılan bilinmeyen değer yanlış bilgidir.
/// Nasıl: düğmeye Enter ile basılır, satırların okunan yazılarına bakılır.
/// What: every row being read after moving to the table and an unknown value not being told as zero.
/// Why: a user who cannot tell the colors apart reads the values from the table; an unknown value
/// written as zero is wrong. How: the button is pressed with Enter and the texts of the rows are
/// checked.
#[test]
fn the_table_reads_the_same_values() {
    let mut screen = Screen::new();
    let locale = Locale::TURKISH;
    screen.tab(sales(locale));
    screen.key(sales(locale), Named::Enter);
    let tree = screen.read(sales(locale));
    assert_eq!(find(&tree, "Satış").1.role(), Role::List);
    let rows = tree.nodes.iter().map(|(_, node)| node);
    let rows = rows.filter(|node| node.role() == Role::ListItem);
    let rows: Vec<_> = rows.filter_map(|node| node.label()).collect();
    let told = [
        "Oca, İzmir: 10, Konya: 5",
        "Şub, İzmir: 20, Konya: -",
        "Mar, İzmir: 30, Konya: 15",
    ];
    assert_eq!(rows, told);
}
