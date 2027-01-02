//! Değişiklik izi: bütün liste veya tek müşterinin geçmişi.
//! The record of changes: the whole list or the history of a single customer.

use std::collections::BTreeMap;

use gallery_common::{History, history};
use leptos::prelude::*;
use turevia::data::{Remote, Row};
use turevia::web::{HistoryView, Records, use_locale};

use crate::server;

/// `customer` verilirse yalnız onun geçmişi, süzgeçsiz.
/// Only the history of `customer` if it is given, without filters.
#[component]
pub fn Changes(#[prop(optional, into)] customer: Option<String>) -> impl IntoView {
    let locale = use_locale();
    let filters = customer.is_none();
    let table = RwSignal::new(History::table());
    let records = Records::new(table, Remote::growing(), move |query| {
        server::changes(query, customer.clone(), locale.get_untracked())
    });
    // Süzgecin seçenekleri, o ana dek listede görülen kişiler ve kayıtlardır; süzünce kaybolmazlar.
    // The options of a filter are the people and the records seen in the list so far; they do not go away
    // when the list is filtered.
    let seen = RwSignal::new(BTreeMap::<String, Row>::new());
    Effect::new(move |_| {
        let rows = records.with(|remote| remote.rows().to_vec());
        seen.update(|seen| seen.extend(rows.into_iter().map(|row| (row.id.clone(), row))));
    });
    let options = move |column: &'static str| {
        let rows: Vec<Row> = seen.with(|seen| seen.values().cloned().collect());
        table.with(|table| history().options(column, table, &rows, &locale.get()))
    };
    let moments = move |rows: Vec<Row>| history().moments(&rows, &locale.get());
    let heading = move |column: &'static str| History::heading(column, &locale.get());
    view! { <HistoryView records moments heading options filters /> }
}
