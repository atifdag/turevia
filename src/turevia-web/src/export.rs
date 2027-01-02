use std::cell::RefCell;
use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::prelude::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use turevia_export::{EXCEL_TYPE, Report};
use turevia_locale::{Direction, Locale, fill};
use turevia_messages::Words;
use turevia_theme::{ButtonKind, Icon, Tone};
use web_sys::{
    AddEventListenerOptions, Blob, BlobPropertyBag, CssStyleSheet, Element, HtmlAnchorElement,
    HtmlElement, Url,
};

use crate::{Notice, PopupButton, Records, text, use_locale, use_notices};

/// Kayıtları Excel dosyası olarak indiren veya PDF olarak saklamak üzere yazdıran menü.\
/// A menu that downloads the records as an Excel file or prints them to be kept as a PDF.
#[component]
pub fn ExportMenu(
    /// Dışa aktarılacak rapor; basıldığı anda istenir.\
    /// The report to export; it is asked for at the moment of the press.
    #[prop(into)]
    report: Callback<(), Report>,
    /// Dışa aktarma düğmesinde yalnız simgeyi gösterir.\
    /// Shows only the icon on the export button.
    #[prop(optional)]
    only_icon: bool,
    /// Basılamaz mı?\
    /// Can it not be pressed?
    #[prop(optional, into)]
    disabled: Signal<bool>,
) -> impl IntoView {
    let locale = use_locale();
    let choose = Callback::new(move |work: Work| {
        let (report, locale) = (report.run(()), locale.get_untracked());
        // Yazdırma penceresi sayfayı durdurur; önce menü kapansın.
        // The print window stops the page; the menu should close first.
        set_timeout(move || work(&report, &locale), Duration::from_millis(50));
    });
    view! { <Menu choose only_icon disabled /> }
}

/// Kayıtları sunucuda duran tablonun dışa aktarma menüsü. Filtreden geçen bütün kayıtları sunucudan
/// ister, görünen sütunları yazar; istek sürerken basılamaz. Yapılamazsa veya kayıtlar sınırı aşarsa
/// bildirim gösterir.\
/// The export menu of a table whose records are on a server. It asks the server for all records that
/// pass the filters and writes the visible columns; it cannot be pressed while asking. If that cannot
/// be done, or if there are more records than the limit, it shows a notice.
#[component]
pub fn ExportRecords(
    /// Raporun adı; dosyanın adı da bundan gelir.\
    /// The name of the report; the name of the file comes from it too.
    #[prop(into)]
    title: Signal<String>,
    /// Tablonun sunucuyla bağı.\
    /// The link of the table with the server.
    records: Records,
    /// Sütunun başlığını verir.\
    /// Gives the heading of a column.
    #[prop(into)]
    heading: Callback<&'static str, String>,
    /// En çok aktarılacak kayıt sayısı.\
    /// The largest number of records to export.
    #[prop(default = 50_000)]
    most: usize,
    /// Dışa aktarma düğmesinde yalnız simgeyi gösterir.\
    /// Shows only the icon on the export button.
    #[prop(optional)]
    only_icon: bool,
) -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let busy = RwSignal::new(false);
    let choose = Callback::new(move |work: Work| {
        busy.set(true);
        spawn_local(async move {
            let answer = records.all(most).await;
            // Sayfa bu sırada kapanmış olabilir.
            // The page may have closed meanwhile.
            if busy.try_set(false).is_some() {
                return;
            }
            let locale = locale.get_untracked();
            let answer = match answer {
                Ok(answer) => answer,
                Err(fault) => {
                    notices.show(Notice::fault(&fault, &locale));
                    return;
                }
            };
            let report = records.table.with_untracked(|table| {
                let heading = |id| heading.run(id);
                Report::of_answer(title.get_untracked(), table, &answer.rows, heading)
            });
            if answer.more {
                let count = i64::try_from(answer.rows.len()).unwrap_or(i64::MAX);
                let count = [("count", count.into())];
                let told = fill(Words::of(&locale).export_cut, &locale, &count);
                notices.show(Notice::new(Tone::Warning, told));
            }
            work(&report, &locale);
        });
    });
    view! { <Menu choose only_icon disabled=busy /> }
}

type Work = fn(&Report, &Locale);

#[component]
fn Menu(
    choose: Callback<Work>,
    only_icon: bool,
    #[prop(into)] disabled: Signal<bool>,
) -> impl IntoView {
    let locale = use_locale();
    let open = RwSignal::new(false);
    let row = move |name: &'static str, work: Work| {
        let press = move |_| {
            open.set(false);
            choose.run(work);
        };
        view! {
            <button type="button" class="tv-row" on:click=press>
                <bdi dir="auto">{name}</bdi>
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
                let words = Words::of(&locale.get());
                view! {
                    <div class="tv-options">
                        {row(words.export_excel, download)} {row(words.export_pdf, print)}
                    </div>
                }
            }}
        </PopupButton>
    }
    .into_any()
}

/// Excel dosyasını indirir.\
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

/// Raporu yalnız kâğıtta görünen bir tabloya yazar ve yazdırma penceresini açar.\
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
        let _ = dress(None);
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

/// Yazdırma stilini sayfaya ekler, öncekini kaldırır. Stil öğesi olarak eklenseydi sıkı bir güvenlik
/// politikası onu uygulatmazdı ve çıktı biçimsiz olurdu. Bitince kalkar, çünkü kâğıdın boyutu
/// sayfanın kendi yazdırılmasını da etkiler.\
/// Adds the print style to the page and removes the one before. Added as a style element, a strict
/// security policy would not let it apply and the print would have no form. It is removed when
/// done, since the paper size also affects printing the page itself.
fn dress(text: Option<&str>) -> Result<(), JsValue> {
    thread_local! {
        static WORN: RefCell<Option<JsValue>> = const { RefCell::new(None) };
    }
    let own = match text {
        Some(text) => {
            let sheet = CssStyleSheet::new()?;
            sheet.replace_sync(text)?;
            Some(JsValue::from(sheet))
        }
        None => None,
    };
    let old = WORN.replace(own.clone());
    let page = document();
    let sheets = page.adopted_style_sheets();
    let others = sheets.iter().filter(|one| Some(one) != old.as_ref());
    let all: js_sys::Array = others.chain(own).collect();
    page.set_adopted_style_sheets(&all);
    Ok(())
}

fn paper(report: &Report, locale: &Locale) -> Result<Element, JsValue> {
    let page = document();
    let paper: HtmlElement = page.create_element("div")?.unchecked_into();
    paper.set_class_name("tv-print");
    let rtl = locale.direction == Direction::RightToLeft;
    paper.set_dir(if rtl { "rtl" } else { "ltr" });
    if let Ok(Some(root)) = page.query_selector(".tv-root")
        && let Ok(Some(style)) = window().get_computed_style(&root)
    {
        let font = style.get_property_value("font-family")?;
        paper.style().set_css_text(&format!("font-family: {font}"));
    }
    paper.set_inner_html(&report.paper(locale));
    if let Some(own) = paper.query_selector("style")? {
        dress(own.text_content().as_deref())?;
        own.remove();
    }
    Ok(paper.into())
}
