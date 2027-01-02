//! Ekrandaki parçaları ekran okuyucunun ağacına çevirir.\
//! Turns the parts on the screen into the screen reader's tree.

use std::any::Any;
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use accesskit::{
    Action, ActionData, ActionRequest, Affine, Invalid, Live, Node, NodeId, Rect, Role, Toggled,
    TreeId, TreeInfo, TreeUpdate,
};
use iced::advanced::widget::operation::{Focusable, Scrollable};
use iced::advanced::widget::{Id, Operation};
use iced::{Rectangle, Size, Vector};

use crate::part::{Facts, Talk};
use crate::typed::runs;

const WINDOW: u64 = 1;

/// Ekranı ekran okuyucunun göreceği biçimde okur; testler içindir.\
/// Reads the screen the way a screen reader sees it; for tests.
///
/// `scale` bir birimin kaç piksel olduğudur. `operate`, verilen işi ekranda çalıştırır:
/// `|operation| ui.operate(&renderer, operation)`.\
/// `scale` is how many pixels one unit is. `operate` runs the given operation on the screen:
/// `|operation| ui.operate(&renderer, operation)`.
pub fn read(
    title: &str,
    size: Size,
    scale: f32,
    operate: impl FnOnce(&mut dyn Operation),
) -> TreeUpdate {
    let mut walk = Walk::new(size, None);
    operate(&mut walk);
    walk.finish(title, scale, Link::Whole)
}

/// İşletim sistemine giden bağın iletemediği bilgilerin nereye yazılacağı.\
/// Where the information that the link to the operating system cannot pass on is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Link {
    /// Her bilgi kendi alanıyla iletilir.\
    /// Everything is passed on in its own field.
    Whole,
    MacOs,
    Linux,
    Windows,
}

const HERE: Link = if cfg!(target_os = "macos") {
    Link::MacOs
} else if cfg!(target_os = "linux") {
    Link::Linux
} else if cfg!(target_os = "windows") {
    Link::Windows
} else {
    Link::Whole
};

/// Ekranı bu işletim sisteminin iletebileceği biçimde okur.\
/// Reads the screen in the form this operating system can pass on.
pub(crate) fn read_here(
    title: &str,
    size: Size,
    scale: f32,
    operate: impl FnOnce(&mut dyn Operation),
) -> TreeUpdate {
    let mut walk = Walk::new(size, None);
    operate(&mut walk);
    walk.finish(title, scale, HERE)
}

/// Ekran okuyucunun isteğini ekrana iletir. Basma isteği, ekran bir sonraki olayı alınca
/// uygulamanın iletisine dönüşür; yazma isteği de o anda kutuya yazılır.\
/// Passes the screen reader's request to the screen. A press request becomes the app's message when
/// the screen receives its next event; a request to write is written to the box at that moment too.
pub fn answer(request: &ActionRequest, size: Size, operate: impl FnOnce(&mut dyn Operation)) {
    let action = match request.action {
        // Windows, açılıp kapanan parçaya basmak yerine onun açılmasını veya kapanmasını ister.
        // Windows asks for a part that opens and closes to be opened or closed, not pressed.
        Action::Click | Action::Expand | Action::Collapse => Action::Click,
        Action::Focus | Action::SetValue => request.action,
        _ => return,
    };
    let mut walk = Walk::new(size, Some((request.target_node.0, action)));
    if let Some(ActionData::Value(text)) = &request.data {
        walk.text = Some(text.to_string());
    }
    operate(&mut walk);
}

struct Item {
    id: u64,
    facts: Facts,
    /// Pencerede görünen bölümü.\
    /// The section visible in the window.
    bounds: Option<Rectangle>,
    texts: Vec<String>,
    children: Vec<usize>,
}

/// Ekranı gezen iş.\
/// The operation that walks the screen.
struct Walk {
    /// İlki penceredir.\
    /// The first one is the window.
    items: Vec<Item>,
    /// İçinde bulunulan öğeler, dıştan içe.\
    /// The items we are in, from the outside in.
    inside: Vec<usize>,
    /// Tanıtılan son öğe; hemen ardından içeriği gezilir.\
    /// The last item introduced; its content is walked right after it.
    next: Option<usize>,
    /// Kaydırılan içeriğin kayması ve görünen bölüm; bir sonraki alanınki `scrolled` içindedir.\
    /// The shift of the scrolled content and its visible section; those of the next area are in
    /// `scrolled`.
    shift: Vector,
    seen: Rectangle,
    scrolled: Option<(Vector, Rectangle)>,
    used: HashSet<u64>,
    focus: usize,
    wish: Option<(u64, Action)>,
    /// Ekran okuyucunun kutuya yazılmasını istediği yazı.\
    /// The text the screen reader wants written to the box.
    text: Option<String>,
}

impl Walk {
    fn new(size: Size, wish: Option<(u64, Action)>) -> Self {
        let window = Rectangle::with_size(size);
        let facts = Facts {
            role: Role::Window,
            ..Facts::default()
        };
        Self {
            items: vec![Item {
                id: WINDOW,
                facts,
                bounds: Some(window),
                texts: Vec::new(),
                children: Vec::new(),
            }],
            inside: vec![0],
            next: None,
            shift: Vector::ZERO,
            seen: window,
            scrolled: None,
            used: HashSet::from([WINDOW]),
            focus: 0,
            wish,
            text: None,
        }
    }

    fn parent(&self) -> usize {
        *self.inside.last().expect("pencere hep içindedir")
    }

    /// Kimlik yerden, türden ve addan gelir; aynı öğe her çizimde aynı kimliği alır.\
    /// The identity comes from the place, kind and name; the same item gets the same identity in
    /// every drawing.
    fn add(&mut self, facts: Facts, bounds: Rectangle, texts: Vec<String>) -> usize {
        let parent = self.parent();
        let mut hasher = DefaultHasher::new();
        (self.items[parent].id, facts.role as u8, &facts.name).hash(&mut hasher);
        let mut id = hasher.finish();
        while !self.used.insert(id) {
            id = id.wrapping_add(1);
        }
        let index = self.items.len();
        self.items.push(Item {
            id,
            facts,
            bounds: (bounds + self.shift).intersection(&self.seen),
            texts,
            children: Vec::new(),
        });
        self.items[parent].children.push(index);
        index
    }

    fn wished(&self, index: usize, action: Action) -> bool {
        self.wish == Some((self.items[index].id, action))
    }

    fn finish(mut self, title: &str, scale: f32, link: Link) -> TreeUpdate {
        title.clone_into(&mut self.items[0].facts.name);
        // Odaktaki grubun yerine seçili öğesi okunur. Üstünde durulan satır varsa, işaretli olan
        // değil o okunur.
        // Instead of the focused group, its selected item is read. If there is a row the keyboard
        // is on, that one is read and not the one with the mark.
        let mut focus = self.focus;
        let mut active = self.active(focus);
        if active.is_none() {
            let mut own = self.items[focus].children.iter().copied();
            if let Some(chosen) = own.find(|&one| self.items[one].facts.checked == Some(true)) {
                focus = chosen;
                active = self.active(focus);
            }
        }
        if matches!(link, Link::MacOs | Link::Linux) {
            self.open_tables(link);
        }
        let mut nodes = Vec::new();
        for (index, item) in self.items.iter().enumerate() {
            let mut node = item.node();
            match link {
                Link::Whole => {}
                Link::MacOs => item.put_in_words(&mut node),
                Link::Linux => item.describe(&mut node),
                Link::Windows => item.fill_in(&mut node),
            }
            if index == 0 {
                node.set_transform(Affine::scale(scale.into()));
            }
            if index == focus
                && let Some(active) = active
            {
                node.set_active_descendant(NodeId(self.items[active].id));
            }
            let children = item.children.iter();
            node.set_children(
                children
                    .map(|&child| NodeId(self.items[child].id))
                    .collect::<Vec<_>>(),
            );
            let typed = item.facts.value.as_deref().filter(|_| item.is_typed());
            let walked = matches!(link, Link::Linux | Link::Windows);
            let runs = typed.filter(|_| walked).map(|text| {
                let id = |at| {
                    let mut hasher = DefaultHasher::new();
                    (item.id, Role::TextRun as u8, at).hash(&mut hasher);
                    NodeId(hasher.finish())
                };
                runs(&mut node, text, item.facts.caret, id)
            });
            nodes.push((NodeId(item.id), node));
            nodes.extend(runs.into_iter().flatten());
        }
        let mut tree = TreeInfo::new(NodeId(WINDOW));
        tree.toolkit_name = Some("Turevia".into());
        TreeUpdate {
            nodes,
            tree: Some(tree),
            tree_id: TreeId::ROOT,
            focus: NodeId(self.items[focus].id),
        }
    }
}

impl Walk {
    /// `accesskit_macos` tablonun satırlarını macOS'e vermez; VoiceOver tabloyu boş sanır ve içine
    /// girmez. Tablo bu yüzden adlı satır gruplarına çevrilir: satırın adı içindeki yazılardır,
    /// hücrenin yazısının önünde sütunun adı durur, basılan hücre düğme olur.\
    /// `accesskit_macos` does not give the rows of a table to macOS; VoiceOver takes the table for
    /// an empty one and does not enter it. So the table is turned into named groups of rows: the
    /// name of a row is the texts in it, the name of the column stands before the text of a cell,
    /// and a cell that can be pressed becomes a button.
    ///
    /// Linux'a giden bağda tablo gezilemez, yalnız odaktaki öğe okunur; satır grubu odak satıra
    /// girince satırı okutur. Takvim ve hesap tablosu olduğu gibi kalır, çünkü odak zaten
    /// hücrededir.\
    /// The link to Linux has no way to walk a table, and only the focused item is read; the group
    /// of a row has the row read when the focus enters it. The calendar and the sheet stay as they
    /// are, because the focus is already on the cell.
    fn open_tables(&mut self, link: Link) {
        let mut kept = vec![false; self.items.len()];
        for index in 0..self.items.len() {
            let grid = self.items[index].facts.role == Role::Grid;
            if link == Link::Linux && (kept[index] || grid) {
                for &child in &self.items[index].children {
                    kept[child] = true;
                }
                continue;
            }
            let children = self.items[index].children.clone();
            let role = self.items[index].facts.role;
            match role {
                Role::Row if link == Link::Linux => {
                    // Orca, açıklaması olan grubun yalnız açıklamasını okur; adı olanın içindeki
                    // uzun yazıları da ekler.
                    // Orca reads only the description of a group that has one; to a group with a
                    // name it also adds the long texts inside.
                    let mut texts = Vec::new();
                    self.texts(index, &mut texts);
                    let row = &mut self.items[index].facts;
                    (row.role, row.name) = (Role::Group, String::new());
                    row.description = Some(texts.join(", "));
                }
                // Adı olduğu gibi kalır: sütunun adı hücrenin yazısına eklenirse Orca satırı okurken
                // o hücreyi bir daha okur.
                // The names stay as they are: if the name of the column is added to the text of the
                // cell, Orca reads that cell once more while reading the row.
                Role::Table | Role::Cell | Role::RowHeader if link == Link::Linux => {}
                Role::Table | Role::Grid => self.items[index].facts.role = Role::Group,
                Role::Row => {
                    let mut texts = Vec::new();
                    self.texts(index, &mut texts);
                    let row = &mut self.items[index].facts;
                    (row.role, row.name) = (Role::Group, texts.join(", "));
                }
                Role::ColumnHeader => {
                    let head = &mut self.items[index].facts;
                    if link == Link::MacOs {
                        head.role = Role::Group;
                    }
                    if !head.state.is_empty() {
                        head.name = format!("{}, {}", head.name, head.state);
                        head.state.clear();
                    }
                }
                Role::RowHeader if children.is_empty() => {
                    let name = self.items[index].facts.name.clone();
                    self.items[index].facts.role = Role::Label;
                    self.items[index].texts = vec![name];
                }
                Role::Cell | Role::RowHeader => {
                    let column = std::mem::take(&mut self.items[index].facts.name);
                    self.items[index].facts.role = Role::GenericContainer;
                    let text = children.into_iter().find(|&one| self.is_text(one));
                    if let Some(text) = text.filter(|_| !column.is_empty()) {
                        self.items[text].texts.insert(0, format!("{column}: "));
                    }
                }
                Role::GridCell if children.iter().all(|&one| self.is_text(one)) => {
                    self.items[index].facts.role = Role::Button;
                    for text in children {
                        self.items[text].facts.role = Role::GenericContainer;
                    }
                }
                Role::GridCell => self.items[index].facts.role = Role::Group,
                _ => {}
            }
        }
    }

    fn is_text(&self, index: usize) -> bool {
        self.items[index].facts.role == Role::Label
    }

    /// Satırdaki yazılar; yazısı olmayan hücrenin değeri okunur.\
    /// The texts in a row; for a cell without a text its value is read.
    fn texts(&self, index: usize, texts: &mut Vec<String>) {
        for &one in &self.items[index].children {
            let (item, before) = (&self.items[one], texts.len());
            if self.is_text(one) {
                texts.push(item.texts.concat());
            }
            self.texts(one, texts);
            if texts.len() == before {
                let name = match item.facts.role {
                    Role::ColumnHeader => Some(&item.facts.name),
                    Role::RowHeader if item.children.is_empty() => Some(&item.facts.name),
                    Role::GridCell => item.facts.value.as_ref(),
                    // Satırın adı, kaydı açan düğme olabilir.
                    // The name of the row can be the button that opens the record.
                    Role::Button if self.items[index].facts.role == Role::RowHeader => {
                        Some(&item.facts.name)
                    }
                    _ => None,
                };
                texts.extend(name.filter(|name| !name.is_empty()).cloned());
            }
        }
    }

    /// Odak listedeyken okunacak satır. Açılan liste pencerenin üstünde, ağacın sonundadır. Yazı
    /// kutusunun menüsü açıkken odak kutuda kalır; o zaman menünün satırı okunur.\
    /// The row to read while the focus is on a list. A list that opens is above the window, at the
    /// end of the tree. While the menu of a text box is open the focus stays in the box; then the
    /// row of the menu is read.
    fn active(&self, focus: usize) -> Option<usize> {
        let current = |index: &usize| self.items[*index].facts.current;
        self.inner(focus, &current).or_else(|| {
            let menu = |item: &Item| item.facts.role == Role::Menu;
            let open = self.items[focus].facts.expanded == Some(true)
                || self.items[focus].is_written() && self.items.iter().any(menu);
            (0..self.items.len()).rev().filter(|_| open).find(current)
        })
    }

    /// İçindekilerden, satırların içindeki hücreler dahil, aranan ilk öğe.\
    /// The first wanted item among what is inside, the cells in the rows included.
    fn inner(&self, index: usize, wanted: &impl Fn(&usize) -> bool) -> Option<usize> {
        let mut own = self.items[index].children.iter().copied();
        own.find_map(|one| {
            wanted(&one)
                .then_some(one)
                .or_else(|| self.inner(one, wanted))
        })
    }
}

impl Item {
    /// `accesskit_macos` durumların çoğunu macOS'e iletmez ve başlığı tanınmayan bir türle
    /// bildirir. Durum bu yüzden değerin yerine, değeri olan parçada açıklamanın başına yazılır.\
    /// `accesskit_macos` does not pass most of the states to macOS, and reports a heading with a
    /// role that is not known. So the state is written in place of the value, or at the start of
    /// the description of a part that has a value.
    fn put_in_words(&self, node: &mut Node) {
        let facts = &self.facts;
        if facts.role == Role::Heading {
            // macOS'e “AXHeading” olarak giden tek tür budur; değeri başlığın düzeyidir.
            // This is the only role that reaches macOS as “AXHeading”; its value is the level of
            // the heading.
            node.set_role(Role::DocSubtitle);
            node.set_numeric_value(facts.place.map_or(2.0, |[level, ..]| level as f64));
        }
        if facts.state.is_empty() {
            return;
        }
        let valued =
            facts.value.is_some() || facts.checked.is_some() || facts.role == Role::PasswordInput;
        if facts.role == Role::Link {
            // VoiceOver bağlantının değerini okumaz.
            // VoiceOver does not read the value of a link.
            node.set_label(format!("{}, {}", facts.name, facts.state));
        } else if valued {
            let text = facts.description.as_deref().unwrap_or_default();
            let gap = if text.is_empty() { "" } else { ": " };
            node.set_description(format!("{}{gap}{text}", facts.state));
        } else {
            node.set_value(facts.state.as_str());
        }
    }

    fn is_written(&self) -> bool {
        self.is_typed() || self.facts.role == Role::PasswordInput
    }

    fn is_typed(&self) -> bool {
        matches!(
            self.facts.role,
            Role::TextInput | Role::MultilineTextInput | Role::EditableComboBox
        )
    }

    /// `accesskit_unix` seçili değeri ve durumların çoğunu Linux'a iletmez. İkisi de açıklamanın
    /// başına yazılır; Orca açıklamayı addan sonra okur.\
    /// `accesskit_unix` does not pass the chosen value and most of the states to Linux. Both are
    /// written at the start of the description, which Orca reads after the name.
    fn describe(&self, node: &mut Node) {
        let facts = &self.facts;
        if facts.role == Role::Link && !facts.state.is_empty() {
            node.set_label(format!("{}, {}", facts.name, facts.state));
            return;
        }
        // Yazı kutusunun yazısı ve ayarın sayısı kendi alanlarıyla iletilir.
        // The text of a text box and the number of a slider are passed on in their own fields.
        // Aranan listenin kutusunda Orca yazıyı okumaz; liste kapalıyken seçili olan söylenir.
        // Orca does not read the text in the box of a searched list; what is chosen is told while
        // the list is closed.
        let closed = facts.role == Role::EditableComboBox && facts.expanded == Some(false);
        let shown = (!self.is_typed() || closed) && facts.range.is_none();
        let value = facts.value.as_deref().filter(|_| shown);
        let words = [
            value,
            Some(facts.state.as_str()),
            facts.description.as_deref(),
        ];
        let words = words.into_iter().flatten().filter(|text| !text.is_empty());
        let words = words.collect::<Vec<_>>();
        if !words.is_empty() {
            node.set_description(words.join(": "));
        }
    }

    /// `accesskit_windows` alanın hatalı, bağlantının veya düğmenin seçili, hücrenin açık olduğunu
    /// Windows'a iletmez. Seçili olmak ada, hata açıklamanın başına, hücreninki değere yazılır;
    /// iletilen durumlar iki kez okunmasın diye eklenmez.\
    /// `accesskit_windows` does not pass on to Windows that a field is wrong, that a link or a
    /// button is chosen, or that a cell is on. Being chosen is written in the name, the error at
    /// the start of the description, and that of the cell in the value; the states that are passed
    /// on are not added, so that they are not read twice.
    fn fill_in(&self, node: &mut Node) {
        let facts = &self.facts;
        if let Some(answer) = facts.answer {
            node.set_value(answer);
        }
        if facts.untold.is_empty() {
            return;
        }
        if matches!(facts.role, Role::Link | Role::Button) {
            node.set_label(format!("{}, {}", facts.name, facts.untold));
        } else {
            let text = facts.description.as_deref().unwrap_or_default();
            let gap = if text.is_empty() { "" } else { ": " };
            node.set_description(format!("{}{gap}{text}", facts.untold));
        }
    }

    fn node(&self) -> Node {
        let facts = &self.facts;
        let mut node = Node::new(facts.role);
        if facts.role == Role::Label {
            node.set_value(self.texts.concat());
        } else if !facts.name.is_empty() {
            node.set_label(facts.name.as_str());
        }
        if let Some(mark) = facts.mark {
            node.set_author_id(mark);
        }
        if facts.live {
            // Hata, okunan sözü keser; öteki haberler sırasını bekler.
            // An error interrupts what is being read; other news waits for its turn.
            node.set_live(if facts.role == Role::Alert {
                Live::Assertive
            } else {
                Live::Polite
            });
        }
        if facts.modal {
            node.set_modal();
        }
        if let Some(text) = &facts.description {
            node.set_description(text.as_str());
        }
        if let Some(checked) = facts.checked {
            node.set_toggled(if facts.mixed {
                Toggled::Mixed
            } else {
                Toggled::from(checked)
            });
        }
        if let Some(value) = &facts.value {
            node.set_value(value.as_str());
        }
        if let Some([now, least, most]) = facts.range {
            node.set_numeric_value(now);
            node.set_min_numeric_value(least);
            node.set_max_numeric_value(most);
        }
        if let Some(expanded) = facts.expanded {
            node.set_expanded(expanded);
        }
        if let Some(selected) = facts.selected {
            node.set_selected(selected);
        }
        if let Some([level, place, count]) = facts.place {
            node.set_level(level);
            // Başlığın yalnız düzeyi vardır.
            // A heading has only a level.
            if count > 0 {
                node.set_position_in_set(place);
                node.set_size_of_set(count);
            }
        }
        if let Some(sort) = facts.sort {
            node.set_sort_direction(sort);
        }
        if facts.wrong {
            node.set_invalid(Invalid::True);
        }
        if facts.required {
            node.set_required();
        }
        if facts.busy {
            node.set_busy();
        }
        if facts.disabled || facts.busy {
            node.set_disabled();
        }
        if facts.read_only {
            node.set_read_only();
        }
        if facts.focusable {
            node.add_action(Action::Focus);
        }
        if facts.pressable && !facts.disabled {
            node.add_action(Action::Click);
        }
        if facts.writable && !facts.disabled {
            node.add_action(Action::SetValue);
        }
        if let Some(bounds) = self.bounds {
            node.set_bounds(Rect {
                x0: bounds.x.into(),
                y0: bounds.y.into(),
                x1: (bounds.x + bounds.width).into(),
                y1: (bounds.y + bounds.height).into(),
            });
        }
        node
    }
}

/// Düğmenin, bağlantının veya satırın içindeki yazı zaten onun adıdır.\
/// The text inside a button, a link or a row is already its name.
fn names_itself(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::Link
            | Role::RadioButton
            | Role::CheckBox
            | Role::Switch
            | Role::ComboBox
            | Role::ListBoxOption
            | Role::ListItem
            | Role::MenuItem
            | Role::MenuItemRadio
            | Role::TreeItem
            | Role::Slider
            | Role::Status
            | Role::Alert
            | Role::ProgressIndicator
    )
}

impl Operation for Walk {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let before = (self.shift, self.seen);
        let entered = self.next.take();
        self.inside.extend(entered);
        if let Some((shift, seen)) = self.scrolled.take() {
            (self.shift, self.seen) = (shift, seen);
        }
        operate(self);
        (self.next, self.scrolled) = (None, None);
        if entered.is_some() {
            self.inside.pop();
        }
        (self.shift, self.seen) = before;
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        _content: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        let seen = (bounds + self.shift).intersection(&self.seen);
        self.scrolled = Some((
            self.shift - translation,
            seen.unwrap_or(Rectangle::with_size(Size::ZERO)),
        ));
    }

    fn text(&mut self, _id: Option<&Id>, bounds: Rectangle, text: &str) {
        if text.trim().is_empty() || names_itself(self.items[self.parent()].facts.role) {
            return;
        }
        let facts = Facts {
            role: Role::Label,
            ..Facts::default()
        };
        self.add(facts, bounds, vec![text.to_owned()]);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        let index = self.parent();
        if !self.items[index].facts.focusable {
            return;
        }
        if self.wish.is_some_and(|(_, action)| action == Action::Focus) {
            if self.wished(index, Action::Focus) {
                state.focus();
            } else {
                state.unfocus();
            }
        }
        if state.is_focused() {
            self.focus = index;
        }
    }

    fn custom(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        if let Some(talk) = state.downcast_mut::<Talk>() {
            let index = self.add(std::mem::take(&mut talk.facts), bounds, Vec::new());
            talk.press = self.wished(index, Action::Click);
            if self.wished(index, Action::SetValue) {
                talk.text = self.text.take();
            }
            self.next = Some(index);
        }
    }
}

#[cfg(test)]
mod tests {
    use accesskit::SortDirection;
    use turevia_locale::Locale;

    use super::*;
    use crate::Ui;

    fn node(role: Role, set: impl FnOnce(&mut Facts), link: Link) -> Node {
        let mut ui = Ui::new(turevia_theme::Theme::TUREVIA, false);
        ui.locale = Locale::TURKISH;
        let mut facts = Facts {
            role,
            name: "Ad".to_owned(),
            ..Facts::default()
        };
        set(&mut facts);
        facts.tell_state(&ui);
        let size = Size::new(100.0, 100.0);
        let mut walk = Walk::new(size, None);
        walk.add(facts, Rectangle::with_size(size), Vec::new());
        walk.finish("Deneme", 1.0, link).nodes.remove(1).1
    }

    /// Neyi: açık, seçili, sıralı ve hatalı olmanın sözle de söylenmesi. Niçin: macOS'e giden bağ bu
    /// durumları iletmez; VoiceOver kullanan, bölümün açık olduğunu bilemez. Nasıl: her durum için
    /// bir öğe iki biçimde de okunur, sözün yalnız istenince ve yazılan değeri silmeden eklendiğine
    /// bakılır.
    /// What: being open, chosen, sorted and wrong is also said in words. Why: the link to macOS does
    /// not pass these states on, and someone using VoiceOver cannot know that a section is open.
    /// How: an item for each state is read in both forms, and the words are seen to be added only
    /// when asked for and without erasing a typed value.
    #[test]
    fn states_are_put_in_words_where_the_system_cannot_pass_them_on() {
        let closed = |facts: &mut Facts| facts.expanded = Some(false);
        assert_eq!(
            node(Role::Button, closed, Link::MacOs).value(),
            Some("Kapalı")
        );
        let plain = node(Role::Button, closed, Link::Whole);
        assert_eq!((plain.value(), plain.is_expanded()), (None, Some(false)));

        let here = |facts: &mut Facts| facts.selected = Some(true);
        assert_eq!(
            node(Role::Link, here, Link::MacOs).label(),
            Some("Ad, Seçili")
        );
        assert_eq!(
            node(Role::Button, here, Link::MacOs).value(),
            Some("Seçili")
        );
        assert_eq!(node(Role::ListBoxOption, here, Link::MacOs).value(), None);

        let down = |facts: &mut Facts| facts.sort = Some(SortDirection::Descending);
        assert_eq!(
            node(Role::ColumnHeader, down, Link::MacOs).label(),
            Some("Ad, Azalan")
        );

        let wrong = |facts: &mut Facts| {
            facts.wrong = true;
            facts.value = Some("ada@".to_owned());
            facts.description = Some("E-posta eksik.".to_owned());
        };
        let field = node(Role::TextInput, wrong, Link::MacOs);
        assert_eq!(field.value(), Some("ada@"));
        assert_eq!(field.description(), Some("Hata: E-posta eksik."));

        let first = |facts: &mut Facts| facts.place = Some([1, 0, 0]);
        let heading = node(Role::Heading, first, Link::MacOs);
        assert_eq!(heading.role(), Role::DocSubtitle);
        assert_eq!(heading.numeric_value(), Some(1.0));
        assert_eq!(
            node(Role::Heading, first, Link::Whole).role(),
            Role::Heading
        );
    }

    /// Neyi: Linux'ta seçili değerin ve durumun açıklamada da bulunması. Niçin: Linux'a giden bağ
    /// ikisini de iletmez; Orca hesap tablosunun hücresinde yalnız sütunun adını okuyordu. Nasıl:
    /// değeri olan hücre, kapalı seçim kutusu, seçili bağlantı ve hatalı yazı kutusu okunur.
    /// What: on Linux the chosen value and the state are also in the description. Why: the link to
    /// Linux passes neither on, and in a cell of the sheet Orca read only the name of the column.
    /// How: a cell with a value, a closed select box, a chosen link and a wrong text box are read.
    #[test]
    fn values_and_states_are_described_on_linux() {
        let cell = |facts: &mut Facts| facts.value = Some("14".to_owned());
        let told = node(Role::GridCell, cell, Link::Linux);
        assert_eq!(told.description(), Some("14"));

        let select = |facts: &mut Facts| {
            facts.value = Some("Ankara".to_owned());
            facts.expanded = Some(false);
        };
        let told = node(Role::ComboBox, select, Link::Linux);
        assert_eq!(told.description(), Some("Ankara: Kapalı"));

        let told = node(Role::EditableComboBox, select, Link::Linux);
        assert_eq!(told.description(), Some("Ankara: Kapalı"));

        let here = |facts: &mut Facts| facts.selected = Some(true);
        let told = node(Role::Link, here, Link::Linux);
        assert_eq!(told.label(), Some("Ad, Seçili"));

        let wrong = |facts: &mut Facts| {
            facts.wrong = true;
            facts.value = Some("ada@".to_owned());
            facts.description = Some("E-posta eksik.".to_owned());
        };
        let told = node(Role::TextInput, wrong, Link::Linux);
        assert_eq!(told.value(), Some("ada@"));
        assert_eq!(told.children().len(), 1);
        assert_eq!(told.description(), Some("Hata: E-posta eksik."));
    }

    /// Neyi: Windows'a kendi alanıyla gitmeyen durumların sözle söylenmesi ve yazının parçalara
    /// çevrilmesi. Niçin: Ekran Okuyucusu hücrenin açık, alanın hatalı, bağlantının seçili olduğunu
    /// ve imlecin hangi harfte durduğunu bilemiyordu. Nasıl: her durum için bir öğe okunur; giden
    /// durumların, örneğin açılan bölümün, ikinci kez söylenmediğine de bakılır.
    /// What: the states that do not reach Windows in their own field are said in words, and the
    /// text is turned into runs. Why: Narrator could not know that a cell is on, a field is wrong or
    /// a link is chosen, nor which letter the caret is on. How: an item for each state is read; the
    /// states that are passed on, such as an open section, are seen not to be said a second time.
    #[test]
    fn what_windows_is_not_told_is_put_in_words() {
        for (on, word) in [(true, "Evet"), (false, "Hayır")] {
            let cell = |facts: &mut Facts| {
                facts.checked = Some(on);
                facts.selected = Some(true);
            };
            let told = node(Role::GridCell, cell, Link::Windows);
            assert_eq!((told.value(), told.description()), (Some(word), None));
        }

        let here = |facts: &mut Facts| facts.selected = Some(true);
        for role in [Role::Link, Role::Button] {
            let told = node(role, here, Link::Windows);
            assert_eq!(told.label(), Some("Ad, Seçili"));
        }

        let open = |facts: &mut Facts| facts.expanded = Some(true);
        let told = node(Role::Button, open, Link::Windows);
        assert_eq!((told.label(), told.description()), (Some("Ad"), None));

        let wrong = |facts: &mut Facts| {
            facts.wrong = true;
            facts.value = Some("ada@".to_owned());
            facts.caret = Some([4, 4]);
            facts.description = Some("E-posta eksik.".to_owned());
        };
        let told = node(Role::TextInput, wrong, Link::Windows);
        assert_eq!(told.value(), Some("ada@"));
        assert_eq!(told.description(), Some("Hata: E-posta eksik."));
        assert_eq!(told.children().len(), 1);
        let caret = told.text_selection().expect("imleç").focus;
        assert_eq!(caret.character_index, 4);
    }

    /// Neyi: açma ve kapama isteğinin basış sayılması. Niçin: Windows, menüye ve bölüme basmak
    /// yerine bunları ister; istek yanıtsız kalırsa Ekran Okuyucusu ile menü açılmaz. Nasıl: açılan
    /// bir düğmeye istekler yollanır ve basılıp basılmadığına bakılır.
    /// What: a request to open or close counts as a press. Why: Windows asks for these instead of
    /// pressing a menu or a section; if there is no answer, a menu cannot be opened with Narrator.
    /// How: requests are sent to a button that opens, and whether it is pressed is looked at.
    #[test]
    fn a_request_to_open_or_close_is_a_press() {
        let size = Size::new(100.0, 100.0);
        let pressed = |action| {
            let talk = || Talk {
                facts: Facts {
                    role: Role::Button,
                    name: "Tema".to_owned(),
                    expanded: Some(false),
                    ..Facts::default()
                },
                ..Talk::default()
            };
            let bounds = Rectangle::with_size(size);
            let screen = read("Deneme", size, 1.0, |walk| {
                walk.custom(None, bounds, &mut talk());
            });
            let request = ActionRequest {
                action,
                target_tree: TreeId::ROOT,
                target_node: screen.nodes[1].0,
                data: None,
            };
            let mut told = talk();
            answer(&request, size, |walk| walk.custom(None, bounds, &mut told));
            told.press
        };
        for action in [Action::Click, Action::Expand, Action::Collapse] {
            assert!(pressed(action));
        }
        assert!(!pressed(Action::Focus));
    }

    /// Neyi: işaretli satırı olan menüde okunan satır. Niçin: hep işaretli satır okunursa ok
    /// tuşlarıyla gezen kullanıcı hangi satırda olduğunu duymaz. Nasıl: biri işaretli, ötekinin
    /// üstünde durulan iki satırlı menü ile yalnız işaretli seçeneği olan grup okunur.
    /// What: the row read in a menu that has a row with a mark. Why: if the one with the mark is
    /// always read, a user who walks with the arrow keys does not hear which row they are on. How:
    /// a menu of two rows, one with the mark and the keyboard on the other, and a group with only a
    /// chosen option are read.
    #[test]
    fn the_row_the_keyboard_is_on_is_read_before_the_marked_one() {
        let size = Size::new(100.0, 100.0);
        let read = |role, option, current| {
            let mut walk = Walk::new(size, None);
            let mut put = |inside: &[usize], facts| {
                walk.inside = vec![0];
                walk.inside.extend(inside);
                walk.add(facts, Rectangle::with_size(size), Vec::new())
            };
            let group = put(
                &[],
                Facts {
                    role,
                    ..Facts::default()
                },
            );
            for (name, checked) in [("Türkçe", true), ("English", false)] {
                let facts = Facts {
                    role: option,
                    name: name.to_owned(),
                    checked: Some(checked),
                    current: current && !checked,
                    ..Facts::default()
                };
                put(&[group], facts);
            }
            walk.focus = group;
            let screen = walk.finish("Deneme", 1.0, Link::Whole);
            let node = |id| screen.nodes.iter().find(|(one, _)| *one == id);
            let (_, focus) = node(screen.focus).expect("odak");
            let read = focus.active_descendant().and_then(node);
            let read = read.map_or(focus, |(_, node)| node);
            read.label().unwrap_or_default().to_owned()
        };
        assert_eq!(read(Role::Menu, Role::MenuItemRadio, true), "English");
        assert_eq!(read(Role::RadioGroup, Role::RadioButton, false), "Türkçe");
    }

    /// Neyi: tablonun VoiceOver için satır gruplarına çevrilmesi. Niçin: macOS'e giden bağ satırları
    /// vermez, VoiceOver dolu tabloya “boş tablo” der ve içine girmez. Nasıl: başlıklı, bir satırlı
    /// tablo ile basılan bir gün iki biçimde de okunur; türlere, adlara ve yazılara bakılır.
    /// What: turning a table into groups of rows for VoiceOver. Why: the link to macOS does not
    /// give the rows, and VoiceOver calls a full table “empty table” and does not enter it. How: a
    /// table with a heading and one row, and a day that can be pressed, are read in both forms; the
    /// kinds, the names and the texts are looked at.
    #[test]
    fn a_table_is_opened_for_the_system_that_does_not_take_its_rows() {
        let size = Size::new(100.0, 100.0);
        let read = |link| {
            let mut walk = Walk::new(size, None);
            let mut put = |inside: &[usize], role, name: &str, text: &str| {
                walk.inside = vec![0];
                walk.inside.extend(inside);
                let facts = Facts {
                    role,
                    name: name.to_owned(),
                    ..Facts::default()
                };
                walk.add(facts, Rectangle::with_size(size), vec![text.to_owned()])
            };
            let table = put(&[], Role::Table, "Müşteriler", "");
            let row = put(&[table], Role::Row, "", "");
            let name = put(&[row], Role::RowHeader, "Ad", "");
            put(&[name], Role::Label, "", "Ada");
            let city = put(&[row], Role::Cell, "Şehir", "");
            put(&[city], Role::Label, "", "Bursa");
            let day = put(&[table], Role::GridCell, "5 Ocak", "");
            put(&[day], Role::Label, "", "5");
            walk.finish("Deneme", 1.0, link).nodes
        };
        let nodes = read(Link::MacOs);
        let role = |at: usize| nodes[at].1.role();
        assert_eq!(
            (role(1), nodes[1].1.label()),
            (Role::Group, Some("Müşteriler"))
        );
        assert_eq!(
            (role(2), nodes[2].1.label()),
            (Role::Group, Some("Ada, Bursa"))
        );
        assert_eq!(
            (role(3), nodes[4].1.value()),
            (Role::GenericContainer, Some("Ad: Ada"))
        );
        assert_eq!(nodes[6].1.value(), Some("Şehir: Bursa"));
        assert_eq!((role(7), role(8)), (Role::Button, Role::GenericContainer));

        let plain = read(Link::Whole);
        assert_eq!(plain[1].1.role(), Role::Table);
        assert_eq!(plain[4].1.value(), Some("Ada"));
        assert_eq!(plain[7].1.role(), Role::GridCell);

        let linux = read(Link::Linux);
        assert_eq!(linux[1].1.role(), Role::Table);
        assert_eq!(linux[2].1.description(), Some("Ada, Bursa"));
        assert_eq!(linux[6].1.value(), Some("Bursa"));
    }
}
