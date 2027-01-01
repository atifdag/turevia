//! Hesap tablosunda tuşların yaptığı iş; bütün bilgisayar ekranlarında aynıdır.\
//! What the keys do in a sheet; it is the same on every computer screen.

use turevia_locale::Locale;
use turevia_validation::{Error, Input};

use crate::{Sheet, SheetChanges, SheetKey, SheetKind, SheetPlace};

/// Tuşla birlikte basılı tutulanlar.\
/// What is held down together with the key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SheetHeld {
    /// Shift.\
    /// Shift.
    pub shift: bool,
    /// Ctrl veya Cmd.\
    /// Ctrl or Cmd.
    pub command: bool,
    /// Alt.\
    /// Alt.
    pub alt: bool,
}

/// Bir tuşun tabloda yaptığı iş.\
/// What a key does in the sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetWork {
    /// Hücreden hücreye geçer; `true` ise seçimi büyütür.\
    /// Goes from cell to cell; if `true`, it makes the selection larger.
    Go(SheetKey, bool),
    /// Hücreyi açar; yazı verilmişse eski değerin yerine geçer.\
    /// Opens the cell; if a text is given, it takes the place of the old value.
    Start(Option<String>),
    /// Yazılanı bırakır.\
    /// Lets go of what was typed.
    Cancel,
    /// Bütün kayıtları seçer.\
    /// Chooses all records.
    All,
    /// Son işi geri alır.\
    /// Undoes the last action.
    Undo,
    /// Seçili hücreleri boşaltır.\
    /// Empties the chosen cells.
    Clear,
    /// Açma kapama hücresini çevirir.\
    /// Turns a switch cell over.
    Turn,
}

impl Sheet {
    /// Tuşun işi; `None` ise tuş tablonun değildir. Tuşlar `ArrowUp`, `Enter`, `a` gibi web
    /// adlarıyla verilir. Hücre açıkken yazma tuşları kutunundur.\
    /// What the key does; if it is `None`, the key does not belong to the sheet. Keys are given by
    /// their web names, such as `ArrowUp`, `Enter` and `a`. While a cell is open, the typing keys
    /// belong to the box.
    #[must_use]
    pub fn key(&self, name: &str, held: SheetHeld, rtl: bool) -> Option<SheetWork> {
        let SheetHeld {
            shift,
            command,
            alt,
        } = held;
        let go = |key| Some(SheetWork::Go(key, false));
        if self.open().is_some() {
            return match name {
                "Enter" => go(SheetKey::Down),
                "Tab" if shift => go(SheetKey::Previous),
                "Tab" => go(SheetKey::Next),
                "Escape" => Some(SheetWork::Cancel),
                _ => None,
            };
        }
        if command {
            return match name.to_ascii_lowercase().as_str() {
                "a" => Some(SheetWork::All),
                "z" if !shift => Some(SheetWork::Undo),
                _ => None,
            };
        }
        let go = |key| Some(SheetWork::Go(key, shift));
        let column = self.columns().get(self.place().1);
        let is_switch = column.is_some_and(|column| *column.kind() == SheetKind::Switch);
        match name {
            "ArrowUp" => go(SheetKey::Up),
            "ArrowDown" => go(SheetKey::Down),
            "ArrowLeft" if rtl => go(SheetKey::Forward),
            "ArrowRight" if rtl => go(SheetKey::Back),
            "ArrowLeft" => go(SheetKey::Back),
            "ArrowRight" => go(SheetKey::Forward),
            "Home" => go(SheetKey::First),
            "End" => go(SheetKey::Last),
            "Enter" | "F2" => Some(SheetWork::Start(None)),
            "Delete" | "Backspace" => Some(SheetWork::Clear),
            " " if is_switch => Some(SheetWork::Turn),
            _ if alt || is_switch || name.chars().count() != 1 => None,
            _ => Some(SheetWork::Start(Some(name.to_owned()))),
        }
    }

    /// Tuşun işini yapar. Hücre açılmışken gelen harf, açık yazının sonuna eklenir.\
    /// Does what the key does. A letter that comes after the cell was opened is added to the end of
    /// the open text.
    pub fn work(&mut self, work: SheetWork, locale: &Locale) {
        match work {
            SheetWork::Go(key, extend) => self.press(key, extend, locale),
            SheetWork::Start(typed) => match (self.open(), typed) {
                (Some(open), Some(typed)) => {
                    let text = format!("{}{typed}", open.text);
                    self.input(Input::at_end(text), locale);
                }
                (_, typed) => self.start(typed.as_deref(), locale),
            },
            SheetWork::Cancel => self.cancel(),
            SheetWork::All => self.select_all(locale),
            SheetWork::Undo => self.undo(),
            SheetWork::Clear => self.clear(),
            SheetWork::Turn => self.turn(),
        }
    }

    /// Tablonun altında yazacak hata: üzerinde durulan hücreninki yersiz, o doğruysa ilk hatalı
    /// hücreninki yeriyle birlikte gelir.\
    /// The error to write under the sheet: that of the current cell comes without a place, and if
    /// that cell is right, that of the first cell with an error comes with its place.
    #[must_use]
    pub fn shown_error(&self) -> Option<(Option<SheetPlace>, Error)> {
        if let Some(error) = self.error(self.place()) {
            return Some((None, error));
        }
        let place = self.first_error()?;
        Some((Some(place), self.error(place)?))
    }

    /// Kaydedilecek değişiklikler. Açık hücre kapanır; hatalı hücre varsa ona gidilir ve hiçbir şey
    /// verilmez.\
    /// The changes to save. The open cell closes; if a cell has an error, that cell is shown and
    /// nothing is given.
    pub fn save(&mut self, locale: &Locale) -> Option<SheetChanges> {
        self.close(locale);
        if let Some(place) = self.first_error() {
            self.select(place, locale);
            return None;
        }
        Some(self.changes()).filter(|changes| changes.count() > 0)
    }
}

#[cfg(test)]
mod tests {
    use turevia_validation::{NumberRule, TextRule};

    use super::*;
    use crate::{Cell, Row, SheetColumn};

    const TR: Locale = Locale::TURKISH;

    fn sheet() -> Sheet {
        let columns = [
            SheetColumn::new("name", SheetKind::Text(TextRule::new())).required(),
            SheetColumn::new("stock", SheetKind::Number(NumberRule::new(0))),
            SheetColumn::new("sold", SheetKind::Switch),
        ];
        Sheet::new(columns, [Row::new("1", ["Çay".into(), 5.into()])]).growing()
    }

    fn press(sheet: &mut Sheet, name: &str, held: SheetHeld, rtl: bool) -> bool {
        let work = sheet.key(name, held, rtl);
        let known = work.is_some();
        work.into_iter().for_each(|work| sheet.work(work, &TR));
        known
    }

    /// Bir tuşun, sağdan sola yazımda ve hücre açıkken başka iş gördüğünü sınar: aynı tuşlar iki
    /// yönde ve iki durumda verilir, gidilen hücreye bakılır.
    /// Tests that a key does something else in right-to-left writing and while a cell is open: the
    /// same keys are given in both directions and both states, and the cell reached is looked at.
    #[test]
    fn a_key_means_what_the_direction_and_the_open_cell_make_it() {
        let (mut sheet, none) = (sheet(), SheetHeld::default());
        assert!(press(&mut sheet, "ArrowRight", none, false));
        assert_eq!(sheet.place(), (0, 1));
        press(&mut sheet, "ArrowRight", none, true);
        assert_eq!(sheet.place(), (0, 0));
        assert!(!press(&mut sheet, "Tab", none, false), "tablodan çıkar");
        press(&mut sheet, "Enter", none, false);
        assert!(!press(&mut sheet, "ArrowRight", none, false), "kutunundur");
        press(&mut sheet, "Tab", none, false);
        assert_eq!((sheet.place(), sheet.open()), ((0, 1), None));
        press(&mut sheet, "End", none, false);
        press(&mut sheet, " ", none, false);
        assert_eq!(*sheet.value((0, 2)), Cell::On);
        assert!(!press(&mut sheet, "x", none, false), "anahtara yazılmaz");
    }

    /// Hızlı yazılan harflerin yitmediğini sınar: kutu daha çizilmeden iki rakam üst üste verilir.
    /// Tests that letters typed quickly are not lost: two digits are given one after the other
    /// before the box is drawn.
    #[test]
    fn quick_letters_are_kept() {
        let mut sheet = sheet();
        sheet.select((0, 1), &TR);
        sheet.work(SheetWork::Start(Some("4".to_owned())), &TR);
        sheet.work(SheetWork::Start(Some("2".to_owned())), &TR);
        sheet.close(&TR);
        assert_eq!(*sheet.value((0, 1)), Cell::Number(42));
    }

    /// Hatalı tablonun kaydedilmediğini ve kullanıcının hataya götürüldüğünü sınar: zorunlu ad
    /// boşaltılır, başka hücredeyken kaydedilir; ad yazılınca değişiklikler gelir.
    /// Tests that a sheet with an error is not saved and that the user is taken to the error: the
    /// required name is emptied and saving is tried from another cell; the changes come once the
    /// name is written.
    #[test]
    fn saving_goes_to_the_error_first() {
        let mut sheet = sheet();
        sheet.clear();
        assert_eq!(sheet.shown_error().unwrap().0, None);
        sheet.select((0, 2), &TR);
        assert_eq!(sheet.shown_error().unwrap().0, Some((0, 0)));
        assert_eq!(sheet.save(&TR), None);
        assert_eq!(sheet.place(), (0, 0));
        sheet.start(Some("Kahve"), &TR);
        assert_eq!(sheet.save(&TR).unwrap().count(), 1);
        assert_eq!(sheet.shown_error(), None);
    }
}
