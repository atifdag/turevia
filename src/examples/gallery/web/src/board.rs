//! Özet panosu.
//! The summary board.

use gallery_common::{GalleryTexts, overview, overview_chart};
use leptos::prelude::*;
use turevia::web::{BoardView, ChartView, text, use_locale};

/// Grafiklerin kutularda durduğu, kullanıcının düzenlediği pano.
/// A board the user arranges, with the charts in its boxes.
#[component]
pub fn Overview() -> impl IntoView {
    let locale = use_locale();
    let board = RwSignal::new(overview());
    let own = move |id: &str| overview_chart(id, &locale.get());
    let title = move |id: String| own(&id).0.to_owned();
    let draw = move |id: String| {
        let own = Memo::new(move |_| own(&id));
        view! {
            <ChartView
                label=Signal::derive(move || own.get().0.to_owned())
                chart=Signal::derive(move || own.get().1)
            />
        }
        .into_any()
    };
    view! {
        <section class="stack" id="board" aria-labelledby="board-title">
            <h2 id="board-title" class="tv-hidden">{text(|t: &GalleryTexts| t.board)}</h2>
            <BoardView
                label=text(|t: &GalleryTexts| t.board)
                board
                title
                draw
                remember="turevia-gallery-board"
            />
        </section>
    }
}
