//! Üç özet kartı, her türden bir grafik ve grafiklerin durduğu pano.
//! Three summary cards, one chart of every kind and the board with the charts.

use gallery_common::{GalleryTexts, charts, overview_chart, summaries};
use iced::Element;
use turevia::data::Board;
use turevia::desktop::{BoardView, ChartView, Grid, Ui};
use turevia::theme::size;

pub fn view<'a, Message: Clone + 'a>(ui: &Ui) -> Element<'a, Message> {
    let cards = summaries(&ui.locale)
        .map(|(label, value, change, values)| ui.summary(&label, &value, change.as_ref(), &values));
    let charts = charts(&ui.locale).map(|(label, chart)| {
        ui.card(ui.column(vec![
            ui.strong_text(label).into(),
            ChartView::new(ui, label, chart).into(),
        ]))
    });
    let (cards, charts) = (Grid::new(ui, cards.into()), Grid::new(ui, charts.into()));
    let gap = size::GAP * 2.0;
    let cards = cards.spacing(gap, gap);
    let charts = charts.least(360.0).most(2).spacing(gap, gap);
    let all = vec![cards.into(), charts.into()];
    ui.column(all).spacing(gap).into()
}

/// Kullanıcının düzenlediği pano; ileti yeni hâlini verir.
/// The board the user arranges; the message gives its new state.
pub fn board<'a>(ui: &Ui, board: &Board) -> Element<'a, Board> {
    let own = *ui;
    let title = move |id: &str| overview_chart(id, &own.locale).0.to_owned();
    let draw = move |id: &str| {
        let (label, chart) = overview_chart(id, &own.locale);
        ChartView::new(&own, label, chart).fill().into()
    };
    let label = GalleryTexts::of(&ui.locale).board;
    BoardView::new(ui, label, board, title, draw, |board| board).into()
}
