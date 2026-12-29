//! Üç özet kartı ve her türden bir grafik.
//! Three summary cards and one chart of every kind.

use gallery_common::{charts, summaries};
use iced::Element;
use turevia::desktop::{ChartView, Grid, Ui};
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
