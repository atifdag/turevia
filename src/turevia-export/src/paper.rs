//! Yazdırılan rapor: kâğıda sığan tablo. Her ortam PDF'i bundan üretir.\
//! The printed report: a table that fits on paper. Every environment makes the PDF from it.

use std::fmt::Write;

use turevia_data::ColumnKind;
use turevia_locale::{Direction, Locale};
use turevia_messages::Words;

use crate::Report;

/// Dik sayfaya yan yana sığan harf sayısı; daha genişi yan sayfaya yazılır.\
/// The number of letters that fit side by side on an upright page; a wider one goes on a sideways
/// page.
const UPRIGHT: usize = 95;

const STYLE: &str = include_str!("paper.css");

/// HTML'de anlamı olan karakterleri yazı olarak verir.\
/// Gives the characters that have a meaning in HTML as text.
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(letter),
        }
    }
    out
}

impl Report {
    /// Yazdırılacak başlık ve tablo, HTML olarak. Web sayfasında `tv-print` sınıflı bir öğenin
    /// içine konur; yazdırırken yalnız o görünür.\
    /// The heading and the table to print, as HTML. On a web page it goes inside an element with
    /// the class `tv-print`; only that is seen while printing.
    #[must_use]
    pub fn paper(&self, locale: &Locale) -> String {
        let columns = self.columns();
        let mut widths: Vec<usize> = columns.iter().map(|own| own.0.chars().count()).collect();
        let line = |name: &str, texts: &[String]| {
            let mut row = "<tr>".to_owned();
            for (text, (_, kind)) in texts.iter().zip(columns) {
                // Açık olan hücrede “Evet” yazar.
                // A cell that is on says “Yes”.
                let on = *kind == ColumnKind::Switch && name == "td" && text == "1";
                let text = escaped(if on { Words::of(locale).yes } else { text });
                let side = if kind.is_number() { "number" } else { "words" };
                let _ = write!(
                    row,
                    "<{name} dir=\"auto\" class=\"tv-{side}\">{text}</{name}>"
                );
            }
            row + "</tr>"
        };
        let headings: Vec<String> = columns.iter().map(|column| column.0.clone()).collect();
        let head = line("th", &headings);
        let mut body = String::new();
        for texts in self.lines(locale) {
            for (width, text) in widths.iter_mut().zip(&texts) {
                *width = text.chars().count().max(*width);
            }
            body.push_str(&line("td", &texts));
        }
        let wide = widths.iter().map(|width| width + 2).sum::<usize>() > UPRIGHT;
        let turn = if wide { "A4 landscape" } else { "A4" };
        let title = escaped(self.title());
        format!(
            "<style>{STYLE}@page {{ size: {turn}; }}</style><h1>{title}</h1>\
             <table><thead>{head}</thead><tbody>{body}</tbody></table>"
        )
    }

    /// Tek başına duran yazdırma sayfası; tarayıcıda açılınca yazdırma penceresini kendisi açar.\
    /// A page to print that stands on its own; when it is opened in a browser it opens the print
    /// window by itself.
    #[must_use]
    pub fn page(&self, locale: &Locale) -> String {
        let (title, paper) = (escaped(self.title()), self.paper(locale));
        let direction = match locale.direction {
            Direction::RightToLeft => "rtl",
            Direction::LeftToRight => "ltr",
        };
        format!(
            "<!DOCTYPE html><html lang=\"{}\" dir=\"{direction}\"><head><meta charset=\"utf-8\">\
             <title>{title}</title></head><body style=\"font-family: system-ui, sans-serif\">\
             <div class=\"tv-print\">{paper}</div>\
             <script>addEventListener(\"load\", () => print());</script></body></html>",
            locale.id
        )
    }
}

#[cfg(test)]
mod tests {
    use turevia_data::Cell;

    use super::*;

    /// Kayıttaki yazının sayfada komuta dönüşmediğini ve açık hücrenin sözle yazıldığını sınar:
    /// HTML benzeri bir ad ve açık bir hücre verilir, sayfanın içindeki yazıya bakılır.
    /// Tests that a text in a record does not turn into a command on the page and that a cell that
    /// is on is written in words: a name that looks like HTML and a cell that is on are given, and
    /// the text in the page is looked at.
    #[test]
    fn a_record_stays_text_on_paper() {
        let columns = [("Ad", ColumnKind::Text), ("Satışta", ColumnKind::Switch)];
        let rows = [vec![Cell::from("<b>Çay & \"şeker\"</b>"), Cell::On]];
        let paper = Report::new("Stok", columns, rows).paper(&Locale::TURKISH);
        assert!(paper.contains("&lt;b&gt;Çay &amp; &quot;şeker&quot;&lt;/b&gt;</td>"));
        assert!(paper.contains(">Evet</td>"));
        assert!(paper.contains("size: A4;"));
    }

    /// Geniş tablonun yan sayfaya, Arapça raporun sağdan sola yazıldığını sınar: on uzun sütun
    /// verilir, sayfanın ayarlarına bakılır.
    /// Tests that a wide table goes on a sideways page and that an Arabic report is written from
    /// right to left: ten long columns are given and the settings of the page are looked at.
    #[test]
    fn a_wide_report_turns_the_page() {
        let columns = ["uzun sütun adı"; 10].map(|name| (name, ColumnKind::Text));
        let page = Report::new("تقرير", columns, []).page(&Locale::ARABIC);
        assert!(page.contains("size: A4 landscape;"));
        assert!(page.contains("lang=\"ar\" dir=\"rtl\""));
    }
}
