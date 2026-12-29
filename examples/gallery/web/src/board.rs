//! Özet panosu.
//! The summary board.

use gallery_common::{GalleryTexts, charts};
use leptos::prelude::*;
use turevia::data::{Board, Tile};
use turevia::web::{BoardView, ChartView, text, use_locale};

/// Kutunun kısa adı ve gösterdiği grafiğin sırası.
/// The short name of a box and the position of the chart it shows.
const TILES: [(&str, usize); 4] = [("sales", 0), ("requests", 1), ("third", 2), ("fourth", 3)];

/// Grafiklerin kutularda durduğu, kullanıcının düzenlediği pano.
/// A board the user arranges, with the charts in its boxes.
#[component]
pub fn Overview() -> impl IntoView {
    let locale = use_locale();
    let board = RwSignal::new(Board::new([
        Tile::new("sales", 0, 0, 7, 7).least(4, 5),
        Tile::new("requests", 7, 0, 5, 7).least(3, 5),
        Tile::new("third", 0, 7, 12, 6).least(4, 5),
        Tile::new("fourth", 0, 13, 6, 7).least(4, 5).hidden(),
    ]));
    let own = move |id: &str| {
        let at = TILES
            .iter()
            .find(|tile| tile.0 == id)
            .map_or(0, |tile| tile.1);
        charts(&locale.get())[at].clone()
    };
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
