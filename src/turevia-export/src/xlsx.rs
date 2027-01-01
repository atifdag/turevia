//! Excel dosyası. Sayı, tutar ve tarih yazı olarak değil kendi türüyle yazılır; Excel'de toplanır,
//! sıralanır ve okuyanın bilgisayarındaki biçimde görünür.\
//! The Excel file. Numbers, amounts and dates are written as their own kind and not as text; Excel
//! adds them up, sorts them and shows them in the form of the reader's computer.

use std::fmt::Write;

use turevia_data::{Cell, ColumnKind};
use turevia_locale::{Date, Direction, Locale, Time};

use crate::Report;
use crate::report::cleaned;
use crate::zip::zip;

/// Excel'in sınırları: satır sayısı, bir hücrenin ve sayfa adının uzunluğu.\
/// The limits of Excel: the number of rows, the length of a cell and of the name of a page.
const MOST_ROWS: usize = 1_048_575;
const LONGEST_TEXT: usize = 32_767;
const LONGEST_NAME: usize = 31;

/// Sütunun en geniş hâli, harf olarak.\
/// The widest a column can be, in letters.
const WIDEST: usize = 60;

/// 1 Ocak 0001'den Excel'in ilk gününe kadar geçen gün sayısı.\
/// The number of days from 1 January 0001 to the first day of Excel.
const FIRST_DAY: i32 = 693_593;

/// Excel 1900'ü artık yıl sayar; 1 Mart 1900'den önceki gün kayar ve yazı olarak verilir.\
/// Excel counts 1900 as a leap year; a day before 1 March 1900 shifts and is given as text.
const FIRST_RIGHT_DAY: i32 = 61;

/// Hazır görünüşler: düz ve başlık. Sütunların görünüşü bunlardan sonra gelir.\
/// The fixed looks: plain and heading. The looks of the columns come after them.
const PLAIN: usize = 0;
const HEADING: usize = 1;

const XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const LINKS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PACKAGE: &str = "http://schemas.openxmlformats.org/package/2006";
const KIND: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml";

impl Report {
    /// Excel dosyasının içeriği. Başlık satırı yerinde durur ve süzülebilir; `=` ile başlayan yazı
    /// formül olmaz.\
    /// The content of the Excel file. The heading row stays in place and can be filtered; a text
    /// that starts with `=` does not become a formula.
    #[must_use]
    pub fn xlsx(&self, locale: &Locale) -> Vec<u8> {
        let name = cleaned(&self.title, r"[]:*?/\");
        let name = cut(name.trim_matches(['\'', ' ']), LONGEST_NAME).trim_end_matches(['\'', ' ']);
        let name = if name.is_empty() { "1" } else { name };
        let link = |id: usize, kind: &str, to: &str| {
            format!(r#"<Relationship Id="rId{id}" Type="{LINKS}/{kind}" Target="{to}"/>"#)
        };
        let links = |links: String| {
            format!(
                r#"{XML}<Relationships xmlns="{PACKAGE}/relationships">{links}</Relationships>"#
            )
        };
        let part = |path: &str, kind: &str| {
            format!(r#"<Override PartName="/xl/{path}.xml" ContentType="{KIND}.{kind}+xml"/>"#)
        };
        let types = format!(
            concat!(
                r#"{}<Types xmlns="{}/content-types">"#,
                r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#,
                r#"<Default Extension="xml" ContentType="application/xml"/>{}{}{}</Types>"#
            ),
            XML,
            PACKAGE,
            part("workbook", "sheet.main"),
            part("styles", "styles"),
            part("worksheets/sheet1", "worksheet"),
        );
        let book = format!(
            concat!(
                r#"{}<workbook xmlns="{}" xmlns:r="{}"><sheets>"#,
                r#"<sheet name="{}" sheetId="1" r:id="rId1"/></sheets></workbook>"#
            ),
            XML,
            MAIN,
            LINKS,
            escaped(name)
        );
        let inside =
            link(1, "worksheet", "worksheets/sheet1.xml") + &link(2, "styles", "styles.xml");
        zip(&[
            ("[Content_Types].xml", types),
            (
                "_rels/.rels",
                links(link(1, "officeDocument", "xl/workbook.xml")),
            ),
            ("xl/workbook.xml", book),
            ("xl/_rels/workbook.xml.rels", links(inside)),
            ("xl/styles.xml", self.styles()),
            ("xl/worksheets/sheet1.xml", self.worksheet(locale)),
        ])
    }

    /// Her sütunun sayı biçimi, iki hazır görünüşten sonra.\
    /// The number format of every column, after the two fixed looks.
    fn styles(&self) -> String {
        let (mut formats, mut looks) = (String::new(), String::new());
        for (at, (_, kind)) in self.columns.iter().enumerate() {
            // Excel 164'ten küçük numaraları kendi hazır biçimlerine ayırır.
            // Excel keeps the numbers below 164 for its own formats.
            let id = match kind {
                ColumnKind::Date => 14,
                ColumnKind::Time => 20,
                ColumnKind::DateTime => 22,
                ColumnKind::Number(_) | ColumnKind::Money(_) => 164 + at,
                _ => 0,
            };
            if id >= 164 {
                let format = escaped(&pattern(*kind));
                let _ = write!(
                    formats,
                    r#"<numFmt numFmtId="{id}" formatCode="{format}"/>"#
                );
            }
            looks.push_str(&look(id, 0));
        }
        if !formats.is_empty() {
            let count = formats.matches("<numFmt ").count();
            formats = format!(r#"<numFmts count="{count}">{formats}</numFmts>"#);
        }
        let font =
            |bold: &str| format!(r#"<font>{bold}<sz val="11"/><name val="Calibri"/></font>"#);
        format!(
            concat!(
                r#"{}<styleSheet xmlns="{}">{}<fonts count="2">{}{}</fonts>"#,
                r#"<fills count="2"><fill><patternFill patternType="none"/></fill>"#,
                r#"<fill><patternFill patternType="gray125"/></fill></fills>"#,
                r#"<borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders>"#,
                r#"<cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>"#,
                r#"<cellXfs count="{}">{}{}{}</cellXfs></styleSheet>"#
            ),
            XML,
            MAIN,
            formats,
            font(""),
            font("<b/>"),
            self.columns.len() + 2,
            look(0, 0),
            look(0, 1),
            looks
        )
    }

    fn worksheet(&self, locale: &Locale) -> String {
        let rows = &self.rows[..self.rows.len().min(MOST_ROWS)];
        let turned = if locale.direction == Direction::RightToLeft {
            r#" rightToLeft="1""#
        } else {
            ""
        };
        let mut out = format!(
            concat!(
                r#"{}<worksheet xmlns="{}"><sheetViews><sheetView{} workbookViewId="0">"#,
                r#"<pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/>"#,
                r#"</sheetView></sheetViews>"#
            ),
            XML, MAIN, turned
        );
        if !self.columns.is_empty() {
            out.push_str("<cols>");
            for (at, (heading, kind)) in self.columns.iter().enumerate() {
                let cells = rows.iter().filter_map(|row| row.get(at));
                let long = cells.map(|cell| cell.format(*kind, locale).chars().count());
                // Başlığın yanında süzme düğmesine de yer kalır.
                // Room is left for the filter button next to the heading.
                let width = long.max().unwrap_or(0).max(heading.chars().count() + 3);
                let (at, width) = (at + 1, width.min(WIDEST) + 2);
                let _ = write!(
                    out,
                    r#"<col min="{at}" max="{at}" width="{width}" customWidth="1"/>"#
                );
            }
            out.push_str("</cols>");
        }
        out.push_str(r#"<sheetData><row r="1">"#);
        for (at, (heading, _)) in self.columns.iter().enumerate() {
            write_text(&mut out, &format!("{}1", letters(at)), HEADING, heading);
        }
        out.push_str("</row>");
        for (row, cells) in (2..).zip(rows) {
            let _ = write!(out, r#"<row r="{row}">"#);
            for (at, (cell, column)) in cells.iter().zip(&self.columns).enumerate() {
                let place = format!("{}{row}", letters(at));
                write_cell(&mut out, &place, at + 2, cell, column.1, locale);
            }
            out.push_str("</row>");
        }
        out.push_str("</sheetData>");
        if let Some(last) = self.columns.len().checked_sub(1) {
            let area = format!("A1:{}{}", letters(last), rows.len() + 1);
            // Bilerek yazı bırakılan numaraları Excel hata diye işaretlemesin.
            // So that Excel does not mark numbers left as text on purpose as errors.
            let _ = write!(
                out,
                concat!(
                    r#"<autoFilter ref="{0}"/><ignoredErrors>"#,
                    r#"<ignoredError sqref="{0}" numberStoredAsText="1"/></ignoredErrors>"#
                ),
                area
            );
        }
        out + "</worksheet>"
    }
}

fn look(format: usize, font: u8) -> String {
    format!(
        concat!(
            r#"<xf numFmtId="{}" fontId="{}" fillId="0" borderId="0" xfId="0" "#,
            r#"applyNumberFormat="1" applyFont="1"/>"#
        ),
        format, font
    )
}

/// Excel'in sayı biçimi. İşaretlerini okuyanın bilgisayarı seçer.\
/// The number format of Excel. The reader's computer chooses its marks.
fn pattern(kind: ColumnKind) -> String {
    let number = |decimals: u8| match decimals {
        0 => "#,##0".to_owned(),
        _ => format!("#,##0.{}", "0".repeat(decimals.into())),
    };
    match kind {
        ColumnKind::Money(currency) => {
            let sign = currency.symbol.replace('"', "");
            let number = number(currency.decimals);
            format!("\"{sign}\"{number};-\"{sign}\"{number}")
        }
        ColumnKind::Number(decimals) => number(decimals),
        _ => number(0),
    }
}

fn write_cell(
    out: &mut String,
    place: &str,
    look: usize,
    cell: &Cell,
    kind: ColumnKind,
    locale: &Locale,
) {
    let part =
        |time: Time| f64::from(u16::from(time.hour()) * 60 + u16::from(time.minute())) / 1_440.0;
    let day = |day: Date| Some(day.number() - FIRST_DAY).filter(|day| *day >= FIRST_RIGHT_DAY);
    let decimals = match kind {
        ColumnKind::Number(decimals) => decimals,
        ColumnKind::Money(currency) => currency.decimals,
        _ => 0,
    };
    // Excel'de saat, günün kesridir: 12.00 yarım gündür.
    // In Excel a time is a part of the day: noon is half a day.
    let value = match cell {
        Cell::Number(value) => Some(plain(*value, decimals)),
        Cell::Date(date) => day(*date).map(|day| day.to_string()),
        Cell::Time(time) => Some(part(*time).to_string()),
        Cell::DateTime(at) => day(at.date).map(|day| (f64::from(day) + part(at.time)).to_string()),
        _ => None,
    };
    if kind == ColumnKind::Switch && !matches!(cell, Cell::Text(_)) {
        let on = u8::from(*cell == Cell::On);
        let _ = write!(out, r#"<c r="{place}" s="{PLAIN}" t="b"><v>{on}</v></c>"#);
    } else if let Some(value) = value {
        let _ = write!(out, r#"<c r="{place}" s="{look}"><v>{value}</v></c>"#);
    } else if !cell.is_blank() {
        write_text(out, place, PLAIN, &cell.format(kind, locale));
    }
}

/// Dosyadaki sayı: kesir işareti hep noktadır.\
/// The number in the file: its decimal mark is always a point.
fn plain(value: i64, decimals: u8) -> String {
    let digits = format!(
        "{:0>width$}",
        value.unsigned_abs(),
        width = usize::from(decimals) + 1
    );
    let (whole, part) = digits.split_at(digits.len() - usize::from(decimals));
    let sign = if value < 0 { "-" } else { "" };
    let point = if part.is_empty() { "" } else { "." };
    format!("{sign}{whole}{point}{part}")
}

fn write_text(out: &mut String, place: &str, look: usize, text: &str) {
    let text = escaped(cut(text, LONGEST_TEXT));
    let _ = write!(
        out,
        concat!(
            r#"<c r="{}" s="{}" t="inlineStr"><is>"#,
            r#"<t xml:space="preserve">{}</t></is></c>"#
        ),
        place, look, text
    );
}

/// Sütunun harfleri: A, B … Z, AA.\
/// The letters of a column: A, B … Z, AA.
fn letters(column: usize) -> String {
    let last = char::from(b'A' + (column % 26) as u8);
    match column / 26 {
        0 => last.to_string(),
        rest => letters(rest - 1) + &last.to_string(),
    }
}

/// Yazının, Excel'in saydığı birimle en çok `most` uzunluktaki başı.\
/// The start of a text, at most `most` long in the unit Excel counts.
fn cut(text: &str, most: usize) -> &str {
    let mut length = 0;
    let end = text.char_indices().find(|(_, letter)| {
        length += letter.len_utf16();
        length > most
    });
    end.map_or(text, |(at, _)| &text[..at])
}

fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' | '\n' => out.push(letter),
            // XML bu karakterleri taşıyamaz.
            // XML cannot carry these characters.
            '\0'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => {}
            _ => out.push(letter),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use turevia_locale::{Currency, DateTime};

    use super::*;

    /// Neyi: Excel dosyasında sayının, günün ve saatin kendi türünde kalması. Niçin: yazı olarak
    /// giden sayı Excel'de toplanmaz; “=” ile başlayan yazı da formül gibi çalışmamalıdır. Nasıl:
    /// her türden bir satır ve Excel'in tanımadığı eski bir gün yazılır, sayfanın içeriği okunur.
    /// What: numbers, days and times keep their kind in the Excel file. Why: Excel cannot add up
    /// numbers written as text, and text that starts with “=” must not run as a formula. How: a row
    /// with every kind and an old day unknown to Excel are written, and the page is read.
    #[test]
    fn values_keep_their_kind() {
        let day = Date::new(2026, 12, 29).unwrap();
        let noon = Time::new(12, 0).unwrap();
        let columns = [
            ("Ad", ColumnKind::Text),
            ("Tutar", ColumnKind::Money(Currency::LIRA)),
            ("Oran", ColumnKind::Number(3)),
            ("Gün", ColumnKind::Date),
            ("Saat", ColumnKind::Time),
            ("An", ColumnKind::DateTime),
            ("Açık", ColumnKind::Switch),
        ];
        let row = vec![
            "=1+1 <Çay>".into(),
            Cell::Number(-5),
            Cell::Number(1_250),
            day.into(),
            noon.into(),
            DateTime::new(day, noon).into(),
            Cell::On,
        ];
        let old = Date::new(1899, 5, 1).unwrap();
        let odd = vec!["".into(), "çok".into(), Cell::Empty, old.into()];
        let report = Report::new("Rapor", columns, [row, odd]);
        let page = report.worksheet(&Locale::TURKISH);
        for part in [
            r#"t="inlineStr"><is><t xml:space="preserve">=1+1 &lt;Çay&gt;</t>"#,
            r#"<c r="B2" s="3"><v>-0.05</v></c>"#,
            r#"<c r="C2" s="4"><v>1.250</v></c>"#,
            r#"<c r="D2" s="5"><v>46385</v></c>"#,
            r#"<c r="E2" s="6"><v>0.5</v></c>"#,
            r#"<c r="F2" s="7"><v>46385.5</v></c>"#,
            r#"<c r="G2" s="0" t="b"><v>1</v></c>"#,
            r#"<row r="3"><c r="B3" s="0" t="inlineStr"><is><t xml:space="preserve">çok</t>"#,
            r#"preserve">01.05.1899</t></is></c></row>"#,
            r#"<autoFilter ref="A1:G3"/>"#,
        ] {
            assert!(page.contains(part), "{part}\n{page}");
        }
        assert!(report.styles().contains("&quot;₺&quot;#,##0.00;"));
        assert!(!page.contains("rightToLeft"));
        assert!(
            report
                .worksheet(&Locale::ARABIC)
                .contains(r#"rightToLeft="1""#)
        );
    }

    /// Neyi: sütun numarasının harfe çevrilmesi. Niçin: harf bir kayarsa Excel dosyayı bozuk sayar.
    /// Nasıl: harf sayısının arttığı sınırlar denenir.
    /// What: a column number becomes letters. Why: if a letter is off by one, Excel takes the file
    /// as broken. How: the places where the number of letters grows are tried.
    #[test]
    fn columns_are_named_like_excel() {
        assert_eq!(
            [0, 25, 26, 701, 702].map(letters),
            ["A", "Z", "AA", "ZZ", "AAA"]
        );
    }
}
