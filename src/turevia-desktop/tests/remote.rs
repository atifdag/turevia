//! Kayıtları sunucuda duran tablonun görünüşü ve sorularını gönderen iş.
//! The look of a table whose records are on a server, and the work that sends its queries.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use common::App;
use iced::Element;
use iced::futures::{StreamExt, executor::block_on};
use iced_test::runtime::{Action, task};
use turevia_data::{Answer, Cell, Column, Query, Remote, Row, Table, Total};
use turevia_desktop::{Role, TableView, Ui, ask_records};
use turevia_validation::{Fault, Kind};

#[derive(Debug, Clone, PartialEq)]
enum Told {
    Table,
    Retry,
    More,
}

type State = (Table, Remote);

fn view<'a>(ui: &Ui, state: &'a State) -> Element<'a, Told> {
    let (table, remote) = state;
    let heading = |id: &'static str| id.to_owned();
    TableView::new(ui, "Müşteriler", table, remote.rows(), heading, |_| {
        Told::Table
    })
    .remote(remote, Told::Retry, Told::More)
    .into()
}

fn page(from: usize) -> Answer {
    let row = |at: usize| Row::new(at.to_string(), [Cell::from(format!("Kayıt {at}"))]);
    Answer {
        rows: (from..from + 10).map(row).collect(),
        total: Total::Over(10_000),
        more: true,
    }
}

/// Neyi: hatanın “Yeniden dene” düğmesiyle, listenin devamının “Daha fazla göster” düğmesiyle ve
/// sayılmamış toplamın artıyla görünmesi. Niçin: hata gösterilmezse kullanıcı listeyi boş sanır; yeri
/// bilinmeyen son sayfaya gidilirse boş sayfa açılır. Nasıl: önce hata, sonra iki gezinme yolunda
/// kayıt verilir.
/// What: a fault is seen with the “Retry” button, the rest of the list with “Show more” and a total
/// that was not counted with a plus. Why: if the fault is not shown the user thinks the list is empty;
/// going to a last page whose place is not known opens an empty one. How: first a fault and then
/// records are given, in both ways of going through the list.
#[test]
fn the_table_shows_what_the_server_said() {
    let table = || Table::new([Column::text("name")]).with_sizes([10]);
    let mut app = App::new(
        (900.0, 700.0),
        (table(), Remote::growing()),
        view,
        |_, _| {},
    );
    let (table, remote) = &mut app.shown;
    let ask = remote.ask(table).expect("ilk soru");
    remote.receive(table, &ask, Err(Fault::new(Kind::Temporary)));
    assert!(!app.has(Role::Button, "Daha fazla göster"));
    assert_eq!(app.press_on(Role::Button, "Yeniden dene"), [Told::Retry]);

    let (table, remote) = &mut app.shown;
    let ask = remote.retry().expect("yeniden sorulur");
    remote.receive(table, &ask, Ok(page(0)));
    assert_eq!(
        app.press_on(Role::Button, "Daha fazla göster"),
        [Told::More]
    );
    assert!(app.has(Role::Status, "1-10 / 10.000+"));
    assert!(!app.has(Role::Button, "Sonraki sayfa"));

    let (table, remote) = &mut app.shown;
    *remote = Remote::new();
    let ask = remote.ask(table).expect("ilk soru");
    remote.receive(table, &ask, Ok(page(0)));
    assert_eq!(app.press_on(Role::Button, "Sonraki sayfa"), [Told::Table]);
    assert_eq!(app.press_on(Role::Button, "Son sayfa"), []);
}

/// Neyi: yazarken sunucuya yalnız son sorunun gitmesi. Niçin: her harfte soru giderse sunucu boşuna
/// yorulur. Nasıl: arama iki kez değişir, iki iş de koşturulur ve isteklerin sayısına bakılır.
/// What: while typing only the last query goes to the server. Why: if a query went at every letter the
/// server would be tired for nothing. How: the search changes twice, both pieces of work are run and
/// the number of requests is checked.
#[test]
fn only_the_last_query_goes_to_the_server() {
    let sent = Arc::new(AtomicUsize::new(0));
    let fetch = || {
        let sent = Arc::clone(&sent);
        move |query: Query| async move {
            sent.fetch_add(1, Ordering::SeqCst);
            assert_eq!(query.search, "ada");
            Ok(page(0))
        }
    };
    let (mut table, mut remote) = (Table::new([Column::text("name")]), Remote::new());
    remote.ask(&table);
    table.search("ad");
    let first = ask_records(remote.ask(&table), fetch());
    table.search("ada");
    let second = ask_records(remote.ask(&table), fetch());
    let run = |work| {
        let steps = task::into_stream(work).expect("iş var").collect::<Vec<_>>();
        let outputs = block_on(steps).into_iter().filter_map(|step| match step {
            Action::Output(output) => Some(output),
            _ => None,
        });
        outputs.collect::<Vec<_>>()
    };
    assert!(run(first).is_empty());
    let answers = run(second);
    assert_eq!((answers.len(), sent.load(Ordering::SeqCst)), (1, 1));
    for (ask, answer) in answers {
        remote.receive(&mut table, &ask, answer);
    }
    assert_eq!(remote.rows().len(), 10);
}
