use serde_json::{Map, Value, json};
use turevia_data::{Answer, Cell, Column, ColumnKind, Filter, Order, Query, Row, Table, Total};
use turevia_locale::{Date, DateTime, Time};
use turevia_validation::{Code, Error, Fault, Kind, Limit};

/// Aranan yazının en çok uzunluğu.\
/// The longest text that can be searched for.
const LONGEST_SEARCH: usize = 200;
/// Bir filtrede seçilebilecek seçeneklerin en çoğu.\
/// The most options that can be chosen in one filter.
const MOST_CHOSEN: usize = 200;

/// Tablonun sorusunu sunucuya gidecek yazıya çevirir. Yazıyı isteğin gövdesinde gönderin; aranan
/// yazı kişisel olabilir ve adres satırı günlüklere düşer.\
/// Turns the query of a table into the text that goes to the server. Send the text in the body of the
/// request; what is searched for may be personal, and the address line ends up in logs.
///
/// ```
/// use turevia_api::{read_query, write_query};
/// use turevia_data::{Column, Table};
///
/// // Ekran ile sunucu aynı tanımı kullanır.
/// // The screen and the server use the same definition.
/// fn customers() -> Table {
///     Table::new([Column::text("name"), Column::choice("city").filtered()])
/// }
///
/// let mut table = customers();
/// table.search("ada");
/// table.toggle_choice("city", "konya");
/// let sent = write_query(&table.query());
/// assert_eq!(read_query(&sent, &customers()).unwrap(), table.query());
///
/// // Tablonun bildirmediği sütuna göre süzülemez.
/// // It cannot be filtered by a column the table does not declare.
/// let wrong = r#"{"filters": {"password": ["a"]}}"#;
/// assert!(read_query(wrong, &customers()).is_err());
/// ```
#[must_use]
pub fn write_query(query: &Query) -> String {
    let filters = query.filters.iter().map(|(name, filter)| {
        let filter = match filter {
            Filter::OneOf(all) => json!(all),
            Filter::Between(first, last) => limits(first.map(Value::from), last.map(Value::from)),
            Filter::Days(first, last) => {
                let write = |day: &Date| Value::from(day.to_string());
                limits(first.as_ref().map(write), last.as_ref().map(write))
            }
        };
        ((*name).to_owned(), filter)
    });
    let sort = query.sort.iter().map(|(name, order)| {
        let order = match order {
            Order::Up => "up",
            Order::Down => "down",
        };
        json!([name, order])
    });
    json!({
        "search": query.search,
        "filters": filters.collect::<Map<_, _>>(),
        "sort": sort.collect::<Value>(),
        "skip": query.skip,
        "size": query.size,
    })
    .to_string()
}

fn limits(first: Option<Value>, last: Option<Value>) -> Value {
    json!({ "first": first, "last": last })
}

/// Sunucuda soruyu okur. Yalnız `table` içinde bildirilen sütunlara ve sayfa boylarına izin verir.\
/// Reads the query on the server. Only the columns and page sizes declared in `table` are allowed.
///
/// # Errors
///
/// Yazı bozuksa, bildirilmeyen veya süzülmesine, sıralanmasına izin verilmeyen sütun istenmişse ya da
/// sayfa en büyük seçenekten büyükse.\
/// If the text is broken, if it asks for a column that is not declared or may not be filtered or
/// sorted by, or if the page is larger than the largest option.
pub fn read_query(text: &str, table: &Table) -> Result<Query, Fault> {
    let wrong = |name: &str| refused(name, Error::new(Code::NotAccepted));
    let all = serde_json::from_str::<Value>(text).map_err(|_| wrong("query"))?;
    let all = all.as_object().ok_or_else(|| wrong("query"))?;
    let column = |name: &str| table.columns().find(|one| one.id() == name);
    let count = |name: &str, default: usize| match all.get(name) {
        None => Ok(default),
        Some(count) => {
            let count = count.as_u64().and_then(|count| usize::try_from(count).ok());
            count.ok_or_else(|| wrong(name))
        }
    };

    let search = match all.get("search") {
        None | Some(Value::Null) => "",
        Some(text) => text.as_str().ok_or_else(|| wrong("search"))?.trim(),
    };
    if search.chars().count() > LONGEST_SEARCH {
        let limit = Limit::Length(LONGEST_SEARCH);
        return Err(refused("search", Error::with_limit(Code::TooLong, limit)));
    }

    let mut filters = Vec::new();
    match all.get("filters") {
        None | Some(Value::Null) => {}
        Some(Value::Object(all)) => {
            for (name, value) in all {
                let column = column(name).filter(|one| one.is_filtered());
                let filter = column.and_then(|one| Some((one.id(), read_filter(one, value)?)));
                let filter = filter.ok_or_else(|| wrong("filters"))?;
                if !filter.1.is_empty() {
                    filters.push(filter);
                }
            }
        }
        Some(_) => return Err(wrong("filters")),
    }

    let mut sort: Vec<(&'static str, Order)> = Vec::new();
    match all.get("sort") {
        None | Some(Value::Null) => {}
        Some(Value::Array(all)) => {
            for one in all {
                let order = match one[1].as_str() {
                    Some("up") => Some(Order::Up),
                    Some("down") => Some(Order::Down),
                    _ => None,
                };
                let column = one[0].as_str().and_then(column);
                let column = column.filter(|one| one.is_sortable()).map(Column::id);
                let (Some(column), Some(order)) = (column, order) else {
                    return Err(wrong("sort"));
                };
                if sort.iter().any(|(one, _)| *one == column) {
                    return Err(wrong("sort"));
                }
                sort.push((column, order));
            }
        }
        Some(_) => return Err(wrong("sort")),
    }

    let (skip, size) = (count("skip", 0)?, count("size", table.size())?);
    let largest = table.sizes().iter().copied().max().unwrap_or(0);
    if !(1..=largest).contains(&size) {
        return Err(wrong("size"));
    }
    Ok(Query {
        search: search.to_owned(),
        filters,
        sort,
        skip,
        size,
    })
}

fn refused(name: &str, error: Error) -> Fault {
    Fault::new(Kind::InvalidInput).field(name, error)
}

fn read_filter(column: &Column, value: &Value) -> Option<Filter> {
    fn limit<T>(value: &Value, read: impl Fn(&Value) -> Option<T>) -> Option<Option<T>> {
        if value.is_null() {
            Some(None)
        } else {
            read(value).map(Some)
        }
    }
    match column.kind() {
        ColumnKind::Choice => {
            let all = value.as_array().filter(|all| all.len() <= MOST_CHOSEN)?;
            let all = all.iter().map(|one| one.as_str().map(str::to_owned));
            all.collect::<Option<_>>().map(Filter::OneOf)
        }
        _ if !value.is_object() => None,
        kind if kind.is_day() => {
            let day = |one: &Value| one.as_str()?.parse().ok();
            let (first, last) = (limit(&value["first"], day)?, limit(&value["last"], day)?);
            Some(Filter::Days(first, last))
        }
        kind if kind.is_number() => {
            let first = limit(&value["first"], Value::as_i64)?;
            Some(Filter::Between(
                first,
                limit(&value["last"], Value::as_i64)?,
            ))
        }
        _ => None,
    }
}

/// Sunucuda bir sayfayı yazıya çevirir. Değerler sütunun adıyla yazılır; yeni sütun eklenince eski
/// sürümdeki ekran çalışmayı sürdürür.\
/// Turns a page into text on the server. Values are written with the name of the column; when a
/// column is added, a screen of an older version goes on working.
#[must_use]
pub fn write_answer(answer: &Answer, table: &Table) -> String {
    let names = names(table);
    let rows = answer.rows.iter().map(|row| {
        let cells = names.iter().zip(&row.cells);
        let cells = cells.filter(|(_, cell)| **cell != Cell::Empty);
        let cells = cells.map(|(column, cell)| (column.id().to_owned(), write_cell(cell)));
        json!({ "id": row.id, "cells": cells.collect::<Map<_, _>>() })
    });
    let (total, exact) = match answer.total {
        Total::Exact(count) => (count, true),
        Total::Over(count) => (count, false),
    };
    json!({
        "rows": rows.collect::<Value>(),
        "total": total,
        "exact": exact,
        "more": answer.more,
    })
    .to_string()
}

/// Ekranda sunucudan gelen sayfayı okur.\
/// Reads the page that came from the server on the screen.
///
/// # Errors
///
/// Yazı bir sayfa değilse; hata `unexpected` türündedir.\
/// If the text is not a page; the fault is of the kind `unexpected`.
///
/// ```
/// use turevia_api::{read_answer, write_answer};
/// use turevia_data::{Answer, Cell, Column, Row, Table, Total};
///
/// let table = Table::new([Column::text("name"), Column::choice("city")]);
/// let row = Row::new("7", [Cell::from("Ada"), Cell::choice("konya", "Konya")]);
/// let answer = Answer { rows: vec![row], total: Total::Over(1_000), more: true };
/// assert_eq!(read_answer(&write_answer(&answer, &table), &table).unwrap(), answer);
/// ```
pub fn read_answer(text: &str, table: &Table) -> Result<Answer, Fault> {
    let all = serde_json::from_str::<Value>(text).unwrap_or_default();
    read_page(&all, table).ok_or_else(|| Fault::new(Kind::Unexpected))
}

fn read_page(all: &Value, table: &Table) -> Option<Answer> {
    let columns = names(table);
    let rows = all["rows"].as_array()?.iter().map(|row| {
        let cells = columns.iter();
        let cells = cells.map(|column| read_cell(column.kind(), &row["cells"][column.id()]));
        Some(Row::new(row["id"].as_str()?, cells))
    });
    let total = usize::try_from(all["total"].as_u64()?).ok()?;
    Some(Answer {
        rows: rows.collect::<Option<_>>()?,
        total: match all["exact"].as_bool() {
            Some(false) => Total::Over(total),
            _ => Total::Exact(total),
        },
        more: all["more"].as_bool()?,
    })
}

/// Sütunlar tanımlandıkları sırayla; kullanıcının değiştirdiği sıra satırı etkilemez.\
/// The columns in the order in which they were defined; the order changed by the user does not affect
/// a row.
fn names(table: &Table) -> Vec<Column> {
    table.defined().to_vec()
}

fn write_cell(cell: &Cell) -> Value {
    match cell {
        Cell::Text(text) => text.as_str().into(),
        Cell::Choice(id, label) => json!([id, label]),
        Cell::Number(value) => (*value).into(),
        Cell::Date(day) => day.to_string().into(),
        Cell::Time(time) => time.to_string().into(),
        Cell::DateTime(moment) => moment.to_string().into(),
        Cell::On => true.into(),
        _ => Value::Null,
    }
}

/// Türüne uymayan değer boş sayılır.\
/// A value that does not fit its kind counts as empty.
fn read_cell(kind: ColumnKind, value: &Value) -> Cell {
    let text = value.as_str();
    let cell = match kind {
        ColumnKind::Choice => {
            let pair = value[0].as_str().zip(value[1].as_str());
            pair.map(|(id, label)| Cell::choice(id, label))
        }
        ColumnKind::Number(_) | ColumnKind::Money(_) => value.as_i64().map(Cell::Number),
        ColumnKind::Date => text.and_then(|text| text.parse::<Date>().ok().map(Cell::Date)),
        ColumnKind::Time => text.and_then(|text| text.parse::<Time>().ok().map(Cell::Time)),
        ColumnKind::DateTime => {
            text.and_then(|text| text.parse::<DateTime>().ok().map(Cell::DateTime))
        }
        ColumnKind::Switch => (value == &Value::Bool(true)).then_some(Cell::On),
        _ => text.map(Cell::from),
    };
    cell.unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use turevia_locale::Currency;

    use super::*;

    fn table() -> Table {
        Table::new([
            Column::text("name"),
            Column::choice("city").filtered(),
            Column::money("limit", Currency::LIRA).filtered(),
            Column::date("joined").filtered(),
            Column::time("opens").unsorted(),
            Column::date_time("seen"),
        ])
        .with_sizes([10, 50])
    }

    /// Neden: ekranın sorduğu ile sunucunun okuduğu ayrı olursa kullanıcı başka kayıtlar görür. Nasıl:
    /// her tür filtre, iki sıralama ve ikinci sayfa yazılıp geri okunur.\
    /// Why: if what the screen asks differs from what the server reads, the user sees other records.
    /// How: each kind of filter, two sortings and the second page are written and read back.
    #[test]
    fn a_query_is_read_back_as_it_was() {
        let mut table = table();
        table.search("Ö \"ç\" %");
        table.toggle_choice("city", "konya");
        table.toggle_choice("city", "izmir");
        table.set_filter("limit", Filter::Between(Some(i64::MIN), None));
        table.set_filter("joined", Filter::Days(None, Date::new(2026, 2, 28)));
        table.press_heading("limit", true);
        table.press_heading("name", true);
        table.press_heading("name", true);
        table.open_page(3);
        let read = read_query(&write_query(&table.query()), &table).unwrap();
        let mut asked = table.query();
        asked.filters.sort_by_key(|(name, _)| *name);
        assert_eq!(read, asked);
        let empty = read_query("{}", &super::tests::table()).unwrap();
        assert_eq!((empty.skip, empty.size), (0, 10));
    }

    /// Neden: soru dışarıdan gelir; bildirilmeyen sütun saklanan bilgiyi ele verir, sınırsız sayfa
    /// sunucuyu yorar. Nasıl: izin verilmeyen sorular tek tek okunur ve hatanın yerine bakılır.\
    /// Why: a query comes from outside; a column that is not declared gives away hidden information and
    /// a page without a limit tires the server. How: queries that are not allowed are read one by one
    /// and the place of the error is checked.
    #[test]
    fn what_is_not_declared_is_refused() {
        let long = format!(r#"{{"search":"{}"}}"#, "a".repeat(LONGEST_SEARCH + 1));
        let many = vec!["a"; MOST_CHOSEN + 1];
        let many = json!({ "filters": { "city": many } }).to_string();
        let wrong = [
            ("", "query"),
            ("[]", "query"),
            (r#"{"search":5}"#, "search"),
            (&long, "search"),
            (r#"{"filters":{"password":["a"]}}"#, "filters"),
            (r#"{"filters":{"name":["a"]}}"#, "filters"),
            (r#"{"filters":{"city":{"first":1}}}"#, "filters"),
            (r#"{"filters":{"limit":["1"]}}"#, "filters"),
            (r#"{"filters":{"limit":{"first":"1"}}}"#, "filters"),
            (
                r#"{"filters":{"joined":{"first":"2026-02-30"}}}"#,
                "filters",
            ),
            (r#"{"filters":["city"]}"#, "filters"),
            (&many, "filters"),
            (r#"{"sort":[["password","up"]]}"#, "sort"),
            (r#"{"sort":[["opens","up"]]}"#, "sort"),
            (r#"{"sort":[["name","UP"]]}"#, "sort"),
            (r#"{"sort":[["name","up"],["name","down"]]}"#, "sort"),
            (r#"{"sort":"name"}"#, "sort"),
            (r#"{"size":0}"#, "size"),
            (r#"{"size":51}"#, "size"),
            (r#"{"skip":-1}"#, "skip"),
        ];
        for (text, place) in wrong {
            let fault = read_query(text, &table()).unwrap_err();
            assert_eq!(fault.kind, Kind::InvalidInput);
            assert_eq!(fault.fields[0].0, place, "{text}");
        }
    }

    /// Neden: eski sürümdeki ekran yeni sütunu tanımaz, kullanıcı da sütunların yerini değiştirir; iki
    /// durumda da değerler yerinde kalmalıdır. Nasıl: her tür hücre yazılır, sütunu taşınmış tabloyla
    /// ve eksik sütunlu tabloyla okunur.\
    /// Why: a screen of an older version does not know a new column, and the user moves columns; the
    /// values must stay in place in both. How: each kind of cell is written and read with a table whose
    /// column was moved and with one that lacks a column.
    #[test]
    fn a_page_is_read_by_the_names_of_its_columns() {
        let day = Date::new(2026, 1, 2).unwrap();
        let time = Time::new(9, 5).unwrap();
        let cells = [
            Cell::from("Ada"),
            Cell::choice("konya", "Konya"),
            Cell::from(-1_250),
            Cell::from(day),
            Cell::from(time),
            Cell::from(DateTime::new(day, time)),
        ];
        let rows = vec![Row::new("1", cells), Row::new("2", vec![Cell::Empty; 6])];
        let answer = Answer {
            rows,
            total: Total::Exact(2),
            more: false,
        };
        let text = write_answer(&answer, &table());
        let mut moved = table();
        moved.move_column("seen", -4);
        assert_eq!(read_answer(&text, &moved).unwrap(), answer);

        let old = Table::new([
            Column::text("name"),
            Column::date("joined"),
            Column::text("new"),
        ]);
        let read = read_answer(&text, &old).unwrap();
        assert_eq!(
            read.rows[0].cells,
            [Cell::from("Ada"), Cell::from(day), Cell::Empty]
        );
        for broken in [
            "",
            "<html>",
            "{}",
            r#"{"rows":[{}],"total":1,"more":false}"#,
        ] {
            let fault = read_answer(broken, &old).unwrap_err();
            assert_eq!(fault.kind, Kind::Unexpected);
        }
    }
}
