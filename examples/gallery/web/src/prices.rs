//! Yerinde düzenlenen fiyat listesi.
//! The price list edited in place.

use std::time::Duration;

use gallery_common::{GalleryTexts, price_heading, price_sheet};
use leptos::prelude::*;
use turevia::data::{Row, Sheet, SheetChanges};
use turevia::export::Report;
use turevia::web::{ExportMenu, SheetView, text, use_locale};

/// Kaydetmesi taklit edilen fiyat listesi.
/// A price list whose saving is imitated.
#[component]
pub fn Prices() -> impl IntoView {
    let locale = use_locale();
    let sheet = RwSignal::new(price_sheet(&locale.get_untracked()));
    let busy = RwSignal::new(false);
    let save = move |_: SheetChanges| {
        busy.set(true);
        set_timeout(
            move || {
                sheet.update(|sheet| {
                    let rows = kept(sheet);
                    sheet.set_rows(rows);
                });
                busy.set(false);
            },
            Duration::from_millis(400),
        );
    };
    let report = move |()| {
        let locale = locale.get_untracked();
        let heading = |id| price_heading(id, &locale).to_owned();
        let title = GalleryTexts::of(&locale).prices;
        sheet.with_untracked(|sheet| Report::of_sheet(title, sheet, heading, &locale))
    };
    view! {
        <section class="stack" id="prices" aria-labelledby="prices-title">
            <h2 id="prices-title" class="tv-hidden">{text(|t: &GalleryTexts| t.prices)}</h2>
            <SheetView
                label=text(|t: &GalleryTexts| t.prices)
                sheet
                heading=move |id: &'static str| price_heading(id, &locale.get()).to_owned()
                on_save=save
                busy
            >
                <ExportMenu report=report />
            </SheetView>
        </section>
    }
}

/// Sunucudan geri gelecek kayıtlar: silinenler çıkar, yeniler ad alır.
/// The records that would come back from the server: the removed ones go and the new ones get a
/// name.
fn kept(sheet: &Sheet) -> Vec<Row> {
    let rows = (0..sheet.len()).filter(|row| !sheet.is_removed(*row) && !sheet.is_blank(*row));
    rows.enumerate()
        .map(|(at, row)| {
            let cells = (0..sheet.columns().len()).map(|column| sheet.value((row, column)).clone());
            Row::new(format!("product-{at}"), cells)
        })
        .collect()
}
