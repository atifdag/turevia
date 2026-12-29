use std::time::Duration;

use leptos::prelude::*;
use leptos::wasm_bindgen::prelude::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use turevia_data::ColumnKind;
use turevia_export::{EXCEL_TYPE, Report};
use turevia_locale::{Direction, Locale};
use turevia_messages::Words;
use turevia_theme::{ButtonKind, Icon};
use web_sys::{
    AddEventListenerOptions, Blob, BlobPropertyBag, Element, HtmlAnchorElement, HtmlElement, Url,
};

use crate::{PopupButton, text, use_locale};

/// Dik sayfaya yan yana sığan harf sayısı; daha genişi yan sayfaya yazılır.
/// The number of letters that fit side by side on an upright page; a wider one goes on a sideways
/// page.
const UPRIGHT: usize = 95;

/// Kayıtları Excel dosyası olarak indiren veya PDF olarak saklamak üzere yazdıran menü.
/// A menu that downloads the records as an Excel file or prints them to be kept as a PDF.
#[component]
pub fn ExportMenu(
    /// Dışa aktarılacak rapor; basıldığı anda istenir.
    /// The report to export; it is asked for at the moment of the press.
    #[prop(into)]
    report: Callback<(), Report>,
    /// Dışa aktarma düğmesinde yalnız simgeyi gösterir.
    /// Shows only the icon on the export button.
    #[prop(optional)]
    only_icon: bool,
    /// Basılamaz mı?
    /// Can it not be pressed?
    #[prop(optional, into)]
    disabled: Signal<bool>,
) -> impl IntoView {
    let locale = use_locale();
    let open = RwSignal::new(false);
    let row = move |name: &'static str, work: fn(&Report, &Locale)| {
        let press = move |_| {
            open.set(false);
            let report = report.run(());
            // Yazdırma penceresi sayfayı durdurur; önce menü kapansın.
            // The print window stops the page; the menu should close first.
            let locale = locale.get_untracked();
            set_timeout(move || work(&report, &locale), Duration::from_millis(50));
        };
        view! {
            <button type="button" class="tv-row" on:click=press>
                <bdi dir="ltr">{name}</bdi>
            </button>
        }
    };
    view! {
        <PopupButton
            label=text(|w: &Words| w.export)
            icon=Icon::Download
            only_icon
            kind=ButtonKind::Quiet
            open
            disabled
        >
            {move || {
                view! {
                    <div class="tv-options">
                        {row("Excel (.xlsx)", download)} {row("PDF (.pdf)", print)}
                    </div>
                }
            }}
        </PopupButton>
    }
    .into_any()
}

/// Excel dosyasını indirir.
/// Downloads the Excel file.
fn download(report: &Report, locale: &Locale) {
    // Tarayıcı dosyayı bellekten kuramazsa indirme başlamaz, sayfa çalışmayı sürdürür.
    // If the browser cannot build the file in memory, the download does not start and the page goes
    // on working.
    let _ = give(&report.xlsx(locale), &report.file_name("xlsx"));
}

fn give(bytes: &[u8], name: &str) -> Result<(), JsValue> {
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let kind = BlobPropertyBag::new();
    kind.set_type(EXCEL_TYPE);
    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &kind)?;
    let address = Url::create_object_url_with_blob(&blob)?;
    let link: HtmlAnchorElement = document().create_element("a")?.unchecked_into();
    link.set_href(&address);
    link.set_download(name);
    link.click();
    // Adres hemen bırakılırsa bazı tarayıcılar dosyayı alamaz.
    // If the address is let go at once, some browsers cannot take the file.
    let free = move || {
        let _ = Url::revoke_object_url(&address);
    };
    set_timeout(free, Duration::from_mins(1));
    Ok(())
}

/// Raporu yalnız kâğıtta görünen bir tabloya yazar ve yazdırma penceresini açar.
/// Writes the report into a table seen only on paper and opens the print window.
fn print(report: &Report, locale: &Locale) {
    let page = document();
    // Yazdırmanın bittiğini bildirmeyen tarayıcıda eski rapor sayfada kalmış olabilir.
    // In a browser that does not tell when printing ends, the old report may still be on the page.
    if let Ok(Some(old)) = page.query_selector("body > .tv-print") {
        old.remove();
    }
    let (Some(body), Ok(paper)) = (page.body(), paper(report, locale)) else {
        return;
    };
    if body.append_child(&paper).is_err() {
        return;
    }
    // Tarayıcı PDF'e sayfanın adını verir.
    // The browser gives the name of the page to the PDF.
    let title = page.title();
    page.set_title(report.title());
    let restore = Closure::once_into_js(move || {
        paper.remove();
        document().set_title(&title);
    });
    let once = AddEventListenerOptions::new();
    once.set_once(true);
    let _ = window().add_event_listener_with_callback_and_add_event_listener_options(
        "afterprint",
        restore.unchecked_ref(),
        &once,
    );
    // Yazdırması kapatılmış tarayıcıda pencere açılmaz.
    // In a browser whose printing is turned off, the window does not open.
    let _ = window().print();
}

fn paper(report: &Report, locale: &Locale) -> Result<Element, JsValue> {
    let page = document();
    let part = |name: &str, text: &str| -> Result<Element, JsValue> {
        let own = page.create_element(name)?;
        own.set_text_content(Some(text));
        Ok(own)
    };
    let line = |name: &str, texts: &[String]| -> Result<Element, JsValue> {
        let row = part("tr", "")?;
        for (text, (_, kind)) in texts.iter().zip(report.columns()) {
            // Açık olan hücrede “Evet” yazar.
            // A cell that is on says “Yes”.
            let on = *kind == ColumnKind::Switch && name == "td" && text == "1";
            let cell = part(name, if on { Words::of(locale).yes } else { text })?;
            cell.set_attribute("dir", "auto")?;
            cell.set_class_name(if kind.is_number() {
                "tv-number"
            } else {
                "tv-words"
            });
            row.append_child(&cell)?;
        }
        Ok(row)
    };
    let headings: Vec<String> = report
        .columns()
        .iter()
        .map(|column| column.0.clone())
        .collect();
    let mut widths: Vec<usize> = headings.iter().map(|text| text.chars().count()).collect();
    let (table, head, body) = (part("table", "")?, part("thead", "")?, part("tbody", "")?);
    head.append_child(&*line("th", &headings)?)?;
    for texts in report.lines(locale) {
        for (width, text) in widths.iter_mut().zip(&texts) {
            *width = text.chars().count().max(*width);
        }
        body.append_child(&*line("td", &texts)?)?;
    }
    table.append_child(&head)?;
    table.append_child(&body)?;
    let paper: HtmlElement = part("div", "")?.unchecked_into();
    paper.set_class_name("tv-print");
    let rtl = locale.direction == Direction::RightToLeft;
    paper.set_dir(if rtl { "rtl" } else { "ltr" });
    if let Ok(Some(root)) = page.query_selector(".tv-root")
        && let Ok(Some(style)) = window().get_computed_style(&root)
    {
        let font = style.get_property_value("font-family")?;
        paper.set_attribute("style", &format!("font-family: {font}"))?;
    }
    let wide = widths.iter().map(|width| width + 2).sum::<usize>() > UPRIGHT;
    let turn = if wide { "A4 landscape" } else { "A4" };
    paper.append_child(&*part("style", &format!("@page {{ size: {turn}; }}"))?)?;
    paper.append_child(&*part("h1", report.title())?)?;
    paper.append_child(&table)?;
    Ok(paper.into())
}
