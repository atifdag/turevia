//! Hesap tablosu: üst şeridi, düzenlenen hücreleri, yazıları ve düğmeleri.\
//! The sheet: its top bar, its edited cells, its texts and its buttons.

use std::cell::RefCell;
use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::widget::container;
use iced::{Element, Length};
use turevia_data::{Cell, Sheet, SheetChanges, SheetKey, SheetKind, SheetPlace, SheetWork};
use turevia_messages::{Words, sheet_error, sheet_note};
use turevia_theme::{ButtonKind, Icon, size};
use turevia_validation::Input;

use crate::cells::Roomy;
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::sheet_cells::SheetCells;
use crate::table::framed;
use crate::ui::Ui;
use crate::watch::Watch;
use crate::{Button, DateBox, Moment, Naming, SearchSelect, TextBox};

/// Satırların göründüğü alanın en büyük yüksekliği; uygulama başka vermezse budur.\
/// The largest height of the area the rows are seen in, unless the app gives another.
const HEIGHT: f32 = 480.0;

type Heading<'a> = Box<dyn Fn(&'static str) -> String + 'a>;

/// Hücreleri yerinde düzenlenen, değişiklikleri topluca kaydedilen tablo. Durumunu uygulama tutar,
/// `on_change` yeni hâlini alır.\
/// A table whose cells are edited in place and whose changes are saved together. The app keeps its
/// state; `on_change` takes the new one.
pub struct SheetView<'a, Message> {
    ui: Ui,
    label: String,
    sheet: Sheet,
    heading: Heading<'a>,
    on_change: Box<dyn Fn(Sheet) -> Message + 'a>,
    on_save: Box<dyn Fn(SheetChanges) -> Message + 'a>,
    busy: bool,
    height: f32,
    tools: Vec<Element<'a, Message>>,
}

impl<'a, Message: Clone + 'a> SheetView<'a, Message> {
    /// `label` ekran okuyucuda okunan addır, `heading` sütunun başlığını verir. Hatalı hücre varken
    /// `on_save` çalışmaz, o hücreye gidilir; kaydettikten sonra kayıtlar `Sheet::set_rows` ile
    /// yenilenir.\
    /// `label` is the name read by the screen reader; `heading` gives the heading of a column.
    /// While a cell has an error `on_save` does not run and that cell is shown; after saving, the
    /// records are renewed with `Sheet::set_rows`.
    pub fn new(
        ui: &Ui,
        label: impl Into<String>,
        sheet: &Sheet,
        heading: impl Fn(&'static str) -> String + 'a,
        on_change: impl Fn(Sheet) -> Message + 'a,
        on_save: impl Fn(SheetChanges) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            sheet: sheet.clone(),
            heading: Box::new(heading),
            on_change: Box::new(on_change),
            on_save: Box::new(on_save),
            busy: false,
            height: HEIGHT,
            tools: Vec::new(),
        }
    }

    /// Kaydediliyor mu?\
    /// Is it being saved?
    #[must_use]
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Satırların göründüğü alanın en büyük yüksekliği; sığmayan satırlar içeride kayar.\
    /// The largest height of the area the rows are seen in; rows that do not fit scroll inside.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Üst şeride uygulamanın düğmesini koyar.\
    /// Puts a button of the app in the top bar.
    #[must_use]
    pub fn tool(mut self, tool: impl Into<Element<'a, Message>>) -> Self {
        self.tools.push(tool.into());
        self
    }
}

/// Tabloda olan.\
/// What happened in the sheet.
#[derive(Clone)]
pub(crate) enum Event {
    Work(SheetWork),
    Select(SheetPlace),
    Extend(SheetPlace),
    Open(SheetPlace),
    Turn(SheetPlace),
    Paste(String),
    Edit(Input),
    Put(Cell),
    Remove,
    Discard,
    Save,
    Focus(bool),
}

struct State {
    grid: Id,
    editor: Id,
    watch: Id,
    /// Yapıştırılamayan hücrelerin sayısı; sonraki işte silinir.\
    /// The number of cells that could not be pasted; it is cleared by the next action.
    skipped: usize,
}

struct Shown<'a, Message> {
    own: SheetView<'a, Message>,
    /// Aynı anda gelen olayların her biri bir öncekinin bıraktığı tabloyu görür.\
    /// Each of the events that come together sees the sheet the one before left.
    sheet: Rc<RefCell<Sheet>>,
    /// Üst şerit yok; başlıklar kartın köşesine kadar çıkar.\
    /// There is no top bar; the headings reach the corners of the card.
    at_top: bool,
}

impl<'a, Message: Clone + 'a> Shown<'a, Message> {
    fn heading(&self, column: usize) -> String {
        let id = self.sheet.borrow().columns()[column].id();
        (self.own.heading)(id)
    }

    /// Açık hücrenin kutusu, takvimi veya listesi.\
    /// The box, the calendar or the list of the open cell.
    fn editor(&self, id: &Id) -> Option<Element<'a, Event>> {
        let sheet = self.sheet.borrow();
        let (ui, place) = (&self.own.ui, sheet.place());
        let input = sheet.open()?.clone();
        let own = sheet.value(place).clone();
        let naming = Naming::new(self.heading(place.1)).bare().snug();
        let naming = naming.id(id.clone()).told_outside();
        let down = Event::Work(SheetWork::Go(SheetKey::Down, false));
        let dated = |value: Input| {
            DateBox::new(ui, &naming, value, |moment| match moment {
                Moment::Typed(input) => Event::Edit(input),
                Moment::Day(day) => Event::Put(Cell::Date(day)),
                Moment::Time(time) => Event::Put(Cell::Time(time)),
                Moment::Clear => Event::Put(Cell::Empty),
            })
        };
        Some(match sheet.columns()[place.1].kind() {
            SheetKind::Choice(options) => {
                let labels = options.clone();
                let selected = match &own {
                    Cell::Choice(id, _) => Some(id.as_str()),
                    _ => None,
                };
                let put = move |id: Option<String>| {
                    let found = labels.iter().find(|(own, _)| Some(own) == id.as_ref());
                    Event::Put(found.map_or(Cell::Empty, |(id, label)| Cell::choice(id, label)))
                };
                SearchSelect::new(ui, &naming, options.clone(), selected, put)
                    .opened(input.text)
                    .on_submit(down)
                    .into()
            }
            SheetKind::Date(rule) => {
                let day = match own {
                    Cell::Date(day) => Some(day),
                    _ => None,
                };
                let limits = rule.days();
                dated(input).day(day, limits).on_submit(down).into()
            }
            SheetKind::Time(_) => {
                let time = match own {
                    Cell::Time(time) => Some(time),
                    _ => None,
                };
                dated(input).time(time).on_submit(down).into()
            }
            kind => {
                let field = TextBox::new(ui, &naming, input, Event::Edit).on_submit(down);
                if kind.column().is_number() {
                    field.number().into()
                } else {
                    field.into()
                }
            }
        })
    }

    fn view(&self, state: &State) -> Element<'a, Event> {
        let ui = &self.own.ui;
        let columns = self.sheet.borrow().columns().len();
        let grid = SheetCells {
            ui: *ui,
            id: state.grid.clone(),
            label: self.own.label.clone(),
            heads: (0..columns).map(|at| self.heading(at)).collect(),
            sheet: Rc::clone(&self.sheet),
            marks: SheetCells::marks(ui),
            editor: self.editor(&state.editor),
            at_top: self.at_top,
        };
        let area = ui.free_scroll(grid).width(Length::Fill);
        let area = container(Roomy(area.into())).max_height(self.own.height);
        let area = Watch::new(state.watch.clone(), area, Event::Focus);
        let parts = vec![area.into(), ui.separator(), self.foot(state.skipped)];
        ui.column(parts).spacing(0).into()
    }

    fn foot(&self, skipped: usize) -> Element<'a, Event> {
        let (ui, sheet) = (&self.own.ui, self.sheet.borrow());
        let (locale, words) = (&ui.locale, Words::of(&ui.locale));
        let (place, unsaved) = (sheet.place(), sheet.changes().count());
        let error = sheet.shown_error().and_then(|(place, error)| {
            let place = place.map(|(row, column)| (self.heading(column), row + 1));
            let place = place.as_ref().map(|(name, row)| (name.as_str(), *row));
            sheet_error(place, &error, locale)
        });
        let before = sheet.before(place, locale);
        let note = sheet_note(skipped, before.as_deref(), unsaved, locale);
        let colors = ui.colors();
        let mut lines: Vec<Element<'a, Event>> = Vec::new();
        if let Some(error) = &error {
            let mark = ui.sized_icon(Icon::Warning, crate::ui::paint(colors.danger), size::ICON);
            let words = ui.passage(error, colors.danger, size::TEXT);
            let line = ui.row(vec![mark, words]);
            lines.push(line.spacing(size::GAP / 2.0).into());
        }
        if !note.is_empty() {
            lines.push(ui.passage(&note, colors.muted, size::TEXT));
        }
        let told = [error, Some(note).filter(|note| !note.is_empty())];
        let told = told.into_iter().flatten().collect::<Vec<_>>().join(" · ");
        let lines = container(ui.column(lines).spacing(size::GAP / 2.0));
        let note = Part::new(Role::Status, told, lines.width(Length::Fill)).live();
        let button = |label: &str, kind, event: Event, on: bool| {
            let button = Button::new(ui, label).kind(kind);
            if on { button.on_press(event) } else { button }
        };
        let quiet = ButtonKind::Quiet;
        let removed = sheet.is_removed(place.0);
        let turn = if removed {
            words.keep_row
        } else {
            words.remove_row
        };
        let there = !sheet.is_empty() && !sheet.is_blank(place.0);
        let edit = Event::Work(SheetWork::Start(None));
        let undo = Event::Work(SheetWork::Undo);
        let start = vec![
            button(words.edit, quiet, edit, sheet.can_edit(place))
                .icon(Icon::Edit)
                .into(),
            button(turn, quiet, Event::Remove, there)
                .icon(Icon::Delete)
                .into(),
            button(words.undo, quiet, undo, sheet.can_undo())
                .icon(Icon::Undo)
                .into(),
        ];
        let (free, drop) = (unsaved > 0 && !self.own.busy, words.drop_changes);
        let end = vec![
            button(drop, ButtonKind::Secondary, Event::Discard, free).into(),
            button(words.save, ButtonKind::Primary, Event::Save, unsaved > 0)
                .icon(Icon::Save)
                .busy(self.own.busy)
                .into(),
        ];
        let near = size::GAP / 2.0;
        let start = ui.row(start).spacing(near).wrap();
        let end = ui.row(end).spacing(near).wrap();
        let buttons = ui.row(vec![start.into(), end.into()]).apart();
        let foot = ui.column(vec![note.into(), buttons.into()]);
        container(foot).padding([size::GAP, size::GAP * 2.0]).into()
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        let locale = &self.own.ui.locale;
        let mut sheet = self.sheet.borrow_mut();
        let was = sheet.clone();
        if !matches!(event, Event::Focus(_)) {
            state.skipped = 0;
        }
        let (mut saved, mut stays) = (None, false);
        match event {
            Event::Work(work) => sheet.work(work, locale),
            Event::Select(place) => sheet.select(place, locale),
            Event::Extend(place) => sheet.extend(place, locale),
            Event::Open(place) => {
                sheet.select(place, locale);
                sheet.start(None, locale);
            }
            Event::Turn(place) => {
                sheet.select(place, locale);
                sheet.turn();
            }
            Event::Paste(text) => state.skipped = sheet.paste(&text, locale),
            Event::Edit(input) => {
                sheet.input(input, locale);
                stays = true;
            }
            Event::Put(value) => sheet.put(value),
            Event::Remove => {
                let row = sheet.place().0;
                sheet.remove(row, locale);
            }
            Event::Discard => sheet.discard(),
            Event::Save => saved = sheet.save(locale),
            Event::Focus(inside) => {
                if !inside {
                    sheet.close(locale);
                }
                stays = true;
            }
        }
        if *sheet != was {
            out.push((self.own.on_change)(sheet.clone()));
        }
        out.extend(saved.map(&self.own.on_save));
        if stays {
            Wish::NONE
        } else if sheet.open().is_some() {
            Wish::seen(state.editor.clone())
        } else {
            Wish::seen(state.grid.clone())
        }
    }
}

impl<'a, Message: Clone + 'a> From<SheetView<'a, Message>> for Element<'a, Message> {
    fn from(mut own: SheetView<'a, Message>) -> Self {
        let ui = own.ui;
        let mut parts = Vec::new();
        let at_top = own.tools.is_empty();
        if !own.tools.is_empty() {
            let tools = ui.row(std::mem::take(&mut own.tools)).wrap();
            let bar = container(tools.spacing(size::GAP / 2.0)).width(Length::Fill);
            let side = if ui.rtl() {
                iced::Alignment::Start
            } else {
                iced::Alignment::End
            };
            let bar = bar.align_x(side).padding([size::GAP, size::GAP * 2.0]);
            parts.extend([bar.into(), ui.separator()]);
        }
        let sheet = Rc::new(RefCell::new(own.sheet.clone()));
        let shown = Rc::new(Shown { own, sheet, at_top });
        let view = Rc::clone(&shown);
        parts.push(
            Local::new(
                None,
                || State {
                    grid: Id::unique(),
                    editor: Id::unique(),
                    watch: Id::unique(),
                    skipped: 0,
                },
                move |state| view.view(state),
                move |state, event, out| shown.update(state, event, out),
            )
            .into(),
        );
        framed(&ui, parts)
    }
}
