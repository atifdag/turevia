use turevia_data::{Cell, ColumnKind, Row, Sheet, Table};
use turevia_locale::Locale;

/// Dosya adının en uzun hâli; daha uzununu bazı dosya sistemleri kabul etmez.\
/// The longest a file name can be; some file systems do not accept a longer one.
const LONGEST_NAME: usize = 60;

/// Dışa aktarılacak kayıtlar: adı, sütunları ve satırları.\
/// The records to export: their name, columns and rows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    pub(crate) title: String,
    pub(crate) columns: Vec<(String, ColumnKind)>,
    pub(crate) rows: Vec<Vec<Cell>>,
}

impl Report {
    /// Adı, sütun başlıkları ve türleri ile satırları verilen rapor.\
    /// A report with the given name, column headings and kinds, and rows.
    #[must_use]
    pub fn new<Heading: Into<String>>(
        title: impl Into<String>,
        columns: impl IntoIterator<Item = (Heading, ColumnKind)>,
        rows: impl IntoIterator<Item = Vec<Cell>>,
    ) -> Self {
        let columns = columns
            .into_iter()
            .map(|(heading, kind)| (heading.into(), kind));
        Self {
            title: title.into(),
            columns: columns.collect(),
            rows: rows.into_iter().collect(),
        }
    }

    /// Tablonun raporu: görünen sütunlar ekrandaki sırayla. Seçili satır varsa yalnız onlar, yoksa
    /// aramadan ve filtrelerden geçenlerin hepsi girer.\
    /// The report of a table: the visible columns in the order on the screen. If there are chosen
    /// rows only they are in it, otherwise all that pass the search and the filters.
    #[must_use]
    pub fn of_table(
        title: impl Into<String>,
        table: &Table,
        rows: &[Row],
        heading: impl Fn(&'static str) -> String,
        locale: &Locale,
    ) -> Self {
        let found = table.found(rows, locale).into_iter().map(|at| &rows[at]);
        Self::with_rows(title, table, found, heading)
    }

    /// Sunucudan gelen kayıtların raporu. Süzmeyi ve sıralamayı sunucu yapmıştır; kayıtlar geldikleri
    /// sırayla girer. Seçili satır varsa yalnız onlar yazılır.\
    /// The report of records that came from a server. The server has done the filtering and the
    /// sorting; the records go in as they came. If there are chosen rows only they are written.
    #[must_use]
    pub fn of_answer(
        title: impl Into<String>,
        table: &Table,
        rows: &[Row],
        heading: impl Fn(&'static str) -> String,
    ) -> Self {
        Self::with_rows(title, table, rows.iter(), heading)
    }

    fn with_rows<'a>(
        title: impl Into<String>,
        table: &Table,
        rows: impl Iterator<Item = &'a Row>,
        heading: impl Fn(&'static str) -> String,
    ) -> Self {
        let columns: Vec<_> = table.visible().collect();
        let all = table.picked().len() == 0;
        let found = rows.filter(|row| all || table.is_picked(&row.id));
        let cells = |row: &Row| {
            let own = |(at, _): &(usize, _)| row.cells.get(*at).cloned().unwrap_or_default();
            columns.iter().map(own).collect()
        };
        let rows: Vec<_> = found.map(cells).collect();
        let columns = columns
            .iter()
            .map(|(_, column)| (heading(column.id()), column.kind()));
        Self::new(title, columns, rows)
    }

    /// Hesap tablosunun raporu. Kaydedilmemiş değişiklikler girer, silinecek satırlar girmez;
    /// okunamayan değer yazıldığı gibi verilir.\
    /// The report of a sheet. Unsaved changes are in it and rows to be removed are not; a value
    /// that cannot be read is given as it was typed.
    #[must_use]
    pub fn of_sheet(
        title: impl Into<String>,
        sheet: &Sheet,
        heading: impl Fn(&'static str) -> String,
        locale: &Locale,
    ) -> Self {
        let columns = sheet.columns().iter();
        let columns = columns.map(|column| (heading(column.id()), column.kind().column()));
        let rows = (0..sheet.len()).filter(|row| !sheet.is_removed(*row) && !sheet.is_blank(*row));
        let cells = |row: usize| {
            let cell = |column: usize| match sheet.value((row, column)) {
                Cell::Empty => match sheet.text((row, column), locale) {
                    text if text.is_empty() => Cell::Empty,
                    text => Cell::Text(text),
                },
                value => value.clone(),
            };
            (0..sheet.columns().len()).map(cell).collect()
        };
        Self::new(title, columns, rows.map(cells))
    }

    /// Adı.\
    /// Its name.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Sütun başlıkları ve türleri.\
    /// The column headings and kinds.
    #[must_use]
    pub fn columns(&self) -> &[(String, ColumnKind)] {
        &self.columns
    }

    /// Satırların dilin yazımıyla yazılmış hücreleri.\
    /// The cells of the rows, written in the form of the language.
    pub fn lines(&self, locale: &Locale) -> impl Iterator<Item = Vec<String>> {
        let write = |row: &Vec<Cell>| {
            let cells = row.iter().zip(&self.columns);
            cells
                .map(|(cell, column)| cell.format(column.1, locale))
                .collect()
        };
        self.rows.iter().map(write)
    }

    /// Raporun adından dosya adı. Dosya adında duramayan karakterlerin yerine `-` gelir.\
    /// A file name from the name of the report. `-` comes in place of characters that cannot be in
    /// a file name.
    #[must_use]
    pub fn file_name(&self, extension: &str) -> String {
        let name = cleaned(&self.title, r#"/\:*?"<>|"#);
        let name: String = name
            .trim_matches(['.', ' '])
            .chars()
            .take(LONGEST_NAME)
            .collect();
        let name = match name.trim_end() {
            "" => "export",
            name => name,
        };
        format!("{name}.{extension}")
    }
}

/// Yazılamayan karakterlerin yerine `-` koyar.\
/// Puts `-` in place of the characters that cannot be written.
pub(crate) fn cleaned(text: &str, wrong: &str) -> String {
    let bad = |letter: char| letter.is_control() || wrong.contains(letter);
    let letters = text.trim().chars();
    letters
        .map(|letter| if bad(letter) { '-' } else { letter })
        .collect()
}

#[cfg(test)]
mod tests {
    use turevia_data::{Column, SheetColumn, SheetKind};
    use turevia_locale::Currency;

    use super::*;

    const TR: Locale = Locale::TURKISH;

    /// Neyi: yalnız seçilen veya listede kalan satırların ve görünen sütunların aktarılması. Niçin:
    /// gizlenen sütun dosyaya girerse kullanıcı bilmeden veri paylaşır. Nasıl: gizli sütunlu tablo
    /// önce seçimsiz, sonra tek satır seçiliyken aktarılır.
    /// What: only the rows that are chosen or found and the columns that are shown are exported.
    /// Why: if a hidden column reached the file, the user would share data without knowing. How: a
    /// table with a hidden column is exported without a choice and then with one row chosen.
    #[test]
    fn only_what_is_chosen_or_found_is_exported() {
        let mut table = Table::new([
            Column::text("name"),
            Column::text("note").hidden(),
            Column::money("total", Currency::LIRA),
        ]);
        let row = |id: &str, name: &str, total: i64| {
            Row::new(id, [name.into(), "x".into(), total.into()])
        };
        let rows = [
            row("1", "Çınar", 950),
            row("2", "Ada", 1_200),
            row("3", "Cem", 40),
        ];
        table.press_heading("name", false);
        let report = |table: &Table| {
            let report = Report::of_table("Kayıtlar", table, &rows, str::to_uppercase, &TR);
            (
                report.columns()[1].0.clone(),
                report.lines(&TR).collect::<Vec<_>>(),
            )
        };
        let (heading, lines) = report(&table);
        assert_eq!(heading, "TOTAL");
        assert_eq!(lines[0], ["Ada", "₺12,00"]);
        assert_eq!(lines.len(), 3);
        table.pick("3", false, &["1", "2", "3"]);
        assert_eq!(report(&table).1, [["Cem", "₺0,40"]]);
    }

    /// Neyi: hesap tablosunun ekranda görüneni vermesi. Niçin: silinen satır veya düzeltilmemiş
    /// yazı ekrandakinden farklı çıkmamalıdır. Nasıl: bir satır silinir, ötekine okunamayan bir gün
    /// yapıştırılır.
    /// What: a sheet gives what is on the screen. Why: a removed row or text not yet corrected must
    /// not come out different from the screen. How: one row is removed and a day that cannot be
    /// read is pasted into the other.
    #[test]
    fn a_sheet_gives_what_is_on_the_screen() {
        let columns = [
            SheetColumn::new("name", SheetKind::Text(Default::default())),
            SheetColumn::new("since", SheetKind::Date(Default::default())),
        ];
        let rows = ["1", "2"].map(|id| Row::new(id, [id.into()]));
        let mut sheet = Sheet::new(columns, rows).growing();
        sheet.remove(1, &TR);
        sheet.paste("Çay\tyarın", &TR);
        let report = Report::of_sheet("Fiyatlar", &sheet, str::to_owned, &TR);
        assert_eq!(report.lines(&TR).collect::<Vec<_>>(), [["Çay", "yarın"]]);
    }

    /// Neyi: başlıktan kurulan dosya adı. Niçin: “/” ve “:” gibi işaretler Windows'ta dosyanın
    /// kaydedilmesini engeller. Nasıl: yasak işaretli, yalnız noktalı ve çok uzun başlıklar
    /// denenir.
    /// What: the file name built from a title. Why: signs such as “/” and “:” stop the file from
    /// being saved on Windows. How: titles with forbidden signs, with only dots and with too many
    /// letters are tried.
    #[test]
    fn the_file_name_is_safe() {
        let name =
            |title: &str| Report::new(title, [("", ColumnKind::Text); 0], []).file_name("xlsx");
        assert_eq!(
            name(" Aralık 2026: gelir/gider. "),
            "Aralık 2026- gelir-gider.xlsx"
        );
        assert_eq!(name("..."), "export.xlsx");
        assert_eq!(name(&"ş".repeat(90)).chars().count(), LONGEST_NAME + 5);
    }
}
