//! Yerinde düzenlenen fiyat listesi.
//! The price list edited in place.

use gallery_common::{GalleryTexts, kept_prices, price_heading, price_sheet};
use iced::Element;
use turevia::data::Sheet;
use turevia::desktop::{Export, MenuButton, SheetView, Ui};
use turevia::export::Report;
use turevia::locale::Locale;

use crate::export::give;

pub struct Prices {
    sheet: Sheet,
    /// Dışa aktarmanın sonucu.
    /// The result of exporting.
    given: String,
}

#[derive(Debug, Clone)]
pub enum Event {
    Sheet(Box<Sheet>),
    Save,
    Export(Export),
}

impl Prices {
    pub fn new(locale: &Locale) -> Self {
        Self {
            sheet: price_sheet(locale),
            given: String::new(),
        }
    }

    /// Kaydedilmemiş değişiklik yoksa ürünlerin adı da yeni dille yazılır.
    /// If there are no unsaved changes, the names of the products are written in the new language
    /// too.
    pub fn change_locale(&mut self, locale: &Locale) {
        if self.sheet.changes().count() == 0 {
            *self = Self::new(locale);
        }
    }

    pub fn update(&mut self, event: Event, locale: &Locale) {
        match event {
            Event::Sheet(sheet) => self.sheet = *sheet,
            Event::Save => self.sheet.set_rows(kept_prices(&self.sheet)),
            Event::Export(export) => {
                let heading = |id| price_heading(id, locale).to_owned();
                let title = GalleryTexts::of(locale).prices;
                let report = Report::of_sheet(title, &self.sheet, heading, locale);
                self.given = give(export, &report, locale);
            }
        }
    }

    pub fn view(&self, ui: &Ui) -> Element<'_, Event> {
        let locale = ui.locale;
        let sheet = SheetView::new(
            ui,
            GalleryTexts::of(&locale).prices,
            &self.sheet,
            move |id| price_heading(id, &locale).to_owned(),
            |sheet| Event::Sheet(Box::new(sheet)),
            |_| Event::Save,
        )
        .tool(MenuButton::export(ui, Event::Export));
        let mut all = vec![sheet.into()];
        if !self.given.is_empty() {
            all.push(ui.muted(self.given.as_str()).into());
        }
        ui.column(all).into()
    }
}
