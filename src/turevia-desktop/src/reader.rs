//! Ekrandaki parçaları ekran okuyucunun ağacına çevirir.
//! Turns the parts on the screen into the screen reader's tree.

use std::any::Any;
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use accesskit::{
    Action, ActionRequest, Affine, Invalid, Live, Node, NodeId, Rect, Role, Toggled, TreeId,
    TreeInfo, TreeUpdate,
};
use iced::advanced::widget::operation::{Focusable, Scrollable};
use iced::advanced::widget::{Id, Operation};
use iced::{Rectangle, Size, Vector};

use crate::part::{Facts, Talk};

const WINDOW: u64 = 1;

/// Ekranı ekran okuyucunun göreceği biçimde okur; testler içindir.
/// Reads the screen the way a screen reader sees it; for tests.
///
/// `scale` bir birimin kaç piksel olduğudur. `operate`, verilen işi ekranda çalıştırır:
/// `|operation| ui.operate(&renderer, operation)`.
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
    walk.finish(title, scale)
}

/// Ekran okuyucunun isteğini ekrana iletir. Basma isteği, ekran bir sonraki olayı alınca
/// uygulamanın iletisine dönüşür.
/// Passes the screen reader's request to the screen. A press request becomes the app's message when
/// the screen receives its next event.
pub fn answer(request: &ActionRequest, size: Size, operate: impl FnOnce(&mut dyn Operation)) {
    if matches!(request.action, Action::Click | Action::Focus) {
        operate(&mut Walk::new(
            size,
            Some((request.target_node.0, request.action)),
        ));
    }
}

struct Item {
    id: u64,
    facts: Facts,
    /// Pencerede görünen bölümü.
    /// The section visible in the window.
    bounds: Option<Rectangle>,
    texts: Vec<String>,
    children: Vec<usize>,
}

/// Ekranı gezen iş.
/// The operation that walks the screen.
struct Walk {
    /// İlki penceredir.
    /// The first one is the window.
    items: Vec<Item>,
    /// İçinde bulunulan öğeler, dıştan içe.
    /// The items we are in, from the outside in.
    inside: Vec<usize>,
    /// Tanıtılan son öğe; hemen ardından içeriği gezilir.
    /// The last item introduced; its content is walked right after it.
    next: Option<usize>,
    /// Kaydırılan içeriğin kayması ve görünen bölüm; bir sonraki alanınki `scrolled` içindedir.
    /// The shift of the scrolled content and its visible section; those of the next area are in
    /// `scrolled`.
    shift: Vector,
    seen: Rectangle,
    scrolled: Option<(Vector, Rectangle)>,
    used: HashSet<u64>,
    focus: usize,
    wish: Option<(u64, Action)>,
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
        }
    }

    fn parent(&self) -> usize {
        *self.inside.last().expect("pencere hep içindedir")
    }

    /// Kimlik yerden, türden ve addan gelir; aynı öğe her çizimde aynı kimliği alır.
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

    fn finish(mut self, title: &str, scale: f32) -> TreeUpdate {
        title.clone_into(&mut self.items[0].facts.name);
        // Odaktaki grubun yerine seçili öğesi okunur.
        // Instead of the focused group, its selected item is read.
        let mut focus = self.items[self.focus].children.iter().copied();
        let focus = focus
            .find(|&index| self.items[index].facts.checked == Some(true))
            .unwrap_or(self.focus);
        let active = self.active(focus);
        let mut nodes = Vec::new();
        for (index, item) in self.items.iter().enumerate() {
            let mut node = item.node();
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
            nodes.push((NodeId(item.id), node));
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
    /// Odak listedeyken okunacak satır. Açılan liste pencerenin üstünde, ağacın sonundadır.
    /// The row to read while the focus is on a list. A list that opens is above the window, at the
    /// end of the tree.
    fn active(&self, focus: usize) -> Option<usize> {
        let current = |index: &usize| self.items[*index].facts.current;
        self.inner(focus, &current).or_else(|| {
            let open = self.items[focus].facts.expanded == Some(true);
            (0..self.items.len()).rev().filter(|_| open).find(current)
        })
    }

    /// İçindekilerden, satırların içindeki hücreler dahil, aranan ilk öğe.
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
    fn node(&self) -> Node {
        let facts = &self.facts;
        let mut node = Node::new(facts.role);
        if facts.role == Role::Label {
            node.set_value(self.texts.concat());
        } else if !facts.name.is_empty() {
            node.set_label(facts.name.as_str());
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
        if facts.pressable {
            node.add_action(Action::Click);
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

/// Düğmenin veya satırın içindeki yazı zaten onun adıdır.
/// The text inside a button or a row is already its name.
fn names_itself(role: Role) -> bool {
    matches!(
        role,
        Role::Button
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
            self.next = Some(index);
        }
    }
}
