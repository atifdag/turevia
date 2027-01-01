use std::fmt::Write;

/// Panonun sütun sayısı.\
/// The number of columns of the board.
pub const BOARD_COLUMNS: u16 = 12;

const TALLEST: u16 = 60;
const LOWEST: u16 = 6_000;

/// Panodaki bir kutunun yeri ve boyu; birimi sütun ve satırdır.\
/// The place and the size of a box on the board; the units are columns and rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tile {
    id: String,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    least: (u16, u16),
    folded: bool,
    hidden: bool,
}

impl Tile {
    /// Yeri ve boyu verilen kutu.\
    /// A box with the given place and size.
    pub fn new(id: impl Into<String>, x: u16, y: u16, width: u16, height: u16) -> Self {
        let tile = Self {
            id: id.into(),
            x,
            y,
            width,
            height,
            least: (2, 2),
            folded: false,
            hidden: false,
        };
        tile.fit()
    }

    /// Kutunun küçülebileceği en küçük boy; verilmezse iki sütun ve iki satırdır.\
    /// The smallest size the box can shrink to; two columns and two rows if it is not given.
    #[must_use]
    pub fn least(mut self, width: u16, height: u16) -> Self {
        self.least = (width.clamp(1, BOARD_COLUMNS), height.clamp(1, TALLEST));
        self.fit()
    }

    /// Kullanıcı ekleyene kadar gizli durur.\
    /// Stays hidden until the user adds it.
    #[must_use]
    pub const fn hidden(mut self) -> Self {
        self.hidden = true;
        self
    }

    fn fit(mut self) -> Self {
        self.width = self.width.clamp(self.least.0, BOARD_COLUMNS);
        self.height = self.height.clamp(self.least.1, TALLEST);
        self.x = self.x.min(BOARD_COLUMNS - self.width);
        self.y = self.y.min(LOWEST);
        self
    }

    /// Tek adı.\
    /// Its unique name.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Baştan ve üstten uzaklığı.\
    /// Its distance from the start and from the top.
    #[must_use]
    pub const fn place(&self) -> (u16, u16) {
        (self.x, self.y)
    }

    /// Eni ve boyu. Kapalı kutunun boyu bir satırdır.\
    /// Its width and height. A folded box is one row high.
    #[must_use]
    pub const fn size(&self) -> (u16, u16) {
        (self.width, if self.folded { 1 } else { self.height })
    }

    /// Yalnız başlığı mı görünüyor?\
    /// Is only its title seen?
    #[must_use]
    pub const fn is_folded(&self) -> bool {
        self.folded
    }

    /// Gizli mi?\
    /// Is it hidden?
    #[must_use]
    pub const fn is_hidden(&self) -> bool {
        self.hidden
    }

    const fn bottom(&self) -> u16 {
        self.y + self.size().1
    }

    const fn shares_column(&self, other: &Self) -> bool {
        self.x < other.x + other.width && other.x < self.x + self.width
    }

    const fn touches(&self, other: &Self) -> bool {
        self.shares_column(other) && self.y < other.bottom() && other.y < self.bottom()
    }
}

/// Kutunun tutulan kenarları; komşu iki kenar köşedir.\
/// The held edges of a box; two neighboring edges make a corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TileEdges {
    /// Baştaki kenar; Türkçede sol.\
    /// The start edge; the left one in English.
    pub start: bool,
    /// Sondaki kenar; Türkçede sağ.\
    /// The end edge; the right one in English.
    pub end: bool,
    /// Üst kenar.\
    /// The top edge.
    pub top: bool,
    /// Alt kenar.\
    /// The bottom edge.
    pub bottom: bool,
}

impl TileEdges {
    /// Dört kenar ve dört köşe.\
    /// The four edges and the four corners.
    pub const ALL: [Self; 8] = {
        const fn edges(start: bool, end: bool, top: bool, bottom: bool) -> TileEdges {
            TileEdges {
                start,
                end,
                top,
                bottom,
            }
        }
        [
            edges(true, false, false, false),
            edges(false, true, false, false),
            edges(false, false, true, false),
            edges(false, false, false, true),
            edges(true, false, true, false),
            edges(false, true, true, false),
            edges(true, false, false, true),
            edges(false, true, false, true),
        ]
    };
}

/// Kutunun tutulduğu yer.\
/// Where a box is held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileGrip {
    /// Başlığı; kutu taşınır.\
    /// Its title; the box is moved.
    Title,
    /// Kenarı veya köşesi; kutu boyutlanır.\
    /// Its edge or corner; the box is resized.
    Edges(TileEdges),
}

/// Kutuya menüden verilen iş.\
/// The work given to a box from its menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileStep {
    /// Üstündeki kutunun yerine geçer.\
    /// Takes the place of the box above.
    Up,
    /// Altındaki kutunun altına iner.\
    /// Goes below the box under it.
    Down,
    /// Bir sütun başa gider.\
    /// Moves one column to the start.
    Back,
    /// Bir sütun sona gider.\
    /// Moves one column to the end.
    Forward,
    /// Bir sütun genişler.\
    /// Gets one column wider.
    Wider,
    /// Bir sütun daralır.\
    /// Gets one column narrower.
    Narrower,
    /// Bir satır uzar.\
    /// Gets one row taller.
    Taller,
    /// Bir satır kısalır.\
    /// Gets one row shorter.
    Shorter,
}

/// Kutuları taşınan, boyu değişen, kapanan ve gizlenen on iki sütunlu pano.\
/// A board of twelve columns whose boxes are moved, resized, folded and hidden.
///
/// Bir kutu başka kutunun üstüne gelirse alttaki aşağı kayar; kutular hiçbir zaman üst üste
/// binmez.\
/// If a box comes on top of another one, the one below slides down; boxes never overlap.
///
/// ```
/// use turevia_data::{Board, Tile};
///
/// let mut board = Board::new([Tile::new("sales", 0, 0, 6, 2), Tile::new("orders", 6, 0, 6, 2)]);
/// board.move_to("orders", 0, 0);
/// assert_eq!(board.tile("orders").unwrap().place(), (0, 0));
/// assert_eq!(board.tile("sales").unwrap().place(), (0, 2));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Board {
    tiles: Vec<Tile>,
}

impl Board {
    /// Kutuları verilen pano. Üst üste gelen kutular aşağı kayar.\
    /// A board with the given boxes. Boxes that overlap slide down.
    pub fn new(tiles: impl IntoIterator<Item = Tile>) -> Self {
        let mut board = Self {
            tiles: tiles.into_iter().collect(),
        };
        board.settle(None);
        board
    }

    /// Görünen kutular, okuma sırasıyla.\
    /// The visible boxes, in reading order.
    #[must_use]
    pub fn shown(&self) -> Vec<&Tile> {
        let mut shown: Vec<_> = self.tiles.iter().filter(|tile| !tile.hidden).collect();
        shown.sort_by_key(|tile| (tile.y, tile.x));
        shown
    }

    /// Eklenebilecek gizli kutuların adları.\
    /// The names of the hidden boxes that can be added.
    pub fn hidden(&self) -> impl Iterator<Item = &str> {
        let hidden = self.tiles.iter().filter(|tile| tile.hidden);
        hidden.map(Tile::id)
    }

    /// Adı verilen kutu.\
    /// The box with the given name.
    #[must_use]
    pub fn tile(&self, id: &str) -> Option<&Tile> {
        self.tiles.iter().find(|tile| tile.id == id)
    }

    fn change(&mut self, id: &str, change: impl FnOnce(&mut Tile)) {
        if let Some(at) = self.tiles.iter().position(|tile| tile.id == id) {
            let mut tile = self.tiles[at].clone();
            change(&mut tile);
            self.tiles[at] = tile.fit();
            self.settle(Some(at));
        }
    }

    /// Kutuyu verilen sütuna ve satıra taşır; ötekiler yer açar.\
    /// Moves a box to the given column and row; the others make room.
    pub fn move_to(&mut self, id: &str, x: u16, y: u16) {
        self.change(id, |tile| (tile.x, tile.y) = (x, y));
    }

    /// Kutunun enini ve boyunu değiştirir. Kapalı kutunun boyu değişmez.\
    /// Changes the width and the height of a box. The height of a folded box does not change.
    pub fn resize(&mut self, id: &str, width: u16, height: u16) {
        self.change(id, |tile| {
            tile.width = width.min(BOARD_COLUMNS - tile.x);
            if !tile.folded {
                tile.height = height;
            }
        });
    }

    /// Kutuyu tutulan kenarlarından çeker; `by` sütun ve satırdır, sona ve aşağı doğru artar. Karşı
    /// kenar yerinde kalır. Kapalı kutunun boyu değişmez.\
    /// Pulls a box from the held edges; `by` is in columns and rows and grows to the end and
    /// downwards. The opposite edge stays in place. The height of a folded box does not change.
    pub fn stretch(&mut self, id: &str, edges: TileEdges, by: (i32, i32)) {
        let pull = |from: u16, by: i32, least: u16, most: u16| {
            let place = i32::from(from).saturating_add(by);
            let place = place.min(i32::from(most)).max(i32::from(least));
            u16::try_from(place).unwrap_or(least)
        };
        self.change(id, |tile| {
            let (end, bottom) = (tile.x + tile.width, tile.y + tile.height);
            if edges.start {
                tile.x = pull(tile.x, by.0, 0, end - tile.least.0);
                tile.width = end - tile.x;
            } else if edges.end {
                tile.width = pull(end, by.0, tile.x + tile.least.0, BOARD_COLUMNS) - tile.x;
            }
            if tile.folded {
                return;
            }
            if edges.top {
                tile.y = pull(tile.y, by.1, 0, bottom - tile.least.1);
                tile.height = bottom - tile.y;
            } else if edges.bottom {
                let most = tile.y.saturating_add(TALLEST);
                tile.height = pull(bottom, by.1, tile.y + tile.least.1, most) - tile.y;
            }
        });
    }

    /// Tutulan kutu verilen sütun ve satır kadar çekilince panonun alacağı hâl. `by` okuma yönünde
    /// ve aşağı doğru artar; en yakın sütuna ve satıra yuvarlanır.\
    /// What the board becomes when a held box is pulled by the given columns and rows. `by` grows in
    /// the reading direction and downwards; it is rounded to the nearest column and row.
    #[must_use]
    pub fn pulled(&self, id: &str, grip: TileGrip, by: (f64, f64)) -> Self {
        let mut next = self.clone();
        let Some(tile) = self.tile(id) else {
            return next;
        };
        match grip {
            TileGrip::Title => {
                let add = |start: u16, by: f64| (f64::from(start) + by).round() as u16;
                next.move_to(id, add(tile.x, by.0), add(tile.y, by.1));
            }
            TileGrip::Edges(edges) => {
                next.stretch(id, edges, (by.0.round() as i32, by.1.round() as i32));
            }
        }
        next
    }

    /// Panonun satır sayısı.\
    /// The number of rows of the board.
    #[must_use]
    pub fn rows(&self) -> u16 {
        let shown = self.tiles.iter().filter(|tile| !tile.hidden);
        shown.map(Tile::bottom).max().unwrap_or(0)
    }

    /// Kutunun yalnız başlığını bırakır veya yeniden açar.\
    /// Leaves only the title of a box, or opens it again.
    pub fn fold(&mut self, id: &str) {
        self.change(id, |tile| tile.folded = !tile.folded);
    }

    /// Kutuyu gizler.\
    /// Hides a box.
    pub fn hide(&mut self, id: &str) {
        self.change(id, |tile| tile.hidden = true);
    }

    /// Gizli kutuyu en alta ekler.\
    /// Adds a hidden box at the bottom.
    pub fn show(&mut self, id: &str) {
        let bottom = self.shown().iter().map(|tile| tile.bottom()).max();
        self.change(id, |tile| {
            tile.hidden = false;
            tile.y = bottom.unwrap_or(0);
        });
    }

    /// Menüden verilen işi yapar.\
    /// Does the work given from the menu.
    pub fn step(&mut self, id: &str, step: TileStep) {
        let Some(own) = self.tile(id).cloned() else {
            return;
        };
        let others = || {
            let others = self.tiles.iter().filter(|tile| !tile.hidden);
            others.filter(|tile| tile.id != id && tile.shares_column(&own))
        };
        match step {
            TileStep::Up => {
                let above = others()
                    .filter(|tile| tile.y < own.y)
                    .max_by_key(|tile| tile.y);
                if let Some(y) = above.map(|tile| tile.y) {
                    self.move_to(id, own.x, y);
                }
            }
            TileStep::Down => {
                let below = others()
                    .filter(|tile| tile.y > own.y)
                    .min_by_key(|tile| tile.y);
                if let Some(y) = below.map(Tile::bottom) {
                    self.move_to(id, own.x, y);
                }
            }
            TileStep::Back => self.move_to(id, own.x.saturating_sub(1), own.y),
            TileStep::Forward => self.move_to(id, own.x + 1, own.y),
            TileStep::Wider => self.resize(id, own.width + 1, own.height),
            TileStep::Narrower => self.resize(id, own.width - 1, own.height),
            TileStep::Taller => self.resize(id, own.width, own.height + 1),
            TileStep::Shorter => self.resize(id, own.width, own.height - 1),
        }
    }

    /// Kutuların tek sütuna dizildiği dar ekranda kutuyu bir öncekiyle veya sonrakiyle değiştirir.\
    /// On a narrow screen, where the boxes are in one column, swaps a box with the one before or
    /// after it.
    pub fn swap(&mut self, id: &str, forward: bool) {
        let shown = self.shown();
        let at = shown.iter().position(|tile| tile.id == id);
        let other = at.and_then(|at| {
            if forward {
                Some(at + 1)
            } else {
                at.checked_sub(1)
            }
        });
        let other = other.and_then(|other| shown.get(other));
        let (Some(own), Some(other)) = (self.tile(id), other) else {
            return;
        };
        let (own_place, other_place) = (own.place(), other.place());
        let other = other.id.clone();
        for tile in &mut self.tiles {
            if tile.id == id {
                (tile.x, tile.y) = other_place;
            } else if tile.id == other {
                (tile.x, tile.y) = own_place;
            } else {
                continue;
            }
            *tile = tile.clone().fit();
        }
        self.settle(None);
    }

    /// Çakışan kutuları `held` olanın altına iter, sonra hepsini yukarı toplar.\
    /// Pushes the boxes that overlap below the `held` one, then gathers all of them upwards.
    fn settle(&mut self, held: Option<usize>) {
        let mut order: Vec<usize> = (0..self.tiles.len()).collect();
        order.retain(|at| !self.tiles[*at].hidden);
        order.sort_by_key(|at| {
            let tile = &self.tiles[*at];
            (Some(*at) != held, tile.y, tile.x)
        });
        for (count, at) in order.iter().enumerate() {
            let placed = &order[..count];
            let hit = |tile: &Tile| {
                let others = placed.iter().map(|other| &self.tiles[*other]);
                others
                    .filter(|other| tile.touches(other))
                    .map(Tile::bottom)
                    .max()
            };
            let mut tile = self.tiles[*at].clone();
            while let Some(bottom) = hit(&tile) {
                tile.y = bottom;
            }
            self.tiles[*at] = tile;
        }
        order.sort_by_key(|at| (self.tiles[*at].y, self.tiles[*at].x));
        let mut floor = [0_u16; BOARD_COLUMNS as usize];
        for at in order {
            let tile = &mut self.tiles[at];
            let columns = usize::from(tile.x)..usize::from(tile.x + tile.width);
            tile.y = floor[columns.clone()].iter().copied().max().unwrap_or(0);
            floor[columns].fill(tile.bottom());
        }
    }

    /// Yerleşim, saklanacak tek satır yazı olarak.\
    /// The layout, as one line of text to keep.
    #[must_use]
    pub fn layout(&self) -> String {
        let mut out = String::new();
        for tile in &self.tiles {
            let hidden = if tile.hidden { "-" } else { "" };
            let folded = if tile.folded { "," } else { "" };
            let Tile {
                id,
                x,
                y,
                width,
                height,
                ..
            } = tile;
            let _ = write!(out, "{hidden}{id}={x},{y},{width},{height}{folded};");
        }
        out
    }

    /// `layout` ile alınan yazıyı geri okur. Tanınmayan kutu ve okunamayan yer yok sayılır, yazıda
    /// bulunmayan kutu kendi yerinde kalır.\
    /// Reads back the text taken with `layout`. An unknown box and a place that cannot be read are
    /// ignored, and a box that is not in the text stays in its own place.
    pub fn set_layout(&mut self, text: &str) {
        for part in text.split(';') {
            let Some((id, place)) = part.rsplit_once('=') else {
                continue;
            };
            let shown = id.strip_prefix('-');
            let id = shown.unwrap_or(id);
            let numbers: Vec<u16> = place.split(',').map_while(|one| one.parse().ok()).collect();
            let tile = self.tiles.iter_mut().find(|tile| tile.id == id);
            if let (Some(tile), &[x, y, width, height]) = (tile, numbers.as_slice()) {
                *tile = Tile {
                    x,
                    y,
                    width,
                    height,
                    folded: place.ends_with(','),
                    hidden: shown.is_some(),
                    ..tile.clone()
                }
                .fit();
            }
        }
        self.settle(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board() -> Board {
        Board::new([
            Tile::new("a", 0, 0, 6, 3),
            Tile::new("b", 6, 0, 6, 3),
            Tile::new("c", 0, 3, 12, 4),
        ])
    }

    fn places(board: &Board) -> Vec<(&str, u16, u16)> {
        let shown = board.shown().into_iter();
        shown.map(|tile| (tile.id(), tile.x, tile.y)).collect()
    }

    /// Neyi: taşınan kutunun ötekileri itmesi ve boşlukların kapanması. Niçin: kutular üst üste
    /// binerse alttaki görünmez. Nasıl: üç kutu taşınır, gizlenir ve geri getirilir; her adımda
    /// yerleri okunur.
    /// What: a moved box pushes the others and gaps close. Why: if boxes overlapped, the one below
    /// would not be seen. How: three boxes are moved, hidden and shown again, and their places are
    /// read at every step.
    #[test]
    fn a_moved_box_pushes_the_others_and_gaps_close() {
        let mut board = board();
        board.move_to("a", 6, 0);
        assert_eq!(places(&board), [("a", 6, 0), ("b", 6, 3), ("c", 0, 6)]);
        board.move_to("b", 0, 10);
        assert_eq!(places(&board), [("a", 6, 0), ("c", 0, 3), ("b", 0, 7)]);
        board.hide("a");
        assert_eq!(places(&board), [("c", 0, 0), ("b", 0, 4)]);
        assert_eq!(board.hidden().collect::<Vec<_>>(), ["a"]);
        board.show("a");
        assert_eq!(places(&board)[2], ("a", 6, 4));
    }

    /// Neyi: kutunun menüyle taşınması ve boyutlanması. Niçin: sürükleyemeyen kullanıcının tek yolu
    /// menüdür. Nasıl: her yön ve boy adımı denenir; yer yokken genişlememe ve en küçük boy da
    /// sınanır.
    /// What: a box is moved and resized from its menu. Why: the menu is the only way for a user who
    /// cannot drag. How: every step of direction and size is tried, with no room to grow and down
    /// to the smallest size.
    #[test]
    fn the_menu_moves_and_resizes() {
        let mut board = board();
        board.step("c", TileStep::Up);
        assert_eq!(places(&board), [("c", 0, 0), ("a", 0, 4), ("b", 6, 4)]);
        board.step("c", TileStep::Down);
        assert_eq!(places(&board)[2], ("c", 0, 3));
        board.step("b", TileStep::Wider);
        assert_eq!(board.tile("b").unwrap().size(), (6, 3), "yer yok");
        board.step("b", TileStep::Back);
        assert_eq!(board.tile("b").unwrap().place(), (5, 0));
        assert_eq!(board.tile("a").unwrap().place(), (0, 3));
        for _ in 0..9 {
            board.step("b", TileStep::Narrower);
            board.step("b", TileStep::Shorter);
        }
        assert_eq!(board.tile("b").unwrap().size(), (2, 2));
        board.fold("c");
        assert_eq!(board.tile("c").unwrap().size(), (12, 1));
    }

    /// Neyi: çekilen kenarın gitmesi, karşı kenarın yerinde kalması. Niçin: soldan küçültülen kutu
    /// sağa kayarsa kullanıcının elinden kaçar. Nasıl: her kenar içeri, dışarı ve sınırın ötesine
    /// çekilir.
    /// What: the pulled edge moves and the opposite one stays. Why: a box made smaller from the
    /// left would slip away if it moved to the right. How: every edge is pulled inwards, outwards
    /// and past the limits.
    #[test]
    fn a_pulled_edge_moves_and_the_opposite_one_stays() {
        let pull = |id: &str, edges: TileEdges, by| {
            let mut board = board();
            board.stretch(id, edges, by);
            let tile = board.tile(id).unwrap().clone();
            (tile.place(), tile.size())
        };
        let [start, end, top, bottom] = [0, 1, 2, 3].map(|at| TileEdges::ALL[at]);
        assert_eq!(pull("b", start, (-2, 5)), ((4, 0), (8, 3)));
        assert_eq!(pull("b", start, (9, 0)), ((10, 0), (2, 3)));
        assert_eq!(pull("b", start, (-99, 0)), ((0, 0), (12, 3)));
        assert_eq!(pull("a", end, (2, 0)), ((0, 0), (8, 3)));
        assert_eq!(pull("a", end, (-99, 0)), ((0, 0), (2, 3)));
        assert_eq!(pull("b", end, (5, 0)), ((6, 0), (6, 3)));
        // Çekilen kutu ötekileri aşağı iter, sonra yukarı toplanır.
        // The pulled box pushes the others down, then gathers upwards.
        assert_eq!(pull("c", top, (0, -2)), ((0, 0), (12, 6)));
        assert_eq!(pull("a", bottom, (0, 4)), ((0, 0), (6, 7)));
        assert_eq!(pull("a", TileEdges::ALL[7], (1, -9)), ((0, 0), (7, 2)));
    }

    /// Neyi: tutulan kutunun en yakın sütuna yuvarlanması ve panonun dışına çekilince kenarda
    /// kalması. Niçin: imleç panodan çıkınca eksi sayı en uzak satıra dönüşürse kutu kaybolur.
    /// Nasıl: kutu yarım sütundan azla, çokla ve çok uzağa çekilir.
    /// What: a held box being rounded to the nearest column and staying at the edge when pulled out
    /// of the board. Why: if a negative number turned into the furthest row when the pointer leaves
    /// the board, the box would be lost. How: a box is pulled by less and by more than half a
    /// column, and very far.
    #[test]
    fn a_held_box_follows_the_pull() {
        let place = |grip, by| {
            let next = board().pulled("b", grip, by);
            let tile = next.tile("b").unwrap();
            (tile.place(), tile.size())
        };
        assert_eq!(place(TileGrip::Title, (-0.4, 0.4)), ((6, 0), (6, 3)));
        assert_eq!(place(TileGrip::Title, (-1.6, 0.0)), ((4, 0), (6, 3)));
        assert_eq!(place(TileGrip::Title, (-1e9, -1e9)), ((0, 0), (6, 3)));
        assert_eq!(place(TileGrip::Title, (1e9, 0.0)), ((6, 0), (6, 3)));
        let start = TileGrip::Edges(TileEdges::ALL[0]);
        assert_eq!(place(start, (-2.4, 9.0)), ((4, 0), (8, 3)));
        assert_eq!(board().pulled("yok", start, (1.0, 1.0)), board());
    }

    /// Neyi: dar ekranda komşu kutuların yer değiştirmesi. Niçin: tek sütunda satır ve sütunla
    /// taşımanın karşılığı yoktur. Nasıl: ilk kutu sonrakiyle değiştirilir, sonra başta olan bir
    /// daha yukarı istenir.
    /// What: neighbor boxes swap on a narrow screen. Why: moving by rows and columns means nothing
    /// in a single column. How: the first box is swapped with the next one, then the one at the top
    /// is asked to go up again.
    #[test]
    fn neighbors_swap_on_a_narrow_screen() {
        let mut board = board();
        board.swap("a", true);
        assert_eq!(places(&board), [("b", 0, 0), ("a", 6, 0), ("c", 0, 3)]);
        board.swap("b", false);
        assert_eq!(places(&board)[0], ("b", 0, 0));
    }

    /// Neyi: saklanan pano yerleşiminin geri okunması. Niçin: kullanıcı kurduğu panoyu sonraki
    /// açılışta aynen bulmalıdır. Nasıl: değiştirilen yerleşim, sonuna bozuk parçalar eklenerek
    /// yeni panoya verilir.
    /// What: a stored board layout is read back. Why: the user must find the same board at the next
    /// start. How: a changed layout, with broken parts added at its end, is given to a new board.
    #[test]
    fn the_layout_is_read_back() {
        let mut changed = board();
        changed.move_to("c", 0, 0);
        changed.fold("a");
        changed.hide("b");
        let mut fresh = board();
        fresh.set_layout(&(changed.layout() + "x=1,1,1,1;a=9;"));
        assert_eq!(fresh, changed);
    }
}
