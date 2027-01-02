//! Hesap tablosunun hücreleri. Bütün tablo tek öğedir; yalnız görünen hücreler çizilir ve yalnız
//! açık hücrede kutu bulunur.\
//! The cells of a sheet. The whole table is one item; only the visible cells are drawn and only the
//! open cell holds a box.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use accesskit::Role;
use iced::advanced::clipboard::Kind as Board;
use iced::advanced::mouse::{Click, click};
use iced::advanced::text::Paragraph as _;
use iced::advanced::widget::operation::Focusable;
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, overlay, renderer};
use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::{Border, Element, Length, Point, Rectangle, Size, Theme, Vector, mouse, touch};
use turevia_data::{Cell, Sheet, SheetColumn, SheetHeld, SheetKind, SheetPlace, SheetWork};
use turevia_messages::Words;
use turevia_theme::{Color, Icon, size};

use crate::cells::{ROW, mirrored, spread};
use crate::choice::Mark;
use crate::frame::LINE;
use crate::part::{Facts, Talk};
use crate::sheet::Event;
use crate::short::{Paragraph, cut, write};
use crate::ui::{Ui, paint};
use crate::watch::Inside;

/// Sıra numarası sütununun eni.\
/// The width of the column of row numbers.
const NUMBER: f32 = 48.0;
/// Sütunun kendiliğinden alabileceği en küçük ve en büyük en.\
/// The smallest and the largest width a column can take by itself.
const WIDTH: [f32; 2] = [112.0, 352.0];
/// Kutusunda takvim düğmesi de duran tarih ve saat sütununun en küçük eni.\
/// The smallest width of a date or time column, whose box also holds a calendar button.
const DATED: f32 = 152.0;
/// Hücredeki yazının iki yanındaki boşluk.\
/// The space on both sides of the text in a cell.
const SIDE: f32 = size::GAP * 1.5;
/// Değişen hücrenin zeminindeki uyarı renginin payı.\
/// The share of the warning color in the ground of a changed cell.
const CHANGED: f32 = 0.16;
/// Yana kayan tablonun altında çubuğa kalan yer.\
/// The room left for the bar under a table that scrolls sideways.
const BAR: f32 = 12.0;

/// Her yerde yeniden çizilen işaretler: açık ve kapalı anahtar, artı.\
/// The marks drawn again everywhere: a switch that is on and off, and a plus.
const ON: usize = 0;
const OFF: usize = 1;
const PLUS: usize = 2;

pub(crate) struct SheetCells<'a> {
    pub ui: Ui,
    pub id: Id,
    pub label: String,
    pub heads: Vec<String>,
    pub sheet: Rc<RefCell<Sheet>>,
    pub marks: [Element<'a, Event>; 3],
    pub editor: Option<Element<'a, Event>>,
    pub at_top: bool,
}

#[derive(Default)]
struct State {
    focused: bool,
    /// Açık kutunun hücresi; kutu başka hücreye geçince baştan kurulur.\
    /// The cell of the open box; the box is set up from the start when it goes to another cell.
    open: Option<SheetPlace>,
    /// Fare basılı tutularak seçiliyor mu?\
    /// Is something being chosen with the mouse held down?
    held: bool,
    click: Option<(Click, SheetPlace)>,
    keys: Modifiers,
    /// Ekran okuyucunun basılmasını istediği hücre.\
    /// The cell the screen reader asked to be pressed.
    asked: Option<SheetPlace>,
    /// Sütunların başı ve eni; ilki sıra numarasıdır.\
    /// The start and the width of the columns; the first one is the row number.
    columns: Vec<(f32, f32)>,
    texts: Vec<Vec<String>>,
    /// Yazılmış sözler; `true` başlıktır. Yazı değişmedikçe yeniden ölçülmez.\
    /// The written words; `true` is a heading. They are not measured again unless the text changes.
    written: HashMap<(String, bool), Paragraph>,
    /// Sütununa sığmayan yazıların, o ene kısaltılmış hâli.\
    /// The texts that do not fit into their column, shortened to its width.
    short: HashMap<(String, bool, u32), Paragraph>,
}

impl Focusable for State {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

impl State {
    /// Sütuna sığan yazı.\
    /// The text that fits into the column.
    fn fitting(&self, text: &str, head: bool, room: f32) -> Option<&Paragraph> {
        let key = (text.to_owned(), head, room.to_bits());
        let short = self.short.get(&key);
        short.or_else(|| self.written.get(&(key.0, head)))
    }
}

/// Hücredeki yazının yaslandığı yer.\
/// Where the content of a cell leans.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lean {
    Start,
    Middle,
    End,
}

fn lean(kind: &SheetKind) -> Lean {
    match kind {
        SheetKind::Switch => Lean::Middle,
        kind if kind.column().is_number() => Lean::End,
        _ => Lean::Start,
    }
}

impl<'a> SheetCells<'a> {
    pub(crate) fn marks(ui: &Ui) -> [Element<'a, Event>; 3] {
        let muted = paint(ui.colors().muted);
        [
            ui.mark(Mark::Switch, true, false),
            ui.mark(Mark::Switch, false, false),
            ui.sized_icon(Icon::Add, muted, 16.0),
        ]
    }

    /// Hücrenin tablodaki yeri; ilk sütun 1'dir, 0 sıra numarasıdır.\
    /// The place of the cell in the table; the first column is 1, and 0 is the row number.
    fn cell(&self, state: &State, row: usize, column: usize, table: Rectangle) -> Rectangle {
        let (x, width) = state.columns.get(column).copied().unwrap_or_default();
        Rectangle {
            x: table.x + mirrored(self.ui.rtl(), table.width, x, width),
            y: table.y + ROW * (row + 1) as f32,
            width,
            height: ROW,
        }
    }

    /// Görünen alanın üstünde duran başlık satırı.\
    /// The row of headings that stays at the top of the visible area.
    fn head(&self, table: Rectangle, viewport: &Rectangle) -> Rectangle {
        let rows = ROW * self.sheet.borrow().len() as f32;
        Rectangle {
            y: viewport.y.clamp(table.y, table.y + rows),
            height: ROW,
            ..table
        }
    }

    /// Farenin üstünde durduğu hücre.\
    /// The cell the mouse is on.
    fn under(
        &self,
        state: &State,
        table: Rectangle,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) -> Option<SheetPlace> {
        let place = cursor.position_over(table)?;
        if !viewport.contains(place) || self.head(table, viewport).contains(place) {
            return None;
        }
        let row = ((place.y - table.y) / ROW) as usize;
        let row = row.checked_sub(1)?;
        let mut columns = 1..state.columns.len();
        let column = columns.find(|at| self.cell(state, row, *at, table).contains(place))?;
        (row < self.sheet.borrow().len()).then_some((row, column - 1))
    }

    /// Anahtarın hücredeki yeri.\
    /// The place of the switch in its cell.
    fn switch(cell: Rectangle, own: Size) -> Rectangle {
        Rectangle::new(
            Point::new(
                cell.x + (cell.width - own.width) / 2.0,
                cell.y + (cell.height - own.height) / 2.0,
            ),
            own,
        )
    }

    fn is_switch(&self, column: usize) -> bool {
        let sheet = self.sheet.borrow();
        *sheet.columns()[column].kind() == SheetKind::Switch
    }

    fn measure(&self, state: &mut State, room: f32) {
        let sheet = self.sheet.borrow();
        let (locale, count) = (&self.ui.locale, sheet.columns().len());
        let row = |row| (0..count).map(move |at| (row, at));
        state.texts = (0..sheet.len())
            .map(|at| row(at).map(|place| sheet.text(place, locale)).collect())
            .collect();
        let mut old = std::mem::take(&mut state.written);
        let least = |column: &SheetColumn| match column.kind() {
            SheetKind::Date(_) | SheetKind::Time(_) => DATED,
            _ => WIDTH[0],
        };
        let mut widths: Vec<_> = sheet.columns().iter().map(least).collect();
        let heads = self
            .heads
            .iter()
            .enumerate()
            .map(|(at, text)| (at, text, true));
        let cells = state.texts.iter().flat_map(|row| row.iter().enumerate());
        for (at, text, head) in heads.chain(cells.map(|(at, text)| (at, text, false))) {
            let key = (text.clone(), head);
            let own = state.written.entry(key).or_insert_with_key(|key| {
                let font = if head {
                    self.ui.strong()
                } else {
                    self.ui.font()
                };
                old.remove(key)
                    .unwrap_or_else(|| write(text, font, size::TEXT))
            });
            widths[at] = widths[at].max(own.min_width().ceil() + SIDE * 2.0);
        }
        let numbers = sheet.len().to_string().len() as f32 * size::TEXT + size::GAP * 2.0;
        let mut all = vec![NUMBER.max(numbers)];
        all.extend(widths.into_iter().map(|width| width.min(WIDTH[1])));
        spread(&mut all, room, |at| at > 0);
        let mut x = 0.0;
        state.columns = all
            .into_iter()
            .map(|width| {
                x += width;
                (x - width, width)
            })
            .collect();
        let mut old = std::mem::take(&mut state.short);
        for ((text, head), own) in &state.written {
            for (_, width) in &state.columns[1..] {
                let room = width - SIDE * 2.0;
                if own.min_width().ceil() > room {
                    let key = (text.clone(), *head, room.to_bits());
                    let font = if *head {
                        self.ui.strong()
                    } else {
                        self.ui.font()
                    };
                    let own = old.remove(&key);
                    let own = own.unwrap_or_else(|| cut(text, font, size::TEXT, room));
                    state.short.insert(key, own);
                }
            }
        }
    }

    fn press(
        &self,
        state: &mut State,
        place: SheetPlace,
        over_mark: bool,
        at: Point,
        shell: &mut Shell<'_, Event>,
    ) {
        (state.focused, state.held) = (true, true);
        let before = state.click.filter(|(_, last)| *last == place);
        let click = Click::new(at, mouse::Button::Left, before.map(|(click, _)| click));
        state.click = Some((click, place));
        let twice = click.kind() == click::Kind::Double;
        let is_switch = self.is_switch(place.1);
        shell.publish(if state.keys.shift() {
            Event::Extend(place)
        } else if is_switch && over_mark {
            Event::Turn(place)
        } else if twice && !is_switch {
            state.held = false;
            Event::Open(place)
        } else {
            Event::Select(place)
        });
        shell.capture_event();
    }

    /// Tuşun tabloda yaptığı iş. `typing`, imlecin açık kutuda olduğudur.\
    /// What the key does in the table. `typing` is whether the caret is in the open box.
    fn work(&self, event: &keyboard::Event, typing: bool) -> Option<SheetWork> {
        let keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            text,
            ..
        } = event
        else {
            return None;
        };
        let held = SheetHeld {
            shift: modifiers.shift(),
            command: modifiers.command(),
            alt: modifiers.alt(),
        };
        let name = match key {
            Key::Named(Named::Space) => " ".to_owned(),
            Key::Named(named) => format!("{named:?}"),
            // Harf düzeni Latin olmasa da kısayol aynı yerdedir.
            // The shortcut is in the same place even if the layout is not Latin.
            _ if held.command => key.to_latin(*physical_key)?.to_string(),
            Key::Character(own) => text.as_ref().unwrap_or(own).to_string(),
            Key::Unidentified => return None,
        };
        let sheet = self.sheet.borrow();
        let is_letter = name.chars().count() == 1 && !held.command && !held.alt;
        if sheet.open().is_some() && !typing && is_letter {
            return Some(SheetWork::Start(Some(name)));
        }
        sheet.key(&name, held, self.ui.rtl())
    }

    /// Kopyalar veya yapıştırır; tuş bunlardan biriyse `true` verir.\
    /// Copies or pastes; it gives `true` if the key is one of these.
    fn board(
        &self,
        event: &keyboard::Event,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Event>,
    ) -> bool {
        let keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            ..
        } = event
        else {
            return false;
        };
        let sheet = self.sheet.borrow();
        if !modifiers.command() || sheet.open().is_some() {
            return false;
        }
        match key.to_latin(*physical_key) {
            Some('c') => {
                if let Some(text) = sheet.copy(&self.ui.locale) {
                    clipboard.write(Board::Standard, text);
                }
            }
            Some('v') => {
                let text = clipboard.read(Board::Standard);
                let text = text.filter(|text| !text.is_empty());
                text.into_iter()
                    .for_each(|text| shell.publish(Event::Paste(text)));
            }
            _ => return false,
        }
        true
    }

    fn told(&self, sheet: &Sheet, place: SheetPlace, text: &str) -> Facts {
        let on = *sheet.value(place) == Cell::On;
        let is_switch = *sheet.columns()[place.1].kind() == SheetKind::Switch;
        let mut facts = Facts {
            role: Role::GridCell,
            name: self.heads[place.1].clone(),
            value: (!is_switch).then(|| text.to_owned()),
            checked: is_switch.then_some(on),
            selected: Some(sheet.is_chosen(place)),
            current: sheet.place() == place && sheet.open().is_none(),
            wrong: sheet.error(place).is_some(),
            disabled: !sheet.can_edit(place),
            pressable: true,
            ..Facts::default()
        };
        facts.tell_state(&self.ui);
        facts
    }

    /// Hücrenin zemini ve çerçevesi.\
    /// The ground and the frame of a cell.
    fn face(&self, sheet: &Sheet, place: SheetPlace) -> (Color, Option<Color>) {
        let colors = self.ui.colors();
        let ground = if sheet.is_chosen(place) {
            colors.selected
        } else if sheet.before(place, &self.ui.locale).is_some() {
            colors.surface.mix(colors.warning, CHANGED)
        } else {
            colors.surface
        };
        let edge = if sheet.place() == place {
            Some(colors.accent)
        } else {
            sheet.error(place).map(|_| colors.danger)
        };
        (ground, edge)
    }
}

/// Zemini boyanan ve istenirse kenarı çizilen dörtgen.\
/// A rectangle whose ground is painted and, if asked, whose edge is drawn.
fn fill(renderer: &mut iced::Renderer, bounds: Rectangle, ground: Color, edge: Option<Color>) {
    let border = edge.map_or_else(Border::default, |color| Border {
        color: paint(color),
        width: size::FOCUS,
        radius: 0.0.into(),
    });
    let quad = renderer::Quad {
        bounds,
        border,
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, paint(ground));
}

/// Yazıyı hücrenin ortasına, yaslandığı yana yazar; yazdığı yeri verir.\
/// Writes the text in the middle of the cell, on the side it leans on; gives where it wrote.
fn put(
    renderer: &mut iced::Renderer,
    words: &Paragraph,
    cell: Rectangle,
    right: bool,
    color: Color,
    viewport: &Rectangle,
) -> Rectangle {
    let own = Size::new(words.min_width(), size::TEXT * LINE);
    let x = if right {
        cell.x + cell.width - SIDE - own.width
    } else {
        cell.x + SIDE
    };
    let at = Point::new(x, cell.y + (cell.height - own.height) / 2.0);
    if let Some(clip) = cell.intersection(viewport) {
        use iced::advanced::text::Renderer as _;
        renderer.fill_paragraph(words, at, paint(color), clip);
    }
    Rectangle::new(at, own)
}

impl Widget<Event, Theme, iced::Renderer> for SheetCells<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            open: self.editor.as_ref().map(|_| self.sheet.borrow().place()),
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        let all = self.marks.iter().chain(&self.editor);
        all.map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        for (mark, tree) in self.marks.iter().zip(&mut tree.children) {
            tree.diff(mark);
        }
        let state: &mut State = tree.state.downcast_mut();
        let open = self.editor.as_ref().map(|_| self.sheet.borrow().place());
        let same = std::mem::replace(&mut state.open, open) == open;
        match (&self.editor, tree.children.get_mut(self.marks.len())) {
            (Some(editor), Some(tree)) if same => tree.diff(editor),
            (editor, _) => {
                tree.children.truncate(self.marks.len());
                tree.children.extend(editor.as_ref().map(Tree::new));
            }
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let state: &mut State = tree.state.downcast_mut();
        let room = limits.min().width;
        self.measure(state, room);
        let width = state.columns.iter().map(|(_, width)| width).sum::<f32>();
        let bar = if width > room + 1.0 { BAR } else { 0.0 };
        let (len, place) = {
            let sheet = self.sheet.borrow();
            (sheet.len(), sheet.place())
        };
        let own = Size::new(width.max(room), ROW * (len + 1) as f32 + bar);
        let table = Rectangle::with_size(own);
        let free = layout::Limits::new(Size::ZERO, own);
        let mut nodes = Vec::new();
        let (marks, editor) = tree.children.split_at_mut(self.marks.len());
        for (mark, tree) in self.marks.iter_mut().zip(marks) {
            nodes.push(mark.as_widget_mut().layout(tree, renderer, &free));
        }
        let cell = self.cell_of(state, place, table);
        if let Some((editor, tree)) = self.editor.as_mut().zip(editor.first_mut()) {
            let limits = layout::Limits::new(Size::ZERO, cell.size());
            let node = editor.as_widget_mut().layout(tree, renderer, &limits);
            nodes.push(node.move_to(cell.position()));
        }
        layout::Node::with_children(own, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let table = layout.bounds();
        let state: &mut State = tree.state.downcast_mut();
        let sheet = self.sheet.borrow().clone();
        let own = |role, name: &str| Facts {
            role,
            name: name.to_owned(),
            ..Facts::default()
        };
        let told = |facts| Talk {
            facts,
            ..Talk::default()
        };
        let mut grid = own(Role::Grid, &self.label);
        grid.focusable = true;
        operation.custom(Some(&self.id), table, &mut told(grid));
        let mut asked = None;
        let words = Words::of(&self.ui.locale);
        let editor = tree.children.get_mut(self.marks.len());
        // Hücreler gezilirken tablo da okunur; kutu o sırada ayrı durur.
        // The table is read too while the cells are walked; the box stands apart meanwhile.
        let mut own_editor = self.editor.take();
        let mut editor = own_editor.as_mut().zip(editor);
        operation.traverse(&mut |operation| {
            // Hücre, üstünde duran başlığın altında kalmasın diye bir satır yukarısıyla görünür.
            // The cell is made visible with the row above it so that it does not stay under the
            // heading that stands over it.
            let here = self.cell(state, sheet.place().0, sheet.place().1 + 1, table);
            let here = Rectangle {
                y: here.y - ROW,
                height: here.height + ROW,
                ..here
            };
            operation.focusable(Some(&self.id), here, state);
            let place = |row: usize| Rectangle {
                y: table.y + ROW * row as f32,
                height: ROW,
                ..table
            };
            operation.custom(None, place(0), &mut told(own(Role::Row, "")));
            operation.traverse(&mut |operation| {
                for (at, head) in self.heads.iter().enumerate() {
                    let mut bounds = self.cell(state, 0, at + 1, table);
                    bounds.y = table.y;
                    let mut talk = told(own(Role::ColumnHeader, head));
                    operation.custom(None, bounds, &mut talk);
                }
            });
            for (row, texts) in state.texts.iter().enumerate().take(sheet.len()) {
                operation.custom(None, place(row + 1), &mut told(own(Role::Row, "")));
                operation.traverse(&mut |operation| {
                    let name = if sheet.is_blank(row) {
                        words.new_record.to_owned()
                    } else {
                        (row + 1).to_string()
                    };
                    let bounds = self.cell(state, row, 0, table);
                    operation.custom(None, bounds, &mut told(own(Role::RowHeader, &name)));
                    for (at, text) in texts.iter().enumerate() {
                        let mut talk = told(self.told(&sheet, (row, at), text));
                        let bounds = self.cell(state, row, at + 1, table);
                        operation.custom(None, bounds, &mut talk);
                        asked = asked.or(talk.press.then_some((row, at)));
                        if sheet.place() == (row, at)
                            && let Some((editor, tree)) = &mut editor
                            && let Some(layout) = layout.children().nth(self.marks.len())
                        {
                            operation.traverse(&mut |operation| {
                                let editor = editor.as_widget_mut();
                                editor.operate(tree, layout, renderer, operation);
                            });
                        }
                    }
                });
            }
        });
        state.asked = asked.or(state.asked);
        self.editor = own_editor;
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &iced::Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Event>,
        viewport: &Rectangle,
    ) {
        let mut inside = Inside::default();
        let editor = tree.children.get_mut(self.marks.len());
        let place = layout.children().nth(self.marks.len());
        let editor = self.editor.as_mut().zip(editor).zip(place);
        if let Some(((editor, tree), layout)) = editor {
            let editor = editor.as_widget_mut();
            editor.update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
            if matches!(event, iced::Event::Keyboard(_)) {
                editor.operate(tree, layout, renderer, &mut inside);
            }
        }
        let (table, typing) = (layout.bounds(), inside.0);
        let state: &mut State = tree.state.downcast_mut();
        if let Some(place) = state.asked.take() {
            shell.publish(if self.is_switch(place.1) {
                Event::Turn(place)
            } else {
                Event::Select(place)
            });
        }
        let under = self.under(state, table, cursor, viewport);
        match event {
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | iced::Event::Touch(touch::Event::FingerPressed { .. }) => {
                state.focused = false;
                let place = under.filter(|place| state.open != Some(*place));
                if let Some((place, at)) = place.zip(cursor.position())
                    && !shell.is_event_captured()
                {
                    let cell = self.cell_of(state, place, table);
                    let mark = layout.children().next();
                    let mark = mark.map(|mark| Self::switch(cell, mark.bounds().size()));
                    let over = mark.is_some_and(|mark| mark.expand(size::GAP / 2.0).contains(at));
                    self.press(state, place, over, at, shell);
                }
            }
            iced::Event::Mouse(mouse::Event::CursorMoved { .. }) if state.held => {
                let place = under.filter(|place| *place != self.sheet.borrow().place());
                if let Some(place) = place {
                    shell.publish(Event::Extend(place));
                }
            }
            iced::Event::Mouse(mouse::Event::ButtonReleased(_))
            | iced::Event::Touch(
                touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. },
            ) => state.held = false,
            iced::Event::Keyboard(keyboard::Event::ModifiersChanged(keys)) => state.keys = *keys,
            iced::Event::Keyboard(event)
                if (state.focused || typing) && !shell.is_event_captured() =>
            {
                if self.board(event, clipboard, shell) {
                    shell.capture_event();
                } else if let Some(work) = self.work(event, typing) {
                    shell.publish(Event::Work(work));
                    shell.capture_event();
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let state: &State = tree.state.downcast_ref();
        let under = self.under(state, layout.bounds(), cursor, viewport);
        let at = self.marks.len();
        if under.is_some()
            && under == state.open
            && let Some(editor) = &self.editor
            && let Some((tree, layout)) = tree.children.get(at).zip(layout.children().nth(at))
        {
            let editor = editor.as_widget();
            return editor.mouse_interaction(tree, layout, cursor, viewport, renderer);
        }
        if under.is_some() {
            mouse::Interaction::Cell
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state: &State = tree.state.downcast_ref();
        let (table, sheet) = (layout.bounds(), self.sheet.borrow());
        let (colors, rtl) = (*self.ui.colors(), self.ui.rtl());
        let line = |renderer: &mut iced::Renderer, cell: Rectangle, last: bool, foot: bool| {
            let x = if rtl {
                cell.x
            } else {
                cell.x + cell.width - 1.0
            };
            let end = Rectangle {
                x,
                width: 1.0,
                ..cell
            };
            let under = Rectangle {
                y: cell.y + cell.height - 1.0,
                height: 1.0,
                ..cell
            };
            let sides = [(end, !last), (under, foot)];
            for (bounds, _) in sides.into_iter().filter(|(_, on)| *on) {
                fill(renderer, bounds, colors.line, None);
            }
        };
        let mark = |renderer: &mut iced::Renderer, at: usize, cell: Rectangle| {
            let node = layout.children().nth(at);
            let Some((tree, node)) = tree.children.get(at).zip(node) else {
                return;
            };
            let to = Self::switch(cell, node.bounds().size()).position() - node.position();
            renderer.with_translation(to, |renderer| {
                let mark = self.marks[at].as_widget();
                let seen = *viewport - to;
                mark.draw(tree, renderer, theme, style, node, cursor, &seen);
            });
        };
        let count = sheet.columns().len();
        let first = ((viewport.y - table.y) / ROW - 1.0).max(0.0) as usize;
        let last = ((viewport.y + viewport.height - table.y) / ROW).max(0.0) as usize;
        for row in first..last.min(sheet.len()) {
            let (gone, blank) = (sheet.is_removed(row), sheet.is_blank(row));
            let foot = row + 1 < sheet.len();
            let number = self.cell(state, row, 0, table);
            line(renderer, number, false, foot);
            if blank {
                mark(renderer, PLUS, number);
            } else {
                let words = iced::advanced::Text {
                    content: (row + 1).to_string(),
                    bounds: number.size(),
                    size: size::TEXT.into(),
                    line_height: iced::widget::text::LineHeight::Relative(LINE),
                    font: self.ui.font(),
                    align_x: iced::widget::text::Alignment::Center,
                    align_y: iced::alignment::Vertical::Center,
                    shaping: iced::widget::text::Shaping::Basic,
                    wrapping: iced::widget::text::Wrapping::None,
                };
                if let Some(clip) = number.intersection(viewport) {
                    use iced::advanced::text::Renderer as _;
                    renderer.fill_text(words, number.center(), paint(colors.muted), clip);
                }
            }
            for at in 0..count {
                let place = (row, at);
                let cell = self.cell(state, row, at + 1, table);
                if !cell.intersects(viewport) || state.open == Some(place) {
                    continue;
                }
                let (ground, edge) = self.face(&sheet, place);
                fill(renderer, cell, ground, None);
                line(renderer, cell, at + 1 == count, foot);
                if edge.is_some() {
                    fill(renderer, cell, ground, edge);
                }
                let own = lean(sheet.columns()[at].kind());
                if own == Lean::Middle {
                    let on = *sheet.value(place) == Cell::On;
                    mark(renderer, if on { ON } else { OFF }, cell);
                    continue;
                }
                let text = state.texts.get(row).and_then(|row| row.get(at));
                let words = text.and_then(|text| {
                    let text = Some(text).filter(|text| !text.is_empty())?;
                    state.fitting(text, false, cell.width - SIDE * 2.0)
                });
                if let Some(words) = words {
                    let ink = if gone { colors.muted } else { colors.text };
                    let right = (own == Lean::End) != rtl;
                    let written = put(renderer, words, cell, right, ink, viewport);
                    if gone {
                        let through = Rectangle {
                            y: written.center_y(),
                            height: 1.0,
                            ..written
                        };
                        fill(renderer, through, ink, None);
                    }
                }
            }
        }
        let at = self.marks.len();
        if let Some(editor) = &self.editor
            && let Some((tree, layout)) = tree.children.get(at).zip(layout.children().nth(at))
        {
            let editor = editor.as_widget();
            editor.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
        let head = self.head(table, viewport);
        let Some(clip) = head.intersection(viewport) else {
            return;
        };
        renderer.with_layer(clip, |renderer| {
            let corner = if self.at_top {
                size::PANEL_RADIUS - 1.0
            } else {
                0.0
            };
            let ground = renderer::Quad {
                bounds: clip,
                border: Border::default().rounded(iced::border::top(corner)),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(ground, paint(colors.selected));
            for at in 0..=count {
                let cell = Rectangle {
                    y: head.y,
                    ..self.cell(state, 0, at, table)
                };
                line(renderer, cell, at == count, true);
                let Some(column) = at.checked_sub(1) else {
                    continue;
                };
                let own = lean(sheet.columns()[column].kind());
                let room = cell.width - SIDE * 2.0;
                if let Some(words) = state.fitting(&self.heads[column], true, room) {
                    let cell = if own == Lean::Middle {
                        let aside = (cell.width - words.min_width()) / 2.0 - SIDE;
                        cell + Vector::new(if rtl { -aside } else { aside }, 0.0)
                    } else {
                        cell
                    };
                    let right = (own == Lean::End) != rtl;
                    put(renderer, words, cell, right, colors.accent, viewport);
                }
            }
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Event, Theme, iced::Renderer>> {
        let at = self.marks.len();
        let (editor, tree) = self.editor.as_mut().zip(tree.children.get_mut(at))?;
        let layout = layout.children().nth(at)?;
        let editor = editor.as_widget_mut();
        editor.overlay(tree, layout, renderer, viewport, translation)
    }
}

impl SheetCells<'_> {
    fn cell_of(&self, state: &State, place: SheetPlace, table: Rectangle) -> Rectangle {
        self.cell(state, place.0, place.1 + 1, table)
    }
}

impl<'a> From<SheetCells<'a>> for Element<'a, Event> {
    fn from(own: SheetCells<'a>) -> Self {
        Element::new(own)
    }
}
