//! Hesap tablosunu telefonun ekranına açar. Telefonda bir seferde tek hücre düzenlenir: hücrenin
//! kuralı bir form alanı olur, alan doğruysa hücreye yazılır.
//! Opens the sheet to the phone's screen. On the phone one cell is edited at a time: the rule of the
//! cell becomes a form field, and it is written into the cell if the field is right.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use turevia_data::{Cell, Sheet, SheetColumn, SheetKind, SheetPlace};
use turevia_export::Report;
use turevia_form::{Field, Form, Value};
use turevia_locale::Locale;
use turevia_messages::Messages;

use crate::chart::number;
use crate::table::TableOption;
use crate::{Language, PhoneForm, PhoneReport};

/// Hücre formundaki alanın adı.
/// The name of the field in the form of a cell.
const FIELD: &str = "value";

/// Hesap tablosunun bir hücresi.
/// A cell of the sheet.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SheetCell {
    /// Sütunun sırası; ilki sıfırdır.
    /// The place of the column; the first one is zero.
    pub column: i32,
    /// Sütunun başlığı.
    /// The heading of the column.
    pub heading: String,
    /// Yazılmış değer; boşsa “-”.
    /// The written value; “-” if it is empty.
    pub text: String,
    /// Kaydedilmemiş değişiklikten önceki değeri; değişmediyse yok.
    /// Its value before a change that is not saved; nothing if it did not change.
    pub before: Option<String>,
    /// Hatasının cümlesi.
    /// The sentence of its error.
    pub error: Option<String>,
    /// Açma kapama hücresinde açık mı?
    /// In a switch cell, is it on?
    pub on: Option<bool>,
    /// Değiştirilebilir mi?
    /// Can it be changed?
    pub editable: bool,
}

/// Hesap tablosunun bir kaydı.
/// A record of the sheet.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SheetRecord {
    /// Kaydın sırası; ilki sıfırdır.
    /// The place of the record; the first one is zero.
    pub row: i32,
    /// Hücreleri; ilki kaydın başlığıdır.
    /// Its cells; the first one is the title of the record.
    pub cells: Vec<SheetCell>,
    /// Kaydedilince silinecek mi?
    /// Will it be deleted when saved?
    pub removed: bool,
}

/// Hesap tablosunun ekranda görünen hâli.
/// The sheet as it is seen on the screen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SheetState {
    /// Kayıtlar.
    /// The records.
    pub records: Vec<SheetRecord>,
    /// Sütunların başlıkları.
    /// The headings of the columns.
    pub headings: Vec<String>,
    /// Yeni kaydın yazılmaya başlanacağı hücre; kayıt eklenemiyorsa yok.
    /// The cell where a new record starts to be written; nothing if records cannot be added.
    pub fresh: Option<SheetSpot>,
    /// Kaydedilmemiş satır sayısı.
    /// The number of rows that are not saved.
    pub changed: i32,
    /// Geri alınacak iş var mı?
    /// Is there an action to undo?
    pub can_undo: bool,
}

/// Bir hücrenin yeri.
/// The place of a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct SheetSpot {
    /// Kaydın sırası.
    /// The place of the record.
    pub row: i32,
    /// Sütunun sırası.
    /// The place of the column.
    pub column: i32,
}

/// Kaydet düğmesine basmanın sonucu.
/// The result of pressing the save button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SheetPressed {
    /// Bütün hücreler doğru; değişiklikler kaydedilir.
    /// All cells are right; the changes are saved.
    Ready,
    /// İlk hatalı hücre.
    /// The first cell with an error.
    Wrong {
        /// Hücrenin yeri.
        /// The place of the cell.
        spot: SheetSpot,
    },
    /// Kaydedilecek değişiklik yok.
    /// There is no change to save.
    Nothing,
}

type Heading = Box<dyn Fn(&'static str, &Locale) -> String + Send + Sync>;

/// Telefondaki hesap tablosu. Uygulamanın Rust bölümü kurar, ekran çizer.
/// The sheet on the phone. The Rust part of the app builds it and the screen draws it.
#[derive(uniffi::Object)]
pub struct PhoneSheet {
    inner: Mutex<(Sheet, Locale)>,
    heading: Heading,
}

impl std::fmt::Debug for PhoneSheet {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("PhoneSheet")
            .field("sheet", &self.lock().0)
            .finish_non_exhaustive()
    }
}

impl PhoneSheet {
    /// Tabloyu telefona hazırlar. `heading` sütunun başlığını verilen dilde söyler.
    /// Prepares the sheet for the phone. `heading` tells the heading of a column in the given
    /// language.
    #[must_use]
    pub fn new<Text: Into<String>>(
        sheet: Sheet,
        locale: Locale,
        heading: impl Fn(&'static str, &Locale) -> Text + Send + Sync + 'static,
    ) -> Self {
        Self {
            inner: Mutex::new((sheet, locale)),
            heading: Box::new(move |id, locale| heading(id, locale).into()),
        }
    }

    /// Rust'ta tabloya doğrudan ulaşır; değişiklikler `Sheet::changes` ile alınır, kaydedilince
    /// `Sheet::set_rows` ile yeni kayıtlar verilir.
    /// Reaches the sheet directly in Rust; the changes are taken with `Sheet::changes`, and when they
    /// are saved the new records are given with `Sheet::set_rows`.
    pub fn with<T>(&self, act: impl FnOnce(&mut Sheet) -> T) -> T {
        act(&mut self.lock().0)
    }

    fn lock(&self) -> MutexGuard<'_, (Sheet, Locale)> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Hücrenin kuralını taşıyan alan; açma kapama hücresi düzenlenmez, çevrilir.
/// The field that carries the rule of a cell; a switch cell is not edited but turned over.
fn field(column: &SheetColumn) -> Option<Field> {
    let field = match column.kind() {
        SheetKind::Text(rule) => Field::text_with(FIELD, *rule),
        SheetKind::Number(rule) => Field::number(FIELD, *rule),
        SheetKind::Money(rule) => Field::money(FIELD, *rule),
        SheetKind::Date(rule) => Field::date(FIELD, *rule),
        SheetKind::Time(rule) => Field::time(FIELD, *rule),
        SheetKind::Choice(_) => Field::choice(FIELD),
        _ => return None,
    };
    Some(if column.is_required() {
        field.required()
    } else {
        field
    })
}

fn value(cell: &Cell) -> Option<Value> {
    Some(match cell {
        Cell::Text(text) => Value::Text(text.clone()),
        Cell::Number(number) => Value::Number(*number),
        Cell::Date(date) => Value::Date(*date),
        Cell::Time(time) => Value::Time(*time),
        Cell::Choice(id, _) => Value::Choice(id.clone()),
        _ => return None,
    })
}

fn cell(value: Option<Value>, kind: &SheetKind) -> Cell {
    match (value, kind) {
        (Some(Value::Text(text)), _) => text.into(),
        (Some(Value::Number(number)), _) => number.into(),
        (Some(Value::Date(date)), _) => Cell::Date(date),
        (Some(Value::Time(time)), _) => Cell::Time(time),
        (Some(Value::Choice(id)), SheetKind::Choice(options)) => options
            .iter()
            .find(|(one, _)| *one == id)
            .map_or(Cell::Empty, |(id, label)| Cell::choice(id, label)),
        _ => Cell::Empty,
    }
}

fn spot(row: i32, column: i32) -> SheetPlace {
    let place = |at: i32| at.try_into().unwrap_or(usize::MAX);
    (place(row), place(column))
}

#[uniffi::export]
impl PhoneSheet {
    /// Tablonun ekranda görünen hâli.
    /// The sheet as it is seen on the screen.
    pub fn state(&self) -> SheetState {
        let (sheet, locale) = &*self.lock();
        let cell = |place: SheetPlace, column: &SheetColumn| {
            let text = sheet.text(place, locale);
            let error = sheet.error(place);
            SheetCell {
                column: number(place.1),
                heading: (self.heading)(column.id(), locale),
                text: if text.is_empty() {
                    "-".to_owned()
                } else {
                    text
                },
                before: sheet.before(place, locale),
                error: error.map(|error| {
                    let text = Messages::of(locale).text(&error, locale);
                    text.unwrap_or_else(|| error.code.id().to_owned())
                }),
                on: (*column.kind() == SheetKind::Switch).then(|| *sheet.value(place) == Cell::On),
                editable: sheet.can_edit(place),
            }
        };
        let rows = (0..sheet.len()).filter(|row| !sheet.is_blank(*row));
        let record = |row: usize| {
            let cells = sheet.columns().iter().enumerate();
            SheetRecord {
                row: number(row),
                cells: cells.map(|(at, column)| cell((row, at), column)).collect(),
                removed: sheet.is_removed(row),
            }
        };
        let fresh = sheet.len().checked_sub(1);
        let fresh = fresh.filter(|row| sheet.is_blank(*row));
        let writable = |row: &usize| {
            let columns = sheet.columns().iter();
            columns.enumerate().position(|(at, column)| {
                sheet.can_edit((*row, at)) && *column.kind() != SheetKind::Switch
            })
        };
        let headings = sheet.columns().iter();
        SheetState {
            headings: headings
                .map(|column| (self.heading)(column.id(), locale))
                .collect(),
            records: rows.map(record).collect(),
            fresh: fresh.and_then(|row| {
                let (row, column) = (number(row), number(writable(&row)?));
                Some(SheetSpot { row, column })
            }),
            changed: number(sheet.changes().count()),
            can_undo: sheet.can_undo(),
        }
    }

    /// Hücrenin düzenlendiği form; tek alanının adı `value` olur.
    /// The form a cell is edited in; its only field is named `value`.
    pub fn form(&self, row: i32, column: i32) -> Arc<PhoneForm> {
        let (sheet, locale) = &*self.lock();
        let place = spot(row, column);
        let mut form = Form::new(*locale, sheet.columns().get(place.1).and_then(field));
        if form.fields().next().is_some()
            && let Some(value) = value(sheet.value(place))
        {
            form.set(FIELD, value);
        }
        Arc::new(PhoneForm::new(form))
    }

    /// Seçenek sütununun seçenekleri.
    /// The options of a choice column.
    pub fn options(&self, column: i32) -> Vec<TableOption> {
        let (sheet, _) = &*self.lock();
        match sheet
            .columns()
            .get(spot(0, column).1)
            .map(SheetColumn::kind)
        {
            Some(SheetKind::Choice(options)) => options.iter().map(TableOption::from).collect(),
            _ => Vec::new(),
        }
    }

    /// Formdaki değeri hücreye yazar.
    /// Writes the value in the form into the cell.
    pub fn put(&self, row: i32, column: i32, form: &PhoneForm) {
        let (sheet, locale) = &mut *self.lock();
        let place = spot(row, column);
        let Some(kind) = sheet.columns().get(place.1).map(SheetColumn::kind) else {
            return;
        };
        let value = cell(form.with(|form| form.value(FIELD)), kind);
        sheet.select(place, locale);
        sheet.put(value);
    }

    /// Açma kapama hücresini çevirir.
    /// Turns a switch cell over.
    pub fn turn(&self, row: i32, column: i32) {
        let (sheet, locale) = &mut *self.lock();
        sheet.select(spot(row, column), locale);
        sheet.turn();
    }

    /// Kaydı siler; silinmiş kaydı geri getirir. Yeni kayıt hemen gider.
    /// Deletes the record, or brings a deleted one back. A new record goes at once.
    pub fn remove(&self, row: i32) {
        let (sheet, locale) = &mut *self.lock();
        sheet.remove(spot(row, 0).0, locale);
    }

    /// Son işi geri alır.
    /// Undoes the last action.
    pub fn undo(&self) {
        self.with(Sheet::undo);
    }

    /// Kaydedilmemiş bütün değişiklikleri bırakır.
    /// Lets go of all changes that are not saved.
    pub fn discard(&self) {
        self.with(Sheet::discard);
    }

    /// Kaydet düğmesine basıldı.
    /// The save button was pressed.
    pub fn press_save(&self) -> SheetPressed {
        self.with(|sheet| match sheet.first_error() {
            Some((row, column)) => SheetPressed::Wrong {
                spot: SheetSpot {
                    row: number(row),
                    column: number(column),
                },
            },
            None if sheet.changes().count() == 0 => SheetPressed::Nothing,
            None => SheetPressed::Ready,
        })
    }

    /// Tablonun Excel dosyası ve yazdırılacak sayfası.
    /// The Excel file and the page to print of the sheet.
    pub fn report(&self, title: String) -> PhoneReport {
        let (sheet, locale) = &*self.lock();
        let heading = |id| (self.heading)(id, locale);
        PhoneReport::new(&Report::of_sheet(title, sheet, heading, locale), locale)
    }

    /// Yazıları ve değerlerin yazımını verilen dile çevirir.
    /// Turns the texts and the way values are written into the given language.
    pub fn change_language(&self, language: &Language) {
        self.lock().1 = language.locale();
    }
}

#[cfg(test)]
mod tests {
    use turevia_data::Row;
    use turevia_locale::Currency;
    use turevia_validation::{MoneyRule, TextRule};

    use super::*;

    fn prices() -> PhoneSheet {
        let options = vec![("box".to_owned(), "Kutu".to_owned())];
        let columns = [
            SheetColumn::new("name", SheetKind::Text(TextRule::new())).required(),
            SheetColumn::new("price", SheetKind::Money(MoneyRule::new(Currency::LIRA))).required(),
            SheetColumn::new("unit", SheetKind::Choice(options)),
            SheetColumn::new("sold", SheetKind::Switch),
        ];
        let tea = Row::new("tea", ["Çay".into(), 4_250.into(), Cell::Empty, Cell::On]);
        let sheet = Sheet::new(columns, [tea]).growing();
        PhoneSheet::new(sheet, Locale::TURKISH, |id, _| id)
    }

    fn write(sheet: &PhoneSheet, row: i32, column: i32, act: impl FnOnce(&mut Form)) {
        let form = sheet.form(row, column);
        form.with(act);
        sheet.put(row, column, &form);
    }

    /// Neyi: hücrenin formda düzenlenip geri yazılması ve önceki değerinin görünmesi. Niçin: değer
    /// yazıyla taşınırsa tutar ve seçenek türünü yitirir. Nasıl: tutar ve seçenek değiştirilir,
    /// anahtar çevrilir, sonra bir iş geri alınır.
    /// What: a cell is edited in a form and written back, and its value before is seen. Why: if the
    /// value were carried as text, an amount and an option would lose their kind. How: the amount and
    /// the option are changed, the switch is turned over and then one action is undone.
    #[test]
    fn a_cell_is_edited_with_its_own_rule() {
        let sheet = prices();
        write(&sheet, 0, 1, |form| form.write(FIELD, "1250,5"));
        write(&sheet, 0, 2, |form| form.choose(FIELD, Some("box")));
        sheet.turn(0, 3);
        let state = sheet.state();
        let cells = &state.records[0].cells;
        assert_eq!(cells[1].text, "₺1.250,50");
        assert_eq!(cells[1].before.as_deref(), Some("₺42,50"));
        assert_eq!((cells[2].text.as_str(), cells[3].on), ("Kutu", Some(false)));
        assert_eq!((state.changed, state.can_undo), (1, true));
        sheet.undo();
        assert_eq!(sheet.state().records[0].cells[3].on, Some(true));
        let changes = sheet.with(|sheet| sheet.changes());
        assert_eq!(changes.changed[0].1[0], ("price", Cell::Number(125_050)));
    }

    /// Neyi: yeni kaydın boş kalan zorunlu hücresinin kaydı durdurması. Niçin: telefonda hücreler tek
    /// tek doldurulur; eksik kayıt sunucuya gitmemeli ve eksik olan yer gösterilmelidir. Nasıl: yeni
    /// kaydın yalnız adı yazılır ve kaydete basılır, sonra tutar tamamlanır.
    /// What: an empty required cell of a new record stops saving. Why: on a phone the cells are filled
    /// one by one; an incomplete record must not go to the server and the missing place must be
    /// shown. How: only the name of a new record is written and save is pressed, then the amount is
    /// completed.
    #[test]
    fn an_incomplete_new_record_is_not_saved() {
        let sheet = prices();
        assert_eq!(sheet.press_save(), SheetPressed::Nothing);
        let fresh = sheet.state().fresh.expect("yeni kayıt eklenebilir");
        let SheetSpot { row: fresh, column } = fresh;
        write(&sheet, fresh, column, |form| form.write(FIELD, "Tepsi"));
        let spot = SheetSpot { row: 1, column: 1 };
        assert_eq!(sheet.press_save(), SheetPressed::Wrong { spot });
        assert!(sheet.state().records[1].cells[1].error.is_some());
        write(&sheet, fresh, 1, |form| form.write(FIELD, "319"));
        assert_eq!(sheet.press_save(), SheetPressed::Ready);
        sheet.remove(0);
        assert!(sheet.state().records[0].removed);
        let changes = sheet.with(|sheet| sheet.changes());
        assert_eq!((changes.added.len(), changes.removed.len()), (1, 1));
    }
}
