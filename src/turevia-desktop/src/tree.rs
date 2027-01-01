//! Ağaç ve konum yolu.\
//! The tree and the path bar.

use std::rc::Rc;
use std::time::{Duration, Instant};

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::{Column, Space, button, container, responsive};
use iced::{Element, Length};
use turevia_data::{Below, Tree, TreeItem, TreeKey, TreeRow, hidden_steps};
use turevia_messages::Words;
use turevia_theme::{ButtonKind, Icon, size};

use crate::choice::Line;
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::short::Short;
use crate::ui::Ui;
use crate::{Button, MenuButton, MenuItem};

/// Her düzeyin içeri girme payı.\
/// How far each level goes in.
const STEP: f32 = size::GAP * 2.5;

/// İkinci basış bu süre içinde gelirse çift tıklama sayılır.\
/// A second press within this time counts as a double click.
const TWICE: Duration = Duration::from_millis(400);

/// Harfin ortalama genişliğinin yazı boyuna oranı.\
/// The average width of a letter compared with the size of the text.
const LETTER: f32 = 0.55;

type ByName<'a, T> = Box<dyn Fn(&str) -> T + 'a>;

/// Dalları açılıp kapanan ağaç: klasörler ve dosyalar gibi. Tab ağaçta bir kez durur, oklarla
/// gezilir.\
/// A tree whose branches open and close, such as folders and files. Tab stops once at the tree and
/// the arrows walk through it.
pub struct TreeView<'a, Message> {
    ui: Ui,
    label: String,
    items: Vec<TreeItem>,
    tree: Tree,
    height: f32,
    icon: Option<ByName<'a, Icon>>,
    on_load: Option<ByName<'a, Message>>,
    on_change: Box<dyn Fn(Tree) -> Message + 'a>,
}

impl<'a, Message: Clone + 'a> TreeView<'a, Message> {
    /// `label` ekran okuyucuda okunan addır. `on_change` açık dalların ve seçili satırın yeni
    /// hâlini alır.\
    /// `label` is the name read by the screen reader. `on_change` takes the new state of the open
    /// branches and the chosen row.
    pub fn new(
        ui: &Ui,
        label: impl Into<String>,
        items: Vec<TreeItem>,
        tree: &Tree,
        on_change: impl Fn(Tree) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            items,
            tree: tree.clone(),
            height: f32::INFINITY,
            icon: None,
            on_load: None,
            on_change: Box::new(on_change),
        }
    }

    /// Satırın simgesi; kısa adını alır. Verilmezse dalda klasör, ötekilerde dosya görünür.\
    /// The icon of a row; takes its short name. If it is not given, a branch shows a folder and
    /// the others a file.
    #[must_use]
    pub fn icon(mut self, icon: impl Fn(&str) -> Icon + 'a) -> Self {
        self.icon = Some(Box::new(icon));
        self
    }

    /// İçeriği henüz yüklenmemiş dal açılınca gönderilecek ileti.\
    /// The message to send when a branch whose content is not loaded yet is opened.
    #[must_use]
    pub fn on_load(mut self, on_load: impl Fn(&str) -> Message + 'a) -> Self {
        self.on_load = Some(Box::new(on_load));
        self
    }

    /// En çok bu kadar uzar; sığmayan satırlar ağacın içinde kayar.\
    /// It grows this high at most; the rows that do not fit scroll inside the tree.
    #[must_use]
    pub fn max_height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn is_waiting(&self, row: &TreeRow<'_>) -> bool {
        row.item.below == Below::Later && self.tree.is_open(&row.item.id)
    }

    fn view(&self, state: &State) -> Element<'a, Event> {
        let ui = &self.ui;
        let focus = self.tree.focus(&self.items);
        let mut lines = Vec::new();
        for row in self.tree.rows(&self.items) {
            lines.push(self.row(&row, focus == Some(row.item.id.as_str()), state.ring));
            if self.is_waiting(&row) {
                let level = STEP * row.level as f32 + size::BUTTON;
                let wait = container(ui.loading(None)).height(size::BUTTON);
                let space = Space::new().width(level).into();
                lines.push(ui.row(vec![space, wait.into()]).into());
            }
        }
        let rtl = ui.rtl();
        let keys = move |key| {
            Some(Event::Key(match key {
                Named::ArrowUp => TreeKey::Up,
                Named::ArrowDown => TreeKey::Down,
                Named::ArrowRight if rtl => TreeKey::Out,
                Named::ArrowLeft if rtl => TreeKey::In,
                Named::ArrowRight => TreeKey::In,
                Named::ArrowLeft => TreeKey::Out,
                Named::Home => TreeKey::First,
                Named::End => TreeKey::Last,
                Named::Enter | Named::Space => return Some(Event::Enter),
                _ => return None,
            }))
        };
        let area = ui.bare_scroll(Column::with_children(lines));
        let area = area.id(state.area.clone()).width(Length::Fill);
        let area = container(area).max_height(self.height);
        Part::new(Role::Tree, self.label.clone(), area)
            .keys(ui, keys)
            .ring_inside(Event::Ring)
            .into()
    }

    fn row(&self, row: &TreeRow<'_>, current: bool, ring: bool) -> Element<'a, Event> {
        let (ui, colors) = (&self.ui, self.ui.colors());
        let (id, label) = (&row.item.id, &row.item.label);
        let branch = row.item.is_branch();
        let open = branch && self.tree.is_open(id);
        let chosen = self.tree.chosen() == Some(id.as_str());
        let arrow: Element<'a, Event> = if branch {
            let icon = if open {
                Icon::ChevronDown
            } else {
                Icon::ChevronEnd
            };
            let icon = container(ui.icon(icon, colors.muted)).center(size::BUTTON);
            button(icon)
                .padding(0)
                .on_press(Event::Toggle(id.clone()))
                .style(|_, _| button::Style::default())
                .into()
        } else {
            Space::new().width(size::BUTTON).into()
        };
        let own = match &self.icon {
            Some(icon) => icon(id),
            None if branch => Icon::Folder,
            None => Icon::File,
        };
        let level = STEP * (row.level - 1) as f32;
        let content = ui.row(vec![
            Space::new().width(level).into(),
            arrow,
            ui.icon(own, colors.muted),
            Space::new().width(size::GAP).into(),
            Short::new(ui, label.clone()).into(),
        ]);
        let line = Line {
            content: content.spacing(0).into(),
            chosen,
            current: current && ring,
            message: Some(Event::Choose(id.clone())),
        };
        let mut part = Part::new(Role::TreeItem, label.clone(), line.draw(ui));
        part.facts.selected = Some(chosen);
        part.facts.current = current;
        part.facts.expanded = branch.then_some(open);
        part.facts.tell_state(ui);
        part.facts.place = Some([row.level, row.place, row.count]);
        part.on_press(Event::Choose(id.clone())).into()
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        let (mut tree, items) = (self.tree.clone(), &self.items);
        let focus = tree.focus(items).unwrap_or_default().to_owned();
        let (id, act) = match event {
            Event::Ring(ring) => {
                state.ring = ring;
                return Wish::NONE;
            }
            Event::Key(key) => (focus, Some(key)),
            Event::Enter => {
                tree.choose(&focus, items);
                (focus, None)
            }
            Event::Toggle(id) => {
                tree.toggle(&id, items);
                (id, None)
            }
            Event::Choose(id) => {
                let now = Instant::now();
                let twice = |(last, at): (String, Instant)| last == id && now < at + TWICE;
                tree.choose(&id, items);
                if state.pressed.take().is_some_and(twice) {
                    tree.toggle(&id, items);
                } else {
                    state.pressed = Some((id.clone(), now));
                }
                (id, None)
            }
        };
        if let Some(key) = act {
            tree.press(key, items);
        }
        if tree == self.tree {
            return Wish::NONE;
        }
        // Dal her açılışta değil, kapalıyken açılınca yüklenir.
        // A branch is loaded when it goes from closed to open, not at every change.
        let opened = tree.is_open(&id) && !self.tree.is_open(&id);
        let rows = tree.rows(items);
        let later = |row: &TreeRow<'_>| row.item.id == id && row.item.below == Below::Later;
        let loads = opened && rows.iter().any(later);
        let here = tree.focus(items);
        let at = rows
            .iter()
            .position(|row| Some(row.item.id.as_str()) == here);
        let waiting = rows.iter().take(at.unwrap_or_default());
        let waiting =
            waiting.filter(|row| row.item.below == Below::Later && tree.is_open(&row.item.id));
        let top = (at.unwrap_or_default() + waiting.count()) as f32 * size::BUTTON;
        drop(rows);
        out.push((self.on_change)(tree));
        if let Some(on_load) = self.on_load.as_ref().filter(|_| loads) {
            out.push(on_load(&id));
        }
        Wish::show(state.area.clone(), top, size::BUTTON)
    }
}

struct State {
    area: Id,
    ring: bool,
    /// Son basılan satır ve basıldığı an.\
    /// The row pressed last and the moment it was pressed.
    pressed: Option<(String, Instant)>,
}

#[derive(Debug, Clone)]
enum Event {
    Key(TreeKey),
    Enter,
    Choose(String),
    Toggle(String),
    Ring(bool),
}

impl<'a, Message: Clone + 'a> From<TreeView<'a, Message>> for Element<'a, Message> {
    fn from(own: TreeView<'a, Message>) -> Self {
        let own = Rc::new(own);
        let start = || State {
            area: Id::unique(),
            ring: false,
            pressed: None,
        };
        let shown = Rc::clone(&own);
        let view = move |state: &State| shown.view(state);
        let update =
            move |state: &mut State, event, out: &mut Vec<Message>| own.update(state, event, out);
        Local::new(None, start, view, update).into()
    }
}

impl Ui {
    /// Bulunulan yerin yolu: “Arşiv › 2026 › Aralık”. Sığmayınca ortadaki adımlar menüye girer.
    /// `steps` adımların kısa adları ve yazılarıdır, kökten bulunulan yere; `on_go` basılan adımın
    /// kısa adını alır.\
    /// The path of the current place: “Archive › 2026 › December”. When it does not fit, the steps
    /// in the middle go into a menu. `steps` are the short names and the texts of the steps, from
    /// the root to the current place; `on_go` takes the short name of the pressed step.
    pub fn path<'a, Message: Clone + 'a>(
        &self,
        steps: Vec<(String, String)>,
        on_go: impl Fn(&str) -> Message + 'a,
    ) -> Element<'a, Message> {
        let ui = *self;
        let words = Words::of(&ui.locale);
        let labels: Vec<_> = steps.iter().map(|step| step.1.clone()).collect();
        let bar = responsive(move |room| {
            let room = room.width / (size::TEXT * LETTER);
            let hidden = hidden_steps(&labels, room.into());
            let last = steps.len().saturating_sub(1);
            let mut all: Vec<Element<'a, Message>> = Vec::new();
            for (at, (id, label)) in steps.iter().enumerate() {
                if hidden.contains(&at) && at != hidden.start {
                    continue;
                }
                if hidden.contains(&at) {
                    let row = |(id, label): &(String, String)| {
                        MenuItem::new(label.clone()).on_press(on_go(id))
                    };
                    let rows = steps[hidden.clone()].iter().map(row).collect();
                    let name = words.middle_steps;
                    all.push(MenuButton::only_icon(&ui, Icon::More, name, rows).into());
                } else if at == last {
                    let words = Short::new(&ui, label.clone()).strong();
                    let words = container(words).padding([0.0, size::GAP]);
                    all.push(Part::new(Role::ListItem, label.clone(), words).into());
                } else {
                    let step = Button::new(&ui, label.clone()).kind(ButtonKind::Quiet);
                    all.push(step.tight().on_press(on_go(id)).into());
                }
                if at != last {
                    all.push(ui.sized_icon(
                        Icon::ChevronEnd,
                        crate::ui::paint(ui.colors().muted),
                        16.0,
                    ));
                }
            }
            ui.row(all).spacing(0).into()
        });
        let bar = bar.width(Length::Fill).height(size::BUTTON);
        Part::new(Role::Navigation, words.path, bar).into()
    }
}
