use leptos::prelude::*;
use turevia_data::{Remote, Row, Table};
use turevia_locale::Date;
use turevia_messages::Words;
use turevia_screens::Moment;
use turevia_theme::Icon;

use crate::choice::Options;
use crate::tasks::TimelineProps;
use crate::{
    Button, EmptyState, FaultView, FilterBar, FilterBarProps, Records, Skeleton, Timeline, text,
    use_locale,
};

/// Kayıtları sunucudan gelen akış: kimin neyi ne zaman yaptığı, süzgeçleriyle. Eskiler “Daha fazla
/// göster” düğmesiyle gelir.\
/// A timeline whose records come from a server: who did what and when, with its filters. The older ones
/// come with the “Show more” button.
///
/// Aynı parça `filters=false` ile bir kaydın sayfasında yalnız o kaydın geçmişini gösterir; tablo o kayda
/// önceden daraltılmış olarak verilir.\
/// With `filters=false` the same part shows only the history of one record on the page of that record; the
/// table is given already narrowed to it.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_data::{Answer, Cell, Column, Query, Remote, Row, Table};
/// use turevia_screens::Moment;
/// use turevia_theme::Icon;
/// use turevia_validation::{Fault, Kind};
/// use turevia_web::{HistoryView, Records};
///
/// // İstek burada gönderilir.
/// // The request is sent here.
/// async fn ask_server(query: Query) -> Result<Answer, Fault> {
///     let _ = query;
///     Err(Fault::new(Kind::Temporary))
/// }
///
/// // Sunucudan gelen satırı akışın kaydına çevirir.
/// // Turns a row that came from the server into a record of the timeline.
/// fn moments(rows: Vec<Row>) -> Vec<Moment> {
///     let moment = |row: &Row| match row.cells.as_slice() {
///         [Cell::DateTime(at), Cell::Choice(_, who)] => {
///             Some(Moment::new(Icon::Edit, "changed the record", *at).person(who.as_str()))
///         }
///         _ => None,
///     };
///     rows.iter().filter_map(moment).collect()
/// }
///
/// #[component]
/// fn Changes() -> impl IntoView {
///     let columns = [Column::date_time("at").filtered(), Column::choice("who").filtered()];
///     let table = RwSignal::new(Table::new(columns));
///     let records = Records::new(table, Remote::growing(), ask_server);
///     view! { <HistoryView records moments heading=|name: &str| name.to_owned() /> }
/// }
/// ```
#[component]
pub fn HistoryView(
    /// Sunucuya bağlı kayıtlar; `Remote::growing()` ile kurulur.\
    /// The records linked to the server; built with `Remote::growing()`.
    records: Records,
    /// Satırları akışın kayıtlarına çevirir. Dil değişince yeniden çağrılır.\
    /// Turns the rows into records of the timeline. It is called again when the language changes.
    #[prop(into)]
    moments: Callback<Vec<Row>, Vec<Moment>>,
    /// Süzgecin başlığı.\
    /// The title of a filter.
    #[prop(into)]
    heading: Callback<&'static str, String>,
    /// Süzgecin seçenekleri.\
    /// The options of a filter.
    #[prop(optional, into)]
    options: Option<Callback<&'static str, Options>>,
    /// Süzgeçler görünsün mü?\
    /// Are the filters seen?
    #[prop(default = true)]
    filters: bool,
    /// Bugün; verilmezse tarayıcının günüdür.\
    /// Today; the day of the browser if not given.
    #[prop(optional, into)]
    today: Option<Date>,
    /// İlgili kayda basılınca yapılacak iş; kaydın kısa adını alır.\
    /// What to do when the related record is pressed; takes the short name of the record.
    #[prop(optional, into)]
    on_open: Option<Callback<String>>,
) -> impl IntoView {
    let locale = use_locale();
    let table = records.table;
    let rows = Memo::new(move |_| records.with(|remote| remote.rows().to_vec()));
    let shown = Signal::derive(move || {
        locale.track();
        moments.run(rows.get())
    });
    let busy = Memo::new(move |_| records.with(Remote::is_busy));
    let fault = Memo::new(move |_| records.with(|remote| remote.fault().cloned()));
    let blank = Memo::new(move |_| rows.with(Vec::is_empty));
    let nothing = move || {
        // Yalnız bir kaydın geçmişinde süzgeç görünmez; orada “temizle” de sunulmaz.
        // In the history of a single record the filters are not seen; “clear” is not offered there either.
        let narrowed = filters && table.with(Table::is_filtered);
        let title = move || {
            let words = Words::of(&locale.get());
            let title = if narrowed {
                words.no_results
            } else {
                words.no_records
            };
            title.to_owned()
        };
        let title = Signal::derive(title);
        let clear = move || {
            let label = text(|w: &Words| w.clear);
            view! { <Button label on_press=move || table.update(Table::clear_filters) /> }
        };
        view! { <EmptyState title icon=Icon::Clock>{narrowed.then(clear)}</EmptyState> }
    };
    let bar = move || {
        FilterBar(FilterBarProps {
            table,
            heading,
            options,
            only_icon: false,
            search: false,
        })
    };
    let list = move || {
        if !blank.get() {
            let more = Signal::derive(move || {
                fault.with(Option::is_none) && records.with(Remote::has_more)
            });
            let load = Callback::new(move |()| records.load_more());
            return Timeline(TimelineProps {
                records: shown,
                today,
                on_open,
                on_more: Some(load),
                more,
                busy: busy.into(),
            })
            .into_any();
        }
        if fault.with(Option::is_some) {
            return ().into_any();
        }
        if busy.get() {
            return view! { <Skeleton rows=5 /> }.into_any();
        }
        nothing().into_any()
    };
    view! {
        <div class="tv-history" aria-busy=move || busy.get().then_some("true")>
            {filters.then(bar)}
            {list}
            {move || {
                fault.get().map(|fault| view! { <FaultView fault on_retry=move || records.retry() /> })
            }}
        </div>
    }
    .into_any()
}
