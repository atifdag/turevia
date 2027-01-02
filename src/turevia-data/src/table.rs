use std::collections::BTreeSet;
use std::ops::Range;

use turevia_locale::{Locale, search};

use crate::cell::{Place, compare};
use crate::{Cell, Column, ColumnKind, Filter, Row};

/// Sıralamanın yönü.\
/// The direction of sorting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Order {
    /// Küçükten büyüğe.\
    /// Ascending.
    Up,
    /// Büyükten küçüğe.\
    /// Descending.
    Down,
}

/// Sunucuya sorulacak bilgi: ne aranıyor, nasıl sıralanıyor ve hangi sayfa isteniyor.\
/// What to ask the server: what is searched, how it is sorted and which page is wanted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    /// Arama kutusundaki yazı.\
    /// The text in the search box.
    pub search: String,
    /// Değeri seçilmiş filtreler.\
    /// The filters with a chosen value.
    pub filters: Vec<(&'static str, Filter)>,
    /// Sıralanan sütunlar, önceliğe göre.\
    /// The sorted columns, by priority.
    pub sort: Vec<(&'static str, Order)>,
    /// İstenen sayfanın ilk kaydından önceki kayıtların sayısı.\
    /// The number of records before the first one of the wanted page.
    pub skip: usize,
    /// Sayfadaki kayıt sayısı.\
    /// The number of records on a page.
    pub size: usize,
}

/// Kullanıcının tablodaki seçimleri: arama, filtre, sıralama, sayfa, seçilen satırlar ve sütun
/// ayarları. Kayıtlar uygulamadadır.\
/// The user's choices in a table: search, filters, sorting, page, chosen rows and column settings.
/// The records belong to the app.
///
/// Sayfa çevirme, satır seçme ve sütun gizleme de burada tutulur. [`layout`](Self::layout) sütun
/// ayarlarını kısa bir yazıya çevirir; uygulama onu saklar ve sonraki açılışta
/// [`set_layout`](Self::set_layout) ile geri verir.\
/// Turning pages, choosing rows and hiding columns are kept here too. [`layout`](Self::layout)
/// turns the column settings into a short text; the app stores it and gives it back with
/// [`set_layout`](Self::set_layout) at the next start.
///
/// Kayıtlar sunucudaysa hepsini indirmek gerekmez: [`query`](Self::query) sunucuya ne
/// sorulacağını söyler, [`Remote`](crate::Remote) gelen yanıtı ve bekleyen soruyu tutar.\
/// If the records are on a server there is no need to download them all: [`query`](Self::query)
/// says what to ask the server, and [`Remote`](crate::Remote) keeps the answer that came and the
/// query that is waiting.
///
/// ```
/// use turevia_data::{Column, Table};
///
/// let mut table = Table::new([Column::text("name"), Column::number("orders", 0)]).with_sizes([10, 50]);
/// table.search("ada");
/// table.open_page(2);
///
/// let query = table.query();
/// assert_eq!(query.search, "ada");
/// assert_eq!((query.skip, query.size), (20, 10));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    /// Tanımlandıkları sırayla.\
    /// In the order in which they were defined.
    columns: Vec<Column>,
    /// Ekrandaki sırayla.\
    /// In the order on the screen.
    layout: Vec<Spot>,
    search: String,
    filters: Vec<(&'static str, Filter)>,
    sort: Vec<(&'static str, Order)>,
    sizes: Vec<usize>,
    size: usize,
    page: usize,
    picked: BTreeSet<String>,
    last_picked: Option<String>,
}

/// Bir sütunun ekrandaki yeri.\
/// The place of a column on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Spot {
    column: usize,
    visible: bool,
    width: Option<u32>,
}

impl Table {
    /// Verilen sütunlarla tablo. İlk sütun satırın adıdır; gizlenmez ve yeri değişmez.\
    /// A table with the given columns. The first one is the name of the row; it is never hidden or
    /// moved.
    ///
    /// # Panics
    ///
    /// Sütun yoksa veya iki sütun aynı adı taşıyorsa durur.\
    /// Stops if there is no column or two columns have the same name.
    #[must_use]
    pub fn new(columns: impl IntoIterator<Item = Column>) -> Self {
        let columns: Vec<Column> = columns.into_iter().collect();
        assert!(!columns.is_empty(), "tabloda en az bir sütun olmalıdır");
        let names: BTreeSet<_> = columns.iter().map(Column::id).collect();
        assert_eq!(names.len(), columns.len(), "sütun adları tek olmalıdır");
        let layout = columns.iter().enumerate().map(|(index, column)| Spot {
            column: index,
            visible: index == 0 || !column.starts_hidden(),
            width: None,
        });
        Self {
            layout: layout.collect(),
            columns,
            search: String::new(),
            filters: Vec::new(),
            sort: Vec::new(),
            sizes: vec![10, 25, 50, 100],
            size: 25,
            page: 0,
            picked: BTreeSet::new(),
            last_picked: None,
        }
    }

    /// Sayfadaki satır sayısının seçenekleri; ilki başlangıçtır.\
    /// The options for the number of rows on a page; the first one is the start.
    ///
    /// # Panics
    ///
    /// Seçenek yoksa veya sıfırsa durur.\
    /// Stops if there is no option or one of them is zero.
    #[must_use]
    pub fn with_sizes(mut self, sizes: impl IntoIterator<Item = usize>) -> Self {
        self.sizes = sizes.into_iter().collect();
        assert!(
            self.sizes.iter().min().is_some_and(|size| *size > 0),
            "sayfada en az bir satır olmalıdır"
        );
        self.size = self.sizes[0];
        self
    }

    fn column(&self, id: &str) -> Option<&Column> {
        self.columns.iter().find(|column| column.id() == id)
    }

    // Sütunlar.
    // Columns.

    /// Bütün sütunlar, tanımlandıkları sırayla; satırın değerleri de bu sıradadır.\
    /// All columns, in the order in which they were defined; the values of a row are in this order too.
    #[must_use]
    pub fn defined(&self) -> &[Column] {
        &self.columns
    }

    /// Bütün sütunlar, ekrandaki sırayla.\
    /// All columns, in the order on the screen.
    pub fn columns(&self) -> impl Iterator<Item = &Column> {
        self.layout.iter().map(|place| &self.columns[place.column])
    }

    /// Görünen sütunlar ve satırın içindeki yerleri, ekrandaki sırayla.\
    /// The visible columns and their places in a row, in the order on the screen.
    pub fn visible(&self) -> impl Iterator<Item = (usize, &Column)> {
        let visible = self.layout.iter().filter(|place| place.visible);
        visible.map(|place| (place.column, &self.columns[place.column]))
    }

    fn place(&self, id: &str) -> Option<usize> {
        self.columns().position(|column| column.id() == id)
    }

    /// Sütun görünüyor mu?\
    /// Is the column visible?
    #[must_use]
    pub fn is_visible(&self, id: &str) -> bool {
        self.place(id).is_some_and(|at| self.layout[at].visible)
    }

    /// Sütunu gizler veya gösterir. İlk sütun gizlenmez.\
    /// Hides or shows the column. The first column is not hidden.
    pub fn show_column(&mut self, id: &str, visible: bool) {
        if let Some(at @ 1..) = self.place(id) {
            self.layout[at].visible = visible;
        }
    }

    /// Sütunu verilen kadar sona, eksi sayıda başa doğru taşır. İlk sütunun önüne geçmez.\
    /// Moves the column towards the end by the given number, towards the start if it is negative.
    /// It does not pass the first column.
    pub fn move_column(&mut self, id: &str, by: isize) {
        if let Some(at @ 1..) = self.place(id) {
            let to = at.saturating_add_signed(by).clamp(1, self.layout.len() - 1);
            let place = self.layout.remove(at);
            self.layout.insert(to, place);
        }
    }

    /// Kullanıcının verdiği genişlik.\
    /// The width given by the user.
    #[must_use]
    pub fn width(&self, id: &str) -> Option<u32> {
        self.layout[self.place(id)?].width
    }

    /// Genişliği değiştirir; `None` kendi genişliğine döndürür.\
    /// Changes the width; `None` returns it to its own width.
    pub fn set_width(&mut self, id: &str, width: Option<u32>) {
        if let Some(at) = self.place(id) {
            self.layout[at].width = width;
        }
    }

    /// Sütun ayarları ve sayfadaki satır sayısı, saklanacak tek satır yazı olarak.\
    /// The column settings and the number of rows on a page, as one line of text to keep.
    #[must_use]
    pub fn layout(&self) -> String {
        let columns = self.layout.iter().map(|place| {
            let hidden = if place.visible { "" } else { "-" };
            let width = place.width.map_or_else(String::new, |w| format!("={w}"));
            format!(";{hidden}{}{width}", self.columns[place.column].id())
        });
        self.size.to_string() + &columns.collect::<String>()
    }

    /// `layout` ile alınan yazıyı geri okur. Tanınmayan sütun yok sayılır, yazıda bulunmayan sütun
    /// kendi yerinde görünür.\
    /// Reads back the text taken with `layout`. An unknown column is ignored and one that is not
    /// in the text appears in its own place.
    pub fn set_layout(&mut self, text: &str) {
        let mut parts = text.split(';');
        let size = parts.next().and_then(|size| size.parse().ok());
        if let Some(size) = size {
            self.set_size(size);
        }
        let mut layout: Vec<Spot> = Vec::new();
        for part in parts {
            let (id, width) = part.split_once('=').unwrap_or((part, ""));
            let shown = id.strip_prefix('-');
            let id = shown.unwrap_or(id);
            let column = self.columns.iter().position(|column| column.id() == id);
            if let Some(column) = column
                && layout.iter().all(|place| place.column != column)
            {
                layout.push(Spot {
                    column,
                    visible: column == 0 || shown.is_none(),
                    width: width.parse().ok(),
                });
            }
        }
        for (column, own) in self.columns.iter().enumerate() {
            if layout.iter().any(|place| place.column == column) {
                continue;
            }
            let before = layout.iter().position(|place| place.column + 1 == column);
            let new = Spot {
                column,
                visible: column == 0 || !own.starts_hidden(),
                width: None,
            };
            layout.insert(before.map_or(layout.len(), |at| at + 1), new);
        }
        layout.sort_by_key(|place| place.column != 0);
        self.layout = layout;
    }

    // Sıralama.
    // Sorting.

    /// Başlığa basış: sıralar, yönü çevirir, üçüncüsünde sıralamadan çıkarır. `add` öteki
    /// sütunların sıralamasını korur.\
    /// A press on the heading: sorts, turns the direction, and the third time takes it out of the
    /// sorting. `add` keeps the sorting of the other columns.
    pub fn press_heading(&mut self, id: &str, add: bool) {
        let Some(column) = self.column(id).copied().filter(Column::is_sortable) else {
            return;
        };
        let next = match self.order(id) {
            None => Some(Order::Up),
            Some(Order::Up) => Some(Order::Down),
            Some(Order::Down) => None,
        };
        let at = self.sort.iter().position(|(one, _)| *one == column.id());
        match (at, next) {
            (Some(at), Some(next)) => self.sort[at].1 = next,
            (Some(at), None) => drop(self.sort.remove(at)),
            (None, next) => self.sort.extend(next.map(|next| (column.id(), next))),
        }
        if !add {
            self.sort.retain(|(one, _)| *one == column.id());
        }
        self.page = 0;
    }

    /// Sütunun sıralama yönü.\
    /// The direction in which the column is sorted.
    #[must_use]
    pub fn order(&self, id: &str) -> Option<Order> {
        let found = self.sort.iter().find(|(one, _)| *one == id);
        found.map(|(_, order)| *order)
    }

    /// Birden çok sütun sıralıyken sütunun önceliği, birden başlayarak.\
    /// The priority of the column when several are sorted, starting from one.
    #[must_use]
    pub fn rank(&self, id: &str) -> Option<usize> {
        let at = self.sort.iter().position(|(one, _)| *one == id)?;
        (self.sort.len() > 1).then_some(at + 1)
    }

    // Arama ve filtre.
    // Search and filters.

    /// Arama kutusundaki yazı.\
    /// The text in the search box.
    #[must_use]
    pub fn searched(&self) -> &str {
        &self.search
    }

    /// Arama kutusuna yazılanı işler.\
    /// Handles what is typed into the search box.
    pub fn search(&mut self, text: impl Into<String>) {
        self.search = text.into();
        self.page = 0;
    }

    /// Çubuktaki filtreler, eklendikleri sırayla.\
    /// The filters in the bar, in the order in which they were added.
    #[must_use]
    pub fn filters(&self) -> &[(&'static str, Filter)] {
        &self.filters
    }

    /// Sütunun filtresi.\
    /// The filter of the column.
    #[must_use]
    pub fn filter(&self, id: &str) -> Option<&Filter> {
        let found = self.filters.iter().find(|(one, _)| *one == id);
        found.map(|(_, filter)| filter)
    }

    /// Çubuğa değeri seçilmemiş filtre ekler. Zaten varsa dokunmaz.\
    /// Adds a filter without a chosen value to the bar. Leaves it alone if it is already there.
    pub fn add_filter(&mut self, id: &str) {
        let column = self.column(id).copied().filter(Column::is_filtered);
        if let (Some(column), None) = (column, self.filter(id)) {
            let empty = Filter::empty(column.kind());
            self.filters.push((column.id(), empty));
        }
    }

    /// Filtrenin değerini değiştirir; çubukta yoksa ekler.\
    /// Changes the value of the filter; adds it if it is not in the bar.
    pub fn set_filter(&mut self, id: &str, filter: Filter) {
        self.add_filter(id);
        if let Some(own) = self.filters.iter_mut().find(|(one, _)| *one == id)
            && own.1 != filter
        {
            own.1 = filter;
            self.page = 0;
        }
    }

    /// Seçeneği filtreye ekler veya çıkarır.\
    /// Adds the option to the filter or takes it out.
    pub fn toggle_choice(&mut self, id: &str, choice: &str) {
        self.add_filter(id);
        let Some(Filter::OneOf(chosen)) = self.filter(id) else {
            return;
        };
        let mut chosen = chosen.clone();
        match chosen.iter().position(|one| one == choice) {
            Some(at) => drop(chosen.remove(at)),
            None => chosen.push(choice.to_owned()),
        }
        self.set_filter(id, Filter::OneOf(chosen));
    }

    /// Filtreyi çubuktan kaldırır.\
    /// Removes the filter from the bar.
    pub fn remove_filter(&mut self, id: &str) {
        self.filters.retain(|(one, _)| *one != id);
        self.page = 0;
    }

    /// Aramayı ve bütün filtreleri kaldırır.\
    /// Removes the search and all filters.
    pub fn clear_filters(&mut self) {
        self.filters.clear();
        self.search(String::new());
    }

    /// Arama veya değeri seçilmiş filtre var mı?\
    /// Is there a search or a filter with a chosen value?
    #[must_use]
    pub fn is_filtered(&self) -> bool {
        !self.search.trim().is_empty() || self.filters.iter().any(|(_, one)| !one.is_empty())
    }

    // Sayfalar.
    // Pages.

    /// Sayfadaki satır sayısının seçenekleri.\
    /// The options for the number of rows on a page.
    #[must_use]
    pub fn sizes(&self) -> &[usize] {
        &self.sizes
    }

    /// Sayfadaki satır sayısı.\
    /// The number of rows on a page.
    #[must_use]
    pub fn size(&self) -> usize {
        self.size
    }

    /// Sayfadaki satır sayısını değiştirir; seçeneklerde yoksa dokunmaz.\
    /// Changes the number of rows on a page; leaves it alone if it is not one of the options.
    pub fn set_size(&mut self, size: usize) {
        if self.sizes.contains(&size) && self.size != size {
            self.size = size;
            self.page = 0;
        }
    }

    /// Kayıt sayısına göre sayfa sayısı; en az birdir.\
    /// The number of pages for the number of records; at least one.
    #[must_use]
    pub fn pages(&self, total: usize) -> usize {
        total.div_ceil(self.size).max(1)
    }

    /// Açık sayfa, sıfırdan başlayarak. Kayıt azaldıysa kalan son sayfadır.\
    /// The open page, starting from zero. If there are fewer records now, it is the last one left.
    #[must_use]
    pub fn page(&self, total: usize) -> usize {
        self.page.min(self.pages(total) - 1)
    }

    /// Verilen sayfayı açar.\
    /// Opens the given page.
    pub fn open_page(&mut self, page: usize) {
        self.page = page;
    }

    /// Açık sayfadaki kayıtların yerleri.\
    /// The places of the records on the open page.
    #[must_use]
    pub fn range(&self, total: usize) -> Range<usize> {
        let first = self.page(total) * self.size;
        first..(first + self.size).min(total)
    }

    /// Sunucuya sorulacak bilgi.\
    /// What to ask the server.
    #[must_use]
    pub fn query(&self) -> Query {
        let filters = self.filters.iter().filter(|(_, filter)| !filter.is_empty());
        Query {
            search: self.search.trim().to_owned(),
            filters: filters.cloned().collect(),
            sort: self.sort.clone(),
            skip: self.page * self.size,
            size: self.size,
        }
    }

    // Seçim.
    // Selection.

    /// Seçilen satırların kısa adları.\
    /// The short names of the chosen rows.
    pub fn picked(&self) -> impl ExactSizeIterator<Item = &str> {
        self.picked.iter().map(String::as_str)
    }

    /// Satır seçili mi?\
    /// Is the row chosen?
    #[must_use]
    pub fn is_picked(&self, id: &str) -> bool {
        self.picked.contains(id)
    }

    /// Satırı seçer veya bırakır. `range` son basılandan bu satıra kadar olanları seçer; `open`
    /// açık sayfadaki satırlardır.\
    /// Chooses the row or lets it go. `range` chooses the rows from the last pressed one to this
    /// one; `open` are the rows on the open page.
    pub fn pick(&mut self, id: &str, range: bool, open: &[&str]) {
        let at = |id: &str| open.iter().position(|one| *one == id);
        let last = self.last_picked.as_deref().filter(|_| range).and_then(at);
        if let (Some(from), Some(to)) = (last, at(id)) {
            let between = &open[from.min(to)..=from.max(to)];
            self.picked
                .extend(between.iter().map(|id| (*id).to_owned()));
        } else if !self.picked.remove(id) {
            self.picked.insert(id.to_owned());
        }
        self.last_picked = Some(id.to_owned());
    }

    /// Açık sayfanın hepsi seçiliyse `Some(true)`, hiçbiri seçili değilse `Some(false)`, bir
    /// bölümü seçiliyse `None`.\
    /// `Some(true)` if the whole open page is chosen, `Some(false)` if none of it is and `None` if
    /// a part of it is.
    #[must_use]
    pub fn is_page_picked(&self, open: &[&str]) -> Option<bool> {
        let count = open.iter().filter(|id| self.is_picked(id)).count();
        match count {
            0 => Some(false),
            _ if count == open.len() => Some(true),
            _ => None,
        }
    }

    /// Açık sayfanın hepsini seçer; hepsi seçiliyse bırakır.\
    /// Chooses the whole open page; lets it go if all of it is chosen.
    pub fn pick_page(&mut self, open: &[&str]) {
        let all = self.is_page_picked(open) == Some(true);
        for id in open {
            if all {
                self.picked.remove(*id);
            } else {
                self.picked.insert((*id).to_owned());
            }
        }
    }

    /// Bütün seçimi bırakır.\
    /// Lets the whole selection go.
    pub fn clear_picked(&mut self) {
        self.picked.clear();
        self.last_picked = None;
    }

    // Kayıtlar.
    // Records.

    /// Aramadan ve filtrelerden geçen kayıtların sıralanmış yerleri. Eşit kayıtların yeri
    /// değişmez.\
    /// The sorted places of the records that pass the search and the filters. Equal records keep
    /// their places.
    #[must_use]
    pub fn found(&self, rows: &[Row], locale: &Locale) -> Vec<usize> {
        let index = |id: &str| self.columns.iter().position(|column| column.id() == id);
        let filters: Vec<_> = self
            .filters
            .iter()
            .filter_map(|(id, filter)| Some((index(id)?, filter)))
            .collect();
        let query = self.search.trim();
        let passes = |row: &Row| {
            let own = |at: usize| row.cells.get(at).unwrap_or(&Cell::Empty);
            filters.iter().all(|(at, filter)| filter.passes(own(*at)))
                && (query.is_empty() || self.holds(row, query, locale))
        };
        let mut found: Vec<usize> = (0..rows.len()).filter(|at| passes(&rows[*at])).collect();

        let sort: Vec<_> = self
            .sort
            .iter()
            .filter_map(|(id, order)| Some((index(id)?, *order == Order::Down)))
            .collect();
        if !sort.is_empty() {
            let mut keyed: Vec<(Vec<Option<Place>>, usize)> = found
                .into_iter()
                .map(|at| {
                    let key = |(cell, _): &(usize, bool)| rows[at].cells.get(*cell)?.place(locale);
                    (sort.iter().map(key).collect(), at)
                })
                .collect();
            keyed.sort_by(|(one, _), (other, _)| {
                let pairs = one.iter().zip(other).zip(&sort);
                pairs
                    .map(|((one, other), (_, down))| compare(one.as_ref(), other.as_ref(), *down))
                    .find(|order| order.is_ne())
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            found = keyed.into_iter().map(|(_, at)| at).collect();
        }
        found
    }

    fn holds(&self, row: &Row, query: &str, locale: &Locale) -> bool {
        row.cells.iter().enumerate().any(|(at, cell)| {
            let kind = self.columns.get(at).map_or(ColumnKind::Text, Column::kind);
            search::find(&cell.format(kind, locale), query).is_some()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use turevia_locale::Date;

    const TR: Locale = Locale::TURKISH;

    fn table() -> Table {
        Table::new([
            Column::text("name"),
            Column::choice("city").filtered(),
            Column::number("orders", 0).filtered(),
            Column::date("joined").filtered().hidden(),
        ])
    }

    fn rows() -> Vec<Row> {
        let row = |id: &str, name: &str, city: (&str, &str), orders: Option<i64>, day| {
            let city = Cell::choice(city.0, city.1);
            Row::new(
                id,
                [
                    name.into(),
                    city,
                    orders.into(),
                    Date::new(2026, 5, day).into(),
                ],
            )
        };
        let (konya, izmir) = (("konya", "Konya"), ("izmir", "İzmir"));
        vec![
            row("1", "Işık", konya, Some(1_250), 3),
            row("2", "Çınar", izmir, None, 9),
            row("3", "Cem", konya, Some(8), 21),
            row("4", "Ada", izmir, Some(8), 30),
        ]
    }

    #[track_caller]
    fn check(table: &Table, ids: &str) {
        let rows = rows();
        let found = table.found(&rows, &TR);
        let found: Vec<_> = found.iter().map(|at| rows[*at].id.as_str()).collect();
        assert_eq!(found.join(" "), ids);
    }

    /// Neyi: başlığa basınca sıralamanın değişmesi, dönmesi ve kalkması; boş hücrelerin hep sonda
    /// kalması. Niçin: boşlar başa gelirse kullanıcı aradığı en küçük değeri göremez. Nasıl: tek ve
    /// birlikte iki sütunla sıralanır, her adımda satır sırası okunur.
    /// What: pressing a heading sorts, turns and lets go, and empty cells always stay last. Why: if
    /// the empty ones came first, the user would not see the smallest value looked for. How: rows
    /// are sorted by one column and by two together, and their order is read at every step.
    #[test]
    fn a_heading_sorts_turns_and_lets_go_and_empty_cells_stay_last() {
        let mut table = table();
        check(&table, "1 2 3 4");
        table.press_heading("name", false);
        check(&table, "4 3 2 1");
        table.press_heading("orders", false);
        assert_eq!((table.order("name"), table.rank("orders")), (None, None));
        check(&table, "3 4 1 2");
        table.press_heading("orders", false);
        check(&table, "1 3 4 2");
        table.press_heading("name", true);
        assert_eq!(
            (table.rank("orders"), table.rank("name")),
            (Some(1), Some(2))
        );
        check(&table, "1 4 3 2");
        table.press_heading("orders", true);
        assert_eq!(table.rank("name"), None);
        check(&table, "4 3 2 1");
    }

    /// Neyi: aramanın ve süzgeçlerin birlikte çalışması. Niçin: biri ötekini ezerse listede
    /// aranmayan kayıtlar görünür. Nasıl: yazı, seçim, sayı aralığı ve gün eklenip kaldırılır; her
    /// adımda kalan satırlar okunur.
    /// What: the search and the filters work together. Why: if one replaced the other, records that
    /// were not looked for would be listed. How: text, choices, a number range and a day are added
    /// and removed, and the remaining rows are read at every step.
    #[test]
    fn search_and_filters_work_together() {
        let mut table = table();
        table.search("1.250");
        check(&table, "1");
        table.search(" IZMIR ");
        check(&table, "2 4");
        table.toggle_choice("city", "konya");
        check(&table, "");
        table.search("");
        table.set_filter("orders", Filter::Between(None, Some(100)));
        check(&table, "3");
        table.toggle_choice("city", "konya");
        check(&table, "3 4");
        let first = Date::new(2026, 5, 30);
        table.set_filter("joined", Filter::Days(first, None));
        check(&table, "4");
        assert_eq!(table.filters().len(), 3);
        assert_eq!(table.query().filters.len(), 2);
        table.clear_filters();
        assert!(!table.is_filtered());
        check(&table, "1 2 3 4");
    }

    /// Neyi: sayfa boyu veya sıralama değişince ilk sayfaya dönülmesi, kayıt azalınca son sayfanın
    /// açılması. Niçin: yoksa kullanıcı boş bir sayfada kalır. Nasıl: olmayan sayfa istenir, boy ve
    /// sıralama değiştirilir.
    /// What: a new page size or order returns to the first page, and fewer records show the last
    /// page. Why: otherwise the user is left on an empty page. How: a page that does not exist is
    /// asked for, then the size and the order are changed.
    #[test]
    fn a_change_returns_to_the_first_page_and_fewer_records_show_the_last_page() {
        let mut table = table().with_sizes([2, 3]);
        table.open_page(4);
        assert_eq!((table.page(4), table.range(4)), (1, 2..4));
        assert_eq!((table.page(0), table.range(0)), (0, 0..0));
        table.set_size(3);
        assert_eq!((table.range(4), table.pages(4)), (0..3, 2));
        table.open_page(1);
        assert_eq!((table.range(4), table.query().skip), (3..4, 3));
        table.press_heading("name", false);
        assert_eq!(table.range(4), 0..3);
    }

    /// Neyi: satırların tek tek, aralık olarak ve sayfaca seçilmesi. Niçin: toplu silme bu seçime
    /// göre çalışır; fazladan seçilen satır da silinir. Nasıl: üç yol art arda denenir, seçilenler
    /// ve sayfa kutusunun durumu okunur.
    /// What: rows are chosen one by one, as a range and as a page. Why: deleting together works on
    /// this choice, and a row chosen by mistake is deleted too. How: the three ways are tried one
    /// after another; the chosen rows and the state of the page box are read.
    #[test]
    fn rows_are_chosen_one_by_one_as_a_range_and_as_a_page() {
        let mut table = table();
        let open = ["1", "2", "3", "4"];
        table.pick("2", false, &open);
        table.pick("4", true, &open);
        assert_eq!(table.picked().collect::<Vec<_>>(), ["2", "3", "4"]);
        assert_eq!(table.is_page_picked(&open), None);
        table.pick_page(&open);
        assert_eq!(table.is_page_picked(&open), Some(true));
        table.pick("1", false, &open);
        assert!(!table.is_picked("1"));
        table.pick_page(&["2", "3", "4"]);
        assert_eq!(table.picked().len(), 0);
        assert_eq!(table.is_page_picked(&[]), Some(false));
    }

    /// Neyi: sütun ayarlarının saklanıp geri okunması. Niçin: uygulamanın yeni sürümünde sütun
    /// eklenir veya kalkar; eski ayar tabloyu bozmamalıdır. Nasıl: ayar başka tabloda okunur, sonra
    /// eski ve bozuk ayarlar verilir.
    /// What: column settings are kept and read back. Why: a new version of the application adds or
    /// removes columns, and an old setting must not break the table. How: the setting is read in
    /// another table, then old and broken settings are given.
    #[test]
    fn column_settings_are_kept_and_survive_a_new_version() {
        let mut table = table();
        table.show_column("name", false);
        table.move_column("name", 2);
        table.move_column("orders", -5);
        table.show_column("city", false);
        table.set_width("name", Some(220));
        assert_eq!(table.layout(), "25;name=220;orders;-city;-joined");

        let mut other = super::tests::table();
        other.set_layout(&table.layout());
        assert_eq!(other, table);

        // Eski ayarda “gone” vardı, “orders” ise henüz yoktu.
        // The old setting had “gone” but not “orders” yet.
        other.set_layout("50;gone;joined;city=90;-name");
        assert_eq!(other.layout(), "50;name;joined;city=90;orders");
        other.set_layout("bozuk");
        assert_eq!(other.layout(), "50;name;city;orders;-joined");
    }
}
