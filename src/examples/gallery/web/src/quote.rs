//! Satır satır girilen satış teklifi.
//! The sales quote entered line by line.

use gallery_common::{
    GalleryTexts, line_amount, product_price, products, quote_line, quote_totals,
};
use leptos::prelude::*;
use turevia::form::{Form, Values};
use turevia::locale::{Currency, fill};
use turevia::messages::Words;
use turevia::theme::Icon;
use turevia::web::{
    Button, Card, Details, EmptyState, FormField, FormView, IconButton, text, use_locale,
};

/// Teklifin satırı ve değişmeyen kimliği.
/// A line of the quote and its identity, which never changes.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Line {
    id: usize,
    form: RwSignal<Form>,
}

/// Ürün, miktar ve fiyatın girildiği teklif; toplamlar yazdıkça değişir.
/// A quote where the product, quantity and price are entered; the totals change while typing.
#[component]
pub fn Quote() -> impl IntoView {
    let locale = use_locale();
    let next = StoredValue::new(0);
    let new = move |product: Option<&str>, count| {
        let id = next.get_value();
        next.set_value(id + 1);
        let form = RwSignal::new(quote_line(locale.get_untracked(), product, count));
        Line { id, form }
    };
    let lines = RwSignal::new(vec![new(Some("tea"), 24), new(Some("tray"), 2)]);
    let add = move || {
        let line = new(None, 1);
        lines.update(|lines| lines.push(line));
    };
    let totals = Signal::derive(move || {
        let lines = lines.get();
        let amounts = lines.iter().map(|line| line.form.with(line_amount));
        quote_totals(amounts, &locale.get())
    });
    let remove = move |id| lines.update(|lines| lines.retain(|line| line.id != id));
    let empty = move || {
        lines.with(Vec::is_empty).then(|| {
            view! { <EmptyState title=text(|t: &GalleryTexts| t.no_lines) icon=Icon::File /> }
        })
    };
    view! {
        <Card>
            <div class="stack" id="quote">
                <For
                    each=move || lines.get()
                    key=|line| line.id
                    children=move |line| view! { <QuoteLine line lines remove=move || remove(line.id) /> }
                />
                {empty}
                <div class="row">
                    <Button
                        label=text(|t: &GalleryTexts| t.add_line)
                        icon=Icon::Add
                        on_press=add
                    />
                </div>
                <div class="quote-totals" role="status">
                    <Details rows=totals />
                </div>
            </div>
        </Card>
    }
}

#[component]
fn QuoteLine(
    line: Line,
    lines: RwSignal<Vec<Line>>,
    #[prop(into)] remove: Callback<()>,
) -> impl IntoView {
    let locale = use_locale();
    let form = line.form;
    // Ürün seçilince listedeki fiyatı gelir; kullanıcı onu değiştirebilir.
    // Choosing a product brings its price from the list; the user can change it.
    let product = Memo::new(move |_| form.with(|form| form.chosen("product").first().cloned()));
    Effect::new(move |before: Option<Option<String>>| {
        let now = product.get();
        if before.is_some_and(|before| before != now)
            && let Some(price) = now
                .as_ref()
                .and_then(|now| product_price(now, &locale.get_untracked()))
        {
            form.update(|form| form.set("price", price));
        }
        now
    });
    let name = Signal::derive(move || {
        let locale = locale.get();
        let at = lines.with(|lines| lines.iter().position(|own| *own == line));
        let at = i64::try_from(at.unwrap_or(0) + 1).unwrap_or(1);
        fill(
            GalleryTexts::of(&locale).quote_line,
            &locale,
            &[("at", at.into())],
        )
    });
    let field = move |name: &'static str| {
        let label = Signal::derive(move || {
            let texts = GalleryTexts::of(&locale.get());
            let label = match name {
                "product" => texts.product,
                "count" => texts.quantity,
                _ => texts.price,
            };
            label.to_owned()
        });
        let options = Signal::derive(move || {
            let products = products(&locale.get()).into_iter();
            products
                .map(|own| (own.id.to_owned(), own.name.to_owned()))
                .collect::<Vec<_>>()
        });
        view! { <FormField name label options marked=false /> }
    };
    let amount = move || {
        let amount = form.with(line_amount);
        amount.map(|amount| Currency::LIRA.format(amount, locale.get().numbers))
    };
    view! {
        <div class="quote-line" role="group" aria-label=move || name.get()>
            <FormView
                id=format!("quote-{}", line.id)
                form
                on_submit=move |_: Values| form.update(|form| form.finish(true))
            >
                {["product", "count", "price"].map(field).collect_view()}
            </FormView>
            <output>{amount}</output>
            <IconButton
                icon=Icon::Delete
                label=text(|w: &Words| w.remove_row)
                on_press=move || remove.run(())
            />
        </div>
    }
}
