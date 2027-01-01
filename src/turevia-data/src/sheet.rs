use std::ops::RangeInclusive;
use std::sync::Arc;

use turevia_locale::{Locale, search::find};
use turevia_validation::{
    Code, DateRule, Error, Input, MoneyRule, NumberRule, Rule, TextRule, TimeRule,
};

use crate::clip::{clip, quote};
use crate::{Cell, ColumnKind, Row};

/// Tek seferde yapıştırılan en çok satır. Yanlışlıkla kopyalanan büyük bir tablo listeyi
/// doldurmaz.\
/// The most rows pasted at once. A large table copied by mistake does not fill the list.
const MOST_PASTED: usize = 1_000;

/// Geri alınabilen iş sayısı.\
/// The number of actions that can be undone.
const MOST_UNDONE: usize = 50;

/// Hesap tablosunun bir sütununa ne yazılabileceği.\
/// What can be written into a column of the sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SheetKind {
    /// Yazı.\
    /// Text.
    Text(TextRule),
    /// Sayı.\
    /// Number.
    Number(NumberRule),
    /// Tutar.\
    /// Amount of money.
    Money(MoneyRule),
    /// Tarih.\
    /// Date.
    Date(DateRule),
    /// Saat.\
    /// Time.
    Time(TimeRule),
    /// Açık veya kapalı.\
    /// On or off.
    Switch,
    /// Listeden seçim: seçeneklerin kısa adları ve yazıları.\
    /// A choice from a list: the short names and the texts of the options.
    Choice(Vec<(String, String)>),
}

/// Türü yazılan sütunlarda kuralı verir, ötekilerde `$other` olur.\
/// Gives the rule in the columns that are typed into; it is `$other` in the others.
macro_rules! with_rule {
    ($kind:expr, $rule:ident => $use:expr, $other:expr) => {
        match $kind {
            SheetKind::Text($rule) => $use,
            SheetKind::Number($rule) => $use,
            SheetKind::Money($rule) => $use,
            SheetKind::Date($rule) => $use,
            SheetKind::Time($rule) => $use,
            SheetKind::Switch | SheetKind::Choice(_) => $other,
        }
    };
}

impl SheetKind {
    fn read(&self, locale: &Locale, text: &str) -> Result<Cell, Error> {
        with_rule!(self, rule => rule.read(locale, text).map(Cell::from), Ok(Cell::Empty))
    }

    /// Yapıştırılan yazı. Seçeneklerde bulunmayan yazı `None` verir.\
    /// A pasted text. A text that is not among the options gives `None`.
    fn paste(&self, locale: &Locale, text: &str) -> Option<Slot> {
        let own = text.trim();
        let value = match self {
            _ if own.is_empty() => Cell::Empty,
            Self::Switch if own == "1" || own.eq_ignore_ascii_case("true") => Cell::On,
            Self::Switch if own == "0" || own.eq_ignore_ascii_case("false") => Cell::Empty,
            Self::Switch => return None,
            Self::Choice(options) => {
                // Önce aynı yazı, yoksa büyük küçük harfi farklı olan.
                // First the same text, otherwise the one with different case.
                let same = |(id, label): &&(String, String)| label == own || id == own;
                let near =
                    |(_, label): &&(String, String)| find(label, own) == Some(0..label.len());
                let found = options.iter().find(same);
                let (id, label) = found.or_else(|| options.iter().find(near))?;
                Cell::choice(id, label)
            }
            _ => return Some(Slot::read(self, locale, text)),
        };
        Some(value.into())
    }

    /// Aynı değerlerin tablodaki türü.\
    /// The kind of the same values in a table.
    #[must_use]
    pub const fn column(&self) -> ColumnKind {
        match self {
            Self::Text(_) => ColumnKind::Text,
            Self::Number(rule) => ColumnKind::Number(rule.decimals()),
            Self::Money(rule) => ColumnKind::Money(rule.currency()),
            Self::Date(_) => ColumnKind::Date,
            Self::Time(_) => ColumnKind::Time,
            Self::Switch => ColumnKind::Switch,
            Self::Choice(_) => ColumnKind::Choice,
        }
    }
}

/// Hesap tablosunun bir sütunu.\
/// A column of the sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetColumn {
    id: &'static str,
    kind: SheetKind,
    required: bool,
    locked: bool,
}

impl SheetColumn {
    /// Boş bırakılabilen, düzenlenen sütun.\
    /// A column that can be left empty and can be edited.
    #[must_use]
    pub const fn new(id: &'static str, kind: SheetKind) -> Self {
        Self {
            id,
            kind,
            required: false,
            locked: false,
        }
    }

    /// Boş bırakılamaz.\
    /// It cannot be left empty.
    #[must_use]
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Yalnız okunur; yeni satırda da yazılmaz.\
    /// It can only be read; it is not written in a new row either.
    #[must_use]
    pub fn locked(mut self) -> Self {
        self.locked = true;
        self
    }

    /// Tek adı.\
    /// Its unique name.
    #[must_use]
    pub const fn id(&self) -> &'static str {
        self.id
    }

    /// Ne yazılabileceği.\
    /// What can be written.
    #[must_use]
    pub const fn kind(&self) -> &SheetKind {
        &self.kind
    }

    /// Boş bırakılınca hata mı verir?\
    /// Is it an error if it is left empty?
    #[must_use]
    pub const fn is_required(&self) -> bool {
        self.required
    }
}

/// Hücrenin değeri; okunamadıysa yazısı ve nedeni.\
/// The value of a cell; if it could not be read, its text and the reason.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Slot {
    value: Cell,
    wrong: Option<(String, Error)>,
}

impl From<Cell> for Slot {
    fn from(value: Cell) -> Self {
        Self { value, wrong: None }
    }
}

impl Slot {
    fn read(kind: &SheetKind, locale: &Locale, text: &str) -> Self {
        match kind.read(locale, text) {
            Ok(value) => value.into(),
            Err(error) => Self {
                value: Cell::Empty,
                wrong: Some((text.to_owned(), error)),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Line {
    // Yeni satırda boştur.
    // It is empty in a new row.
    id: Option<String>,
    saved: Vec<Slot>,
    slots: Vec<Slot>,
    removed: bool,
}

/// Bir hücrenin yeri: satırı ve sütunu, sıfırdan başlar.\
/// The place of a cell: its row and column, starting from zero.
pub type SheetPlace = (usize, usize);

/// Hesap tablosunda basılan tuş. Sağdan sola dilde sağ ok `Back`, sol ok `Forward` olur.\
/// The key pressed in the sheet. In a right-to-left language the right arrow is `Back` and the left
/// arrow is `Forward`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetKey {
    /// Üst satır.\
    /// The row above.
    Up,
    /// Alt satır.\
    /// The row below.
    Down,
    /// Önceki sütun.\
    /// The previous column.
    Back,
    /// Sonraki sütun.\
    /// The next column.
    Forward,
    /// Satırın ilk hücresi.\
    /// The first cell of the row.
    First,
    /// Satırın son hücresi.\
    /// The last cell of the row.
    Last,
    /// Okuma sırasındaki sonraki hücre.\
    /// The next cell in reading order.
    Next,
    /// Okuma sırasındaki önceki hücre.\
    /// The previous cell in reading order.
    Previous,
}

/// Kaydedilecekler. Uygulama hepsini tek seferde kaydeder.\
/// What is to be saved. The app saves all of it at once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SheetChanges {
    /// Yeni satırların değerleri, sütun sırasıyla.\
    /// The values of the new rows, in the order of the columns.
    pub added: Vec<Vec<Cell>>,
    /// Değişen satırların tek adları; değişen sütunların adları ve yeni değerleri.\
    /// The unique names of the changed rows; the names and the new values of the changed columns.
    pub changed: Vec<(String, Vec<(&'static str, Cell)>)>,
    /// Silinen satırların tek adları.\
    /// The unique names of the removed rows.
    pub removed: Vec<String>,
}

impl SheetChanges {
    /// Eklenen, değişen ve silinen satırların sayısı.\
    /// The number of added, changed and removed rows.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.added.len() + self.changed.len() + self.removed.len()
    }
}

/// Hücreleri yerinde düzenlenen, değişiklikleri topluca kaydedilen tablo.\
/// A table whose cells are edited in place and whose changes are saved together.
///
/// Okunamayan bir yazı silinmez; hücrede kalır, [`error`](Self::error) nedenini verir ve
/// kullanıcı düzeltene kadar kaydedilmez. Her iş [`undo`](Self::undo) ile geri alınabilir.\
/// Text that cannot be read is not deleted; it stays in the cell, [`error`](Self::error) gives the
/// reason and it is not saved until the user corrects it. Every action can be taken back with
/// [`undo`](Self::undo).
///
/// ```
/// use turevia_data::{Cell, Row, Sheet, SheetColumn, SheetKind};
/// use turevia_locale::Locale;
/// use turevia_validation::{Input, NumberRule};
///
/// let columns = [SheetColumn::new("price", SheetKind::Number(NumberRule::new(2)))];
/// let mut sheet = Sheet::new(columns, [Row::new("1", [Cell::from(1_000)])]);
/// let locale = Locale::TURKISH;
///
/// sheet.start(None, &locale);
/// sheet.input(Input::at_end("12,50"), &locale);
/// sheet.close(&locale);
/// assert_eq!(*sheet.value((0, 0)), Cell::Number(1_250));
/// assert_eq!(sheet.changes().count(), 1);
///
/// sheet.undo();
/// assert_eq!(sheet.changes().count(), 0);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    columns: Vec<SheetColumn>,
    lines: Vec<Arc<Line>>,
    grows: bool,
    place: SheetPlace,
    // Çoklu seçimin yerinde duran köşesi.
    // The corner of a multiple selection that stays in place.
    anchor: Option<SheetPlace>,
    open: Option<Input>,
    past: Vec<Vec<Arc<Line>>>,
}

impl Sheet {
    /// Sütunları ve kayıtları verilen tablo.\
    /// A sheet with the given columns and records.
    #[must_use]
    pub fn new(
        columns: impl IntoIterator<Item = SheetColumn>,
        rows: impl IntoIterator<Item = Row>,
    ) -> Self {
        let mut sheet = Self {
            columns: columns.into_iter().collect(),
            lines: Vec::new(),
            grows: false,
            place: (0, 0),
            anchor: None,
            open: None,
            past: Vec::new(),
        };
        sheet.set_rows(rows);
        sheet
    }

    /// Sonunda, yazılınca yeni kayıt olan boş bir satır durur.\
    /// An empty row stands at the end and becomes a new record when it is written into.
    #[must_use]
    pub const fn growing(mut self) -> Self {
        self.grows = true;
        self
    }

    /// Kayıtları yeniler. Kaydedildikten sonra çağrılır; değişiklikler ve geri alınacaklar
    /// silinir.\
    /// Renews the records. It is called after saving; the changes and what could be undone are
    /// cleared.
    pub fn set_rows(&mut self, rows: impl IntoIterator<Item = Row>) {
        let line = |row: Row| {
            let mut slots: Vec<Slot> = row.cells.into_iter().map(Slot::from).collect();
            slots.resize(self.columns.len(), Slot::default());
            Arc::new(Line {
                id: Some(row.id),
                saved: slots.clone(),
                slots,
                removed: false,
            })
        };
        self.lines = rows.into_iter().map(line).collect();
        self.open = None;
        self.past.clear();
        self.settle();
    }

    /// Sütunlar.\
    /// The columns.
    #[must_use]
    pub fn columns(&self) -> &[SheetColumn] {
        &self.columns
    }

    /// Sondaki boş satırla birlikte satır sayısı.\
    /// The number of rows, together with the empty row at the end.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lines.len() + usize::from(self.grows)
    }

    /// Hiç satır yok mu?\
    /// Is there no row?
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    // Okuma.
    // Reading.

    fn slot(&self, (row, column): SheetPlace) -> Option<&Slot> {
        self.lines.get(row)?.slots.get(column)
    }

    /// Hücrenin değeri. Okunamayan yazıda ve sondaki boş satırda boştur.\
    /// The value of a cell. It is empty for a text that cannot be read and in the empty row at the
    /// end.
    #[must_use]
    pub fn value(&self, place: SheetPlace) -> &Cell {
        self.slot(place).map_or(&Cell::Empty, |slot| &slot.value)
    }

    /// Hücrenin görünen yazısı.\
    /// The text of a cell as it is seen.
    #[must_use]
    pub fn text(&self, place: SheetPlace, locale: &Locale) -> String {
        self.slot(place)
            .map_or_else(String::new, |slot| self.write(slot, place.1, locale))
    }

    fn write(&self, slot: &Slot, column: usize, locale: &Locale) -> String {
        match &slot.wrong {
            Some((text, _)) => text.clone(),
            None => slot
                .value
                .format(self.columns[column].kind.column(), locale),
        }
    }

    /// Hücrenin kaydedilmiş yazısı; değişmediyse `None`.\
    /// The saved text of a cell; `None` if it has not changed.
    #[must_use]
    pub fn before(&self, (row, column): SheetPlace, locale: &Locale) -> Option<String> {
        let line = self.lines.get(row).filter(|line| line.id.is_some())?;
        let (now, saved) = (line.slots.get(column)?, line.saved.get(column)?);
        (now != saved).then(|| self.write(saved, column, locale))
    }

    /// Hücrenin hatası.\
    /// The error of a cell.
    #[must_use]
    pub fn error(&self, (row, column): SheetPlace) -> Option<Error> {
        let line = self.lines.get(row).filter(|line| !line.removed)?;
        let slot = line.slots.get(column)?;
        let own = &self.columns[column];
        let missing =
            own.required && !own.locked && own.kind != SheetKind::Switch && slot.value.is_blank();
        let wrong = slot.wrong.as_ref().map(|(_, error)| *error);
        wrong.or_else(|| missing.then(|| Error::new(Code::Required)))
    }

    /// Okuma sırasındaki ilk hatalı hücre.\
    /// The first cell with an error, in reading order.
    #[must_use]
    pub fn first_error(&self) -> Option<SheetPlace> {
        let places = (0..self.lines.len())
            .flat_map(|row| (0..self.columns.len()).map(move |column| (row, column)));
        places
            .into_iter()
            .find(|place| self.error(*place).is_some())
    }

    /// Satır henüz kaydedilmemiş mi?\
    /// Has the row not been saved yet?
    #[must_use]
    pub fn is_new(&self, row: usize) -> bool {
        self.lines.get(row).is_some_and(|line| line.id.is_none())
    }

    /// Satır, sonda duran boş satır mı?\
    /// Is the row the empty one at the end?
    #[must_use]
    pub fn is_blank(&self, row: usize) -> bool {
        self.grows && row == self.lines.len()
    }

    /// Satır kaydedince silinecek mi?\
    /// Will the row be removed on saving?
    #[must_use]
    pub fn is_removed(&self, row: usize) -> bool {
        self.lines.get(row).is_some_and(|line| line.removed)
    }

    /// Hücre değiştirilebilir mi?\
    /// Can the cell be changed?
    #[must_use]
    pub fn can_edit(&self, (row, column): SheetPlace) -> bool {
        let locked = |own: &SheetColumn| own.locked;
        row < self.len() && !self.is_removed(row) && !self.columns.get(column).is_none_or(locked)
    }

    /// Kaydedilecekler. Hatalı hücre varken kaydetmek yerine [`Sheet::first_error`] gösterilir.\
    /// What is to be saved. While a cell has an error, [`Sheet::first_error`] is shown instead of
    /// saving.
    #[must_use]
    pub fn changes(&self) -> SheetChanges {
        let mut changes = SheetChanges::default();
        for line in &self.lines {
            let Some(id) = &line.id else {
                let cells = line.slots.iter().map(|slot| slot.value.clone());
                changes.added.push(cells.collect());
                continue;
            };
            if line.removed {
                changes.removed.push(id.clone());
                continue;
            }
            let pairs = line.slots.iter().zip(&line.saved).zip(&self.columns);
            let cells: Vec<_> = pairs
                .filter(|((now, saved), _)| now != saved)
                .map(|((now, _), column)| (column.id, now.value.clone()))
                .collect();
            if !cells.is_empty() {
                changes.changed.push((id.clone(), cells));
            }
        }
        changes
    }

    // Seçim.
    // Selection.

    /// Üzerinde durulan hücre.\
    /// The current cell.
    #[must_use]
    pub const fn place(&self) -> SheetPlace {
        self.place
    }

    /// Seçili satırlar ve sütunlar.\
    /// The chosen rows and columns.
    #[must_use]
    pub fn block(&self) -> (RangeInclusive<usize>, RangeInclusive<usize>) {
        let (row, column) = self.place;
        let (other_row, other_column) = self.anchor.unwrap_or(self.place);
        let range = |one: usize, other: usize| one.min(other)..=one.max(other);
        (range(row, other_row), range(column, other_column))
    }

    /// Hücre seçili mi?\
    /// Is the cell chosen?
    #[must_use]
    pub fn is_chosen(&self, (row, column): SheetPlace) -> bool {
        let (rows, columns) = self.block();
        rows.contains(&row) && columns.contains(&column)
    }

    /// Hücreye geçer; açık hücre kapanır ve yazılan okunur.\
    /// Goes to a cell; the open cell closes and what was typed is read.
    pub fn select(&mut self, place: SheetPlace, locale: &Locale) {
        self.close(locale);
        self.anchor = None;
        self.place = place;
        self.settle();
    }

    /// Seçimi verilen hücreye kadar büyütür.\
    /// Extends the selection to the given cell.
    pub fn extend(&mut self, place: SheetPlace, locale: &Locale) {
        self.close(locale);
        self.anchor = self.anchor.or(Some(self.place));
        self.place = place;
        self.settle();
    }

    /// Bütün kayıtları seçer; sondaki boş satır dışarıda kalır.\
    /// Chooses all records; the empty row at the end stays out.
    pub fn select_all(&mut self, locale: &Locale) {
        self.close(locale);
        self.anchor = Some((0, 0));
        self.place = (
            self.lines.len().saturating_sub(1),
            self.columns.len().saturating_sub(1),
        );
    }

    /// Tuşla gezer; `extend` seçimi büyütür. Açık hücre kapanır ve yazılan okunur.\
    /// Walks with a key; `extend` grows the selection. The open cell closes and what was typed is
    /// read.
    pub fn press(&mut self, key: SheetKey, extend: bool, locale: &Locale) {
        self.close(locale);
        let (row, column) = self.place;
        let edge = self.columns.len().saturating_sub(1);
        let next = match key {
            SheetKey::Up => (row.saturating_sub(1), column),
            SheetKey::Down => (row + 1, column),
            SheetKey::Back => (row, column.saturating_sub(1)),
            SheetKey::Forward => (row, column + 1),
            SheetKey::First => (row, 0),
            SheetKey::Last => (row, edge),
            SheetKey::Next if column == edge && row + 1 < self.len() => (row + 1, 0),
            SheetKey::Next => (row, column + 1),
            SheetKey::Previous if column == 0 && row > 0 => (row - 1, edge),
            SheetKey::Previous => (row, column.saturating_sub(1)),
        };
        if extend {
            self.extend(next, locale);
        } else {
            self.select(next, locale);
        }
    }

    fn settle(&mut self) {
        let last = (
            self.len().saturating_sub(1),
            self.columns.len().saturating_sub(1),
        );
        let fit = |place: SheetPlace| (place.0.min(last.0), place.1.min(last.1));
        let (place, anchor) = (fit(self.place), self.anchor.map(fit));
        (self.place, self.anchor) = (place, anchor);
    }

    // Düzenleme.
    // Editing.

    /// Açık hücrenin kutusu.\
    /// The box of the open cell.
    #[must_use]
    pub const fn open(&self) -> Option<&Input> {
        self.open.as_ref()
    }

    /// Üzerinde durulan hücreyi açar. `typed` verilirse eski değerin yerine geçer. Açma kapama
    /// hücresi açılmaz, çevrilir.\
    /// Opens the current cell. If `typed` is given, it replaces the old value. A switch cell is not
    /// opened, it is turned.
    pub fn start(&mut self, typed: Option<&str>, locale: &Locale) {
        if !self.can_edit(self.place) || self.open.is_some() {
            return;
        }
        self.anchor = None;
        let kind = &self.columns[self.place.1].kind;
        self.open = match (kind, typed) {
            (SheetKind::Switch, _) => {
                self.turn();
                return;
            }
            // Listede aranacak harf.
            // The letter to search for in the list.
            (SheetKind::Choice(_), typed) => Some(Input::at_end(typed.unwrap_or_default())),
            (_, Some(typed)) => {
                let typed = Input::at_end(typed);
                let before = Input::default();
                let input = with_rule!(kind, rule => rule.edit(locale, &before, typed), before);
                Some(input).filter(|input| !input.text.is_empty())
            }
            (_, None) => {
                let text = self.text(self.place, locale);
                let text =
                    with_rule!(kind, rule => rule.focus(locale, &rule.tidy(locale, &text)), text);
                Some(Input::at_end(text))
            }
        };
    }

    /// Açık kutunun yeni durumu.\
    /// The new state of the open box.
    pub fn input(&mut self, input: Input, locale: &Locale) {
        if let Some(before) = &self.open {
            let kind = &self.columns[self.place.1].kind;
            self.open = Some(with_rule!(kind, rule => rule.edit(locale, before, input), input));
        }
    }

    /// Açık hücreyi kapatır ve yazılanı okur.\
    /// Closes the open cell and reads what was typed.
    pub fn close(&mut self, locale: &Locale) {
        let Some(input) = self.open.take() else {
            return;
        };
        let kind = &self.columns[self.place.1].kind;
        if !matches!(kind, SheetKind::Choice(_)) {
            let slot = Slot::read(kind, locale, &input.text);
            self.change([(self.place, slot)]);
        }
    }

    /// Açık hücreyi eski değeriyle kapatır.\
    /// Closes the open cell with its old value.
    pub fn cancel(&mut self) {
        self.open = None;
    }

    /// Üzerinde durulan hücreye takvimden veya listeden seçilen değeri yazar.\
    /// Writes the value chosen from the calendar or the list into the current cell.
    pub fn put(&mut self, value: Cell) {
        self.open = None;
        if self.can_edit(self.place) {
            self.change([(self.place, value.into())]);
        }
    }

    /// Üzerinde durulan açma kapama hücresini çevirir.\
    /// Turns the current switch cell.
    pub fn turn(&mut self) {
        if self.columns[self.place.1].kind == SheetKind::Switch {
            let on = *self.value(self.place) == Cell::On;
            self.put(if on { Cell::Empty } else { Cell::On });
        }
    }

    /// Seçili hücreleri boşaltır.\
    /// Empties the chosen cells.
    pub fn clear(&mut self) {
        let (rows, columns) = self.block();
        let places = rows.flat_map(|row| columns.clone().map(move |column| (row, column)));
        let places = places.filter(|place| place.0 < self.lines.len() && self.can_edit(*place));
        let changes: Vec<_> = places.map(|place| (place, Slot::default())).collect();
        self.change(changes);
    }

    /// Panodaki hücreleri seçimin başından yapıştırır. Okunamayan değer hatasıyla kalır; okunur
    /// hücre ve listede bulunmayan seçenek değişmez. Yerleşmeyen hücrelerin sayısını döndürür.\
    /// Pastes the cells of the clipboard from the start of the selection. A value that cannot be
    /// read stays with its error; a locked cell and an option that is not in the list do not change
    /// it. Returns the number of cells that did not find a place.
    pub fn paste(&mut self, text: &str, locale: &Locale) -> usize {
        self.close(locale);
        let (rows, columns) = self.block();
        let (top, start) = (*rows.start(), *columns.start());
        let mut skipped = 0;
        let mut changes = Vec::new();
        for (at, cells) in clip(text).into_iter().enumerate() {
            for (across, cell) in cells.iter().enumerate() {
                let place = (top + at, start + across);
                // Yeni satırlar yapıştırılanlarla birlikte açılır.
                // New rows open together with what is pasted.
                let fits = place.0 < self.lines.len() || self.grows;
                let editable = fits && self.can_edit((place.0.min(self.lines.len()), place.1));
                let kind = self.columns.get(place.1).map(|column| &column.kind);
                let slot = kind.and_then(|kind| kind.paste(locale, cell));
                match slot {
                    Some(slot) if editable && at < MOST_PASTED => changes.push((place, slot)),
                    _ => skipped += 1,
                }
            }
        }
        if let (Some(((row, _), _)), Some(((_, column), _))) = (
            changes.last(),
            changes.iter().max_by_key(|change| change.0.1),
        ) {
            self.anchor = Some((top, start));
            self.place = (*row, *column);
        }
        self.change(changes);
        skipped
    }

    /// Seçili hücreler, hesap tablolarının okuduğu yazı olarak. Kopyalanacak yazı yoksa `None`.\
    /// The chosen cells as the text spreadsheets read. `None` if there is nothing to copy.
    #[must_use]
    pub fn copy(&self, locale: &Locale) -> Option<String> {
        let (rows, columns) = self.block();
        let rows = rows.filter(|row| !self.is_blank(*row)).map(|row| {
            let cell = |column| quote(&self.text((row, column), locale));
            columns.clone().map(cell).collect::<Vec<_>>().join("\t")
        });
        let text = rows.collect::<Vec<_>>().join("\n");
        Some(text).filter(|text| !text.trim().is_empty())
    }

    /// Satırı silinecek diye işaretler, işaretliyse geri alır. Yeni satır hemen gider.\
    /// Marks a row to be removed, or takes the mark back. A new row goes at once.
    pub fn remove(&mut self, row: usize, locale: &Locale) {
        self.close(locale);
        if row >= self.lines.len() {
            return;
        }
        self.keep_past();
        if self.is_new(row) {
            self.lines.remove(row);
        } else {
            let line = Arc::make_mut(&mut self.lines[row]);
            line.removed = !line.removed;
        }
        self.settle();
    }

    /// Kaydedilmemiş her şeyi bırakır; bu da geri alınabilir.\
    /// Drops everything that has not been saved; this can be undone too.
    pub fn discard(&mut self) {
        self.open = None;
        if self.changes().count() == 0 {
            return;
        }
        self.keep_past();
        self.lines.retain(|line| line.id.is_some());
        for line in &mut self.lines {
            if line.removed || line.slots != line.saved {
                let line = Arc::make_mut(line);
                line.removed = false;
                line.slots.clone_from(&line.saved);
            }
        }
        self.settle();
    }

    /// Geri alınacak iş var mı?\
    /// Is there an action to undo?
    #[must_use]
    pub const fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    /// Son işi geri alır.\
    /// Undoes the last action.
    pub fn undo(&mut self) {
        self.open = None;
        if let Some(lines) = self.past.pop() {
            self.lines = lines;
            self.settle();
        }
    }

    fn keep_past(&mut self) {
        if self.past.len() == MOST_UNDONE {
            self.past.remove(0);
        }
        self.past.push(self.lines.clone());
    }

    /// Hücreleri tek iş olarak değiştirir. Hiçbir şey yazılmayan yeni satır kalmaz.\
    /// Changes the cells as one action. A new row with nothing written in it does not stay.
    fn change(&mut self, changes: impl IntoIterator<Item = (SheetPlace, Slot)>) {
        let before = self.lines.clone();
        let empty = vec![Slot::default(); self.columns.len()];
        for ((row, column), slot) in changes {
            while self.lines.len() <= row {
                self.lines.push(Arc::new(Line {
                    id: None,
                    saved: empty.clone(),
                    slots: empty.clone(),
                    removed: false,
                }));
            }
            if self.lines[row].slots[column] != slot {
                Arc::make_mut(&mut self.lines[row]).slots[column] = slot;
            }
        }
        self.lines
            .retain(|line| line.id.is_some() || line.slots != empty);
        if self.lines != before {
            let now = std::mem::replace(&mut self.lines, before);
            self.keep_past();
            self.lines = now;
        }
        self.settle();
    }
}

#[cfg(test)]
mod tests {
    use turevia_locale::{Currency, Date};

    use super::*;

    const TR: Locale = Locale::TURKISH;

    fn sheet() -> Sheet {
        let cities = [("ist", "İstanbul"), ("izm", "İzmir")];
        let cities = cities.map(|(id, label)| (id.to_owned(), label.to_owned()));
        let price = MoneyRule::new(Currency::LIRA).min(0);
        Sheet::new(
            [
                SheetColumn::new("name", SheetKind::Text(TextRule::new())).required(),
                SheetColumn::new("price", SheetKind::Money(price)),
                SheetColumn::new("since", SheetKind::Date(DateRule::new())),
                SheetColumn::new("sold", SheetKind::Switch),
                SheetColumn::new("city", SheetKind::Choice(cities.to_vec())),
            ],
            [
                Row::new("1", ["Çay".into(), 12_050.into()]),
                Row::new("2", ["Kahve".into(), 48_000.into()]),
            ],
        )
        .growing()
    }

    /// Neyi: hücrede yazmaya başlayınca eskisinin yerine geçmesi, vazgeçince geri gelmesi. Niçin:
    /// vazgeçilen yazı değişiklik sayılırsa yanlış değer kaydedilir. Nasıl: bir hücrede vazgeçilir,
    /// sonra değer yazılıp geri alınır.
    /// What: typing in a cell replaces the old value and giving up brings it back. Why: if text
    /// that was given up counted as a change, a wrong value would be saved. How: one edit is given
    /// up, then a value is written and undone.
    #[test]
    fn typing_replaces_and_escape_restores() {
        let mut sheet = sheet();
        sheet.select((0, 1), &TR);
        sheet.start(Some("9"), &TR);
        assert_eq!(sheet.open().unwrap().text, "9");
        sheet.cancel();
        assert_eq!(sheet.changes().count(), 0);
        sheet.start(Some("9"), &TR);
        sheet.input(Input::at_end("95,5"), &TR);
        sheet.press(SheetKey::Down, false, &TR);
        assert_eq!(sheet.place(), (1, 1));
        assert_eq!(*sheet.value((0, 1)), Cell::Number(9_550));
        assert_eq!(sheet.before((0, 1), &TR).unwrap(), "₺120,50");
        assert_eq!(
            sheet.changes().changed[0].1,
            [("price", Cell::Number(9_550))]
        );
        sheet.undo();
        assert_eq!(sheet.changes().count(), 0);
        assert!(!sheet.can_undo());
    }

    /// Neyi: sondaki boş satırın yazınca kayda dönüşmesi. Niçin: boşaltılan yeni satır kalırsa
    /// eksik bir kayıt eklenir. Nasıl: yeni satır doldurulur, boşaltılır, yeniden doldurulur ve
    /// silinir; değişikliklere bakılır.
    /// What: the empty last row becomes a record when written in. Why: if an emptied new row
    /// stayed, an incomplete record would be added. How: the new row is filled, emptied, filled
    /// again and removed, and the changes are read.
    #[test]
    fn the_last_row_becomes_a_record() {
        let mut sheet = sheet();
        sheet.select((2, 3), &TR);
        sheet.start(None, &TR);
        assert_eq!((sheet.len(), sheet.is_new(2)), (4, true));
        assert_eq!(sheet.first_error(), Some((2, 0)));
        sheet.turn();
        assert_eq!(sheet.len(), 3, "boşalan yeni satır kalmaz");
        sheet.select((2, 0), &TR);
        sheet.start(Some("S"), &TR);
        sheet.press(SheetKey::Next, false, &TR);
        assert_eq!(sheet.changes().added[0][0], Cell::from("S"));
        assert_eq!(sheet.first_error(), None);
        sheet.remove(2, &TR);
        sheet.remove(0, &TR);
        assert_eq!(sheet.changes().removed, ["1"]);
        assert!(!sheet.can_edit((0, 0)));
        sheet.discard();
        assert_eq!(sheet.changes().count(), 0);
        sheet.undo();
        assert!(sheet.is_removed(0));
    }

    /// Neyi: Excel'den kopyalanan hücrelerin yapıştırılması ve tek adımda geri alınması. Niçin: on
    /// hücrelik yapıştırmayı geri almak on basış istememelidir. Nasıl: fazla sütunlu, okunamayan
    /// değerli iki satır yapıştırılır, kopyalanır ve geri alınır.
    /// What: cells copied from Excel are pasted and undone in one step. Why: undoing ten pasted
    /// cells must not take ten presses. How: two rows with too many columns and a value that cannot
    /// be read are pasted, copied and undone.
    #[test]
    fn cells_are_pasted_and_copied_as_one_action() {
        let mut sheet = sheet();
        sheet.select((1, 0), &TR);
        let text = "Şeker\t₺30,25\t01.12.2026\t1\tizmir\tfazla\r\n\"Tuz\"\tpahalı\t\tTRUE\tyok\n";
        assert_eq!(sheet.paste(text, &TR), 2);
        assert_eq!(*sheet.value((1, 1)), Cell::Number(3_025));
        let day = Date::new(2026, 12, 1).unwrap();
        assert_eq!(*sheet.value((1, 2)), Cell::Date(day));
        assert_eq!(*sheet.value((1, 4)), Cell::choice("izm", "İzmir"));
        assert_eq!(sheet.text((2, 1), &TR), "pahalı");
        assert_eq!(sheet.first_error(), Some((2, 1)));
        assert_eq!(sheet.block(), (1..=2, 0..=4));
        sheet.extend((1, 4), &TR);
        assert_eq!(
            sheet.copy(&TR).unwrap(),
            "Şeker\t₺30,25\t01.12.2026\t1\tİzmir"
        );
        sheet.undo();
        assert_eq!((sheet.len(), sheet.can_undo()), (3, false));
    }

    /// Neyi: seçilen hücrelerin boşaltılması, kilitli olanların kalması. Niçin: kilit yalnız
    /// yazmayı engelleyip silmeyi bırakırsa değer kaybolur. Nasıl: biri kilitli sütunda olan
    /// hücreler birlikte seçilip boşaltılır.
    /// What: a selection is emptied and locked cells stay. Why: if the lock stopped only typing and
    /// not deleting, the value would be lost. How: cells, some of them in a locked column, are
    /// selected together and emptied.
    #[test]
    fn a_selection_is_emptied_and_locked_cells_stay() {
        let mut sheet = sheet();
        sheet.columns[1].locked = true;
        sheet.select((0, 0), &TR);
        sheet.press(SheetKey::Down, true, &TR);
        sheet.press(SheetKey::Forward, true, &TR);
        sheet.clear();
        assert_eq!(*sheet.value((0, 0)), Cell::Empty);
        assert_eq!(*sheet.value((1, 1)), Cell::Number(48_000));
        sheet.select_all(&TR);
        assert_eq!(sheet.block(), (0..=1, 0..=4));
    }
}
