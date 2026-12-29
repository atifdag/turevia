//! Özet kartları ve grafikler.
//! The summary cards and the charts.

use gallery_common::{GalleryTexts, charts, summaries};
use leptos::prelude::*;
use turevia::web::{Card, ChartView, SummaryCard, text, use_locale};

/// Üç özet kartı ve her türden bir grafik.
/// Three summary cards and one chart of every kind.
#[component]
pub fn Charts() -> impl IntoView {
    let locale = use_locale();
    let cards = (0..3).map(|at| {
        let own = Memo::new(move |_| summaries(&locale.get())[at].clone());
        view! {
            <SummaryCard
                label=Signal::derive(move || own.get().0)
                value=Signal::derive(move || own.get().1)
                change=Signal::derive(move || own.get().2)
                values=Signal::derive(move || own.get().3)
            />
        }
    });
    let cards = cards.collect_view();
    let all = (0..6).map(|at| {
        let own = Memo::new(move |_| charts(&locale.get())[at].clone());
        view! {
            <Card>
                <h3>{move || own.get().0}</h3>
                <ChartView
                    label=Signal::derive(move || own.get().0.to_owned())
                    chart=Signal::derive(move || own.get().1)
                />
            </Card>
        }
    });
    let all = all.collect_view();
    view! {
        <section class="stack" id="charts" aria-labelledby="charts-title">
            <h2 id="charts-title" class="tv-hidden">{text(|t: &GalleryTexts| t.charts)}</h2>
            <div class="tiles">{cards}</div>
            <div class="tiles wide">{all}</div>
        </section>
    }
}
