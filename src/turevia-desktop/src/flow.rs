//! Onay akışı: bağlı noktalar ve seçilen noktanın ayarları.\
//! The approval flow: the connected steps and the settings of the chosen step.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::{Column, button, container, responsive, stack};
use iced::{Border, Element, Length};
use turevia_locale::fill;
use turevia_messages::Words;
use turevia_screens::{Flow, FlowPlace, FlowStep, Person, StepKind};
use turevia_theme::{ButtonKind, HOVER, Icon, Tone, size};
use turevia_validation::Input;

use crate::carry::{Carry, Lane, Place};
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::ui::{Ui, paint};
use crate::{Button, Naming, PeopleFilter, Segments, Select, TextBox};

/// Reddedilen belgenin hazırlayana döndüğünü anlatan seçenek.\
/// The option that says a rejected document goes back to its author.
const AUTHOR: &str = "-";

/// Noktanın ve ayarların en çok eni; bundan dar yerde ayarlar noktaların altına iner.\
/// The greatest width of a step and of the settings; in a place narrower than this the settings go
/// below the steps.
const STEP: f32 = 384.0;
const PANEL: f32 = 336.0;
const NARROW: f32 = 704.0;

/// İki nokta arasındaki okun boyu, ekleme düğmesi varken ve yokken.\
/// The length of the arrow between two steps, with and without the add button.
const GAP_ADD: f32 = 64.0;
const GAP: f32 = 44.0;
const ADD: f32 = 28.0;
const ARROW: f32 = 18.0;

/// Noktanın simgesinin durduğu yuvarlak.\
/// The circle the icon of a step is in.
const MARK: f32 = 40.0;

/// Onay akışını düzenler. Nokta fareyle veya Ctrl ya da Cmd ile yukarı ve aşağı okla taşınır,
/// basılınca ayarları açılır. Akışı uygulama tutar; `on_change` yeni hâlini alır.\
/// Edits an approval flow. A step is moved with the mouse, or with the up and down arrows together
/// with Ctrl or Cmd, and its settings open when it is pressed. The app keeps the flow; `on_change`
/// takes its new state.
///
/// ```
/// use turevia_desktop::{FlowEditor, Ui};
/// use turevia_messages::Words;
/// use turevia_screens::{Flow, Person};
///
/// fn view<'a>(ui: &Ui, flow: &Flow, people: &[Person]) -> iced::Element<'a, Flow> {
///     let words = Words::of(&ui.locale);
///     FlowEditor::new(ui, words.step_approve, flow, people, |flow| flow).into()
/// }
/// ```
pub struct FlowEditor<'a, Message> {
    ui: Ui,
    label: String,
    flow: Flow,
    people: Vec<Person>,
    start: Option<String>,
    locked: bool,
    on_change: Box<dyn Fn(Flow) -> Message + 'a>,
}

impl<'a, Message> FlowEditor<'a, Message> {
    /// `label` ekran okuyucuda okunan addır, `people` noktalara seçilebilen kişilerdir.\
    /// `label` is the name read by the screen reader; `people` are those who can be chosen for the
    /// steps.
    pub fn new(
        ui: &Ui,
        label: impl Into<String>,
        flow: &Flow,
        people: &[Person],
        on_change: impl Fn(Flow) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            flow: flow.clone(),
            people: people.to_vec(),
            start: None,
            locked: false,
            on_change: Box::new(on_change),
        }
    }

    /// Akışın başında yazan ad, örneğin belgenin adı.\
    /// The name at the start of the flow, for example that of the document.
    #[must_use]
    pub fn start(mut self, name: impl Into<String>) -> Self {
        self.start = Some(name.into()).filter(|name| !name.is_empty());
        self
    }

    /// Akış yalnız okunur.\
    /// The flow can only be read.
    #[must_use]
    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }
}

#[derive(Default)]
struct State {
    chosen: Option<String>,
    title: Input,
    days: Input,
}

impl State {
    fn choose(&mut self, step: &FlowStep) {
        self.chosen = Some(step.id.clone());
        self.title = Input::at_end(step.title.clone());
        self.days = Input::at_end(days(step.days));
    }

    /// Kutudaki yazı; akış başka yerden değiştiyse onun yazısı.\
    /// The text in the box, or that of the flow if it was changed elsewhere.
    fn written(typed: &Input, own: String) -> Input {
        if typed.text == own {
            typed.clone()
        } else {
            Input::at_end(own)
        }
    }
}

fn days(days: u32) -> String {
    if days == 0 {
        String::new()
    } else {
        days.to_string()
    }
}

#[derive(Debug, Clone)]
enum Event {
    Choose(String),
    Close,
    Add(usize),
    Drop(Place, Place),
    /// Odağı komşu noktaya götürür.\
    /// Takes the focus to a neighboring step.
    Walk(String, isize),
    Move(String, isize),
    Remove,
    Title(Input),
    Kind(Option<String>),
    People(Vec<String>),
    Everyone(bool),
    Days(Input),
    Back(Option<String>),
}

impl<'a, Message: Clone + 'a> FlowEditor<'a, Message> {
    fn step_id(&self, step: &str) -> Id {
        Id::from(format!("flow-{}-{step}", self.label))
    }

    fn can_add(&self, place: usize) -> bool {
        !self.locked && self.flow.can_add(place)
    }

    fn is_free(&self, id: &str) -> bool {
        !self.locked && self.flow.is_free(id)
    }

    fn place(&self, id: &str) -> Option<usize> {
        self.flow.steps().iter().position(|step| step.id == id)
    }

    fn view(&self, state: &Seen, room: f32) -> Element<'a, Event> {
        let ui = &self.ui;
        let steps = self.steps(state);
        let panel = self.panel(state);
        let content: Element<'a, Event> = if room < NARROW {
            let parts = vec![steps, panel];
            ui.column(parts).spacing(size::GAP * 3.0).into()
        } else {
            let panel = container(panel).width(PANEL);
            let row = ui.row(vec![ui.filling(steps), panel.into()]);
            row.top().spacing(size::GAP * 3.0).into()
        };
        Part::new(Role::Group, self.label.clone(), content).into()
    }

    fn steps(&self, state: &Seen) -> Element<'a, Event> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let steps = self.flow.steps();
        let start = self.start.as_deref().unwrap_or(words.flow_start);
        let mut lines = vec![self.end(start)];
        for (place, step) in steps.iter().enumerate() {
            lines.push(self.gap(place));
            lines.push(self.step(step, state.chosen.as_deref() == Some(&*step.id)));
        }
        lines.push(self.gap(steps.len()));
        lines.push(self.end(words.flow_end));
        let lines = Column::with_children(lines)
            .align_x(iced::Alignment::Center)
            .max_width(STEP);
        let list = Id::from(format!("flow-list-{}", self.label));
        let lane = Lane {
            id: list.clone(),
            items: steps
                .iter()
                .map(|step| (self.step_id(&step.id), self.is_free(&step.id)))
                .collect(),
            first: (0..steps.len())
                .find(|place| self.can_add(*place))
                .unwrap_or(steps.len()),
        };
        let area = Part::new(Role::List, "", lines).id(list);
        let area = container(area)
            .center_x(Length::Fill)
            .padding(size::FOCUS * 2.0);
        Carry::new(ui, area, vec![lane], Event::Drop).into()
    }

    /// Akışın başı ve sonu.\
    /// The start and the end of the flow.
    fn end(&self, name: &str) -> Element<'a, Event> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        container(ui.strong_text(name.to_owned()))
            .padding([size::GAP / 2.0, size::GAP * 2.0])
            .style(move |_| {
                container::background(paint(colors.surface)).border(Border {
                    color: paint(colors.control),
                    width: 1.0,
                    radius: size::FIELD.into(),
                })
            })
            .into()
    }

    /// Noktanın önündeki ok; oraya nokta eklenebiliyorsa düğmesiyle.\
    /// The arrow before a step, with a button if a step can be added there.
    fn gap(&self, place: usize) -> Element<'a, Event> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let steps = self.flow.steps();
        let passed = match place.checked_sub(1).and_then(|before| steps.get(before)) {
            Some(before) => self.flow.place(&before.id) == FlowPlace::Done,
            None => self.flow.is_started(),
        };
        let color = paint(if passed {
            colors.success
        } else {
            colors.control
        });
        let adds = self.can_add(place);
        let height = if adds { GAP_ADD } else { GAP };
        let line = container("").width(2).height(height - ARROW / 2.0);
        let line = line.style(move |_| container::background(color));
        let arrow = ui.sized_icon(Icon::ChevronDown, color, ARROW);
        let mut parts = stack![
            container(line).center_x(Length::Fill),
            container(arrow).center_x(Length::Fill).align_bottom(height),
        ];
        if adds {
            let label = Words::of(&ui.locale).flow_add;
            let drawn =
                button(container(ui.sized_icon(Icon::Add, paint(colors.accent), 16.0)).center(ADD))
                    .padding(0)
                    .on_press(Event::Add(place))
                    .style(move |_, status| {
                        let over =
                            matches!(status, button::Status::Hovered | button::Status::Pressed);
                        button::Style {
                            background: Some(
                                paint(if over {
                                    colors.selected
                                } else {
                                    colors.surface
                                })
                                .into(),
                            ),
                            border: Border {
                                color: paint(if over { colors.accent } else { colors.control }),
                                width: 1.0,
                                radius: (ADD / 2.0).into(),
                            },
                            ..button::Style::default()
                        }
                    });
            let add = Part::new(Role::Button, label, drawn)
                .keys(ui, move |key| {
                    matches!(key, Named::Enter | Named::Space).then_some(Event::Add(place))
                })
                .on_press(Event::Add(place))
                .tip(ui, label);
            parts = parts.push(container(add).center_x(Length::Fill).center_y(height));
        }
        parts.width(Length::Fill).height(height).into()
    }

    fn step(&self, step: &FlowStep, chosen: bool) -> Element<'a, Event> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let words = Words::of(&ui.locale);
        let place = self.flow.is_started().then(|| self.flow.place(&step.id));
        let tone = place.map_or(Tone::Plain, FlowPlace::tone).color(&colors);
        let icon = if place == Some(FlowPlace::Done) {
            Icon::Success
        } else {
            step.kind.icon()
        };
        let ground = paint(colors.surface.mix(tone, 0.15));
        let mark = container(ui.sized_icon(icon, paint(tone), size::ICON)).center(MARK);
        let mark = mark.style(move |_| {
            container::background(ground).border(iced::border::rounded(MARK / 2.0))
        });
        let small = |text: &str| ui.flowing(text, colors.muted);
        let mut lines = vec![ui.strong_text(step.name(words).to_owned()).into()];
        let mut told = vec![step.name(words).to_owned()];
        if !step.title.trim().is_empty() {
            lines.push(small(step.kind.name(words)));
            told.push(step.kind.name(words).to_owned());
        }
        if step.people.is_empty() {
            lines.push(ui.flowing(words.flow_no_people, colors.danger));
            told.push(words.flow_no_people.to_owned());
        } else {
            lines.push(small(&step.people.join(", ")));
            told.push(step.people.join(", "));
        }
        if step.days > 0 {
            let count = [("count", i64::from(step.days).into())];
            let days = fill(words.day_count, &ui.locale, &count);
            lines.push(small(&days));
            told.push(days);
        }
        if let Some(back) = step.back.as_ref().and_then(|back| self.flow.step(back)) {
            let name = [("name", back.name(words).into())];
            let back = fill(words.flow_back_to, &ui.locale, &name);
            lines.push(small(&back));
            told.push(back);
        }
        let mut side = Vec::new();
        if let Some(place) = place {
            side.push(ui.badge(place.name(words), place.tone()));
            told.push(place.name(words).to_owned());
        }
        let known = self.people.iter();
        let known: Vec<_> = known
            .filter(|person| step.people.contains(&person.name))
            .cloned()
            .collect();
        if !known.is_empty() {
            side.push(ui.people(&known, 3));
        }
        let mut row = vec![mark.into(), ui.filling(ui.column(lines).spacing(2))];
        if !side.is_empty() {
            let side = Column::with_children(side).spacing(size::GAP / 2.0);
            let side = side.align_x(if ui.rtl() {
                iced::Alignment::Start
            } else {
                iced::Alignment::End
            });
            row.push(side.into());
        }
        let message = Event::Choose(step.id.clone());
        let drawn = button(ui.row(row).spacing(size::GAP * 1.5))
            .padding(size::GAP * 1.5)
            .width(Length::Fill)
            .on_press(message.clone())
            .style(move |_, status| {
                let over = matches!(status, button::Status::Hovered | button::Status::Pressed);
                let share = if over { HOVER } else { 0.0 };
                button::Style {
                    background: Some(paint(colors.surface.mix(colors.text, share)).into()),
                    border: Border {
                        color: paint(if chosen { colors.accent } else { colors.line }),
                        width: if chosen { 2.0 } else { 1.0 },
                        radius: size::PANEL_RADIUS.into(),
                    },
                    ..button::Style::default()
                }
            });
        let (own, moved) = (step.id.clone(), step.id.clone());
        let press = message.clone();
        let by = |key| match key {
            Named::ArrowUp => Some(-1),
            Named::ArrowDown => Some(1),
            _ => None,
        };
        let mut part = Part::new(Role::Button, told.join(", "), drawn)
            .keys(ui, move |key| match key {
                Named::Enter | Named::Space => Some(press.clone()),
                _ => Some(Event::Walk(own.clone(), by(key)?)),
            })
            .commands(move |key| Some(Event::Move(moved.clone(), by(key)?)))
            .on_press(message)
            .id(self.step_id(&step.id));
        part.facts.checked = Some(chosen);
        part.into()
    }

    fn panel(&self, state: &Seen) -> Element<'a, Event> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let chosen = state.chosen.as_deref();
        let Some(step) = chosen.and_then(|chosen| self.flow.step(chosen)) else {
            return ui.card(ui.flowing(words.flow_pick, ui.colors().muted));
        };
        let opens = !self.locked && self.flow.is_open(&step.id);
        let title = if opens {
            words.flow_edit
        } else {
            words.details
        };
        let head = ui.strong_text(title).size(16);
        let close = Button::only_icon(ui, Icon::Close, words.close).on_press(Event::Close);
        let head = Part::new(Role::Heading, title, head);
        let mut lines = vec![ui.row(vec![ui.filling(head), close.into()]).into()];
        if opens {
            lines.extend(self.form(step, state));
        } else {
            lines.extend(self.facts(step));
        }
        ui.card(ui.column(lines).spacing(size::GAP * 2.0))
    }

    fn facts(&self, step: &FlowStep) -> Vec<Element<'a, Event>> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let mut rows = vec![
            (words.flow_name, step.name(words).to_owned()),
            (words.flow_kind, step.kind.name(words).to_owned()),
            (words.flow_people, step.people.join(", ")),
        ];
        if step.days > 0 {
            let count = [("count", i64::from(step.days).into())];
            rows.push((words.flow_days, fill(words.day_count, &ui.locale, &count)));
        }
        let rows = rows
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value));
        let locked = (!self.locked).then(|| ui.flowing(words.flow_locked, ui.colors().muted));
        locked.into_iter().chain([ui.details(rows)]).collect()
    }

    fn form(&self, step: &FlowStep, state: &Seen) -> Vec<Element<'a, Event>> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let titled = |name: &'static str, item: Element<'a, Event>, note: Option<String>| {
            let mut lines = vec![ui.muted(name).size(size::SMALL_TEXT).into(), item];
            lines.extend(note.map(|note| ui.flowing(&note, ui.colors().muted)));
            ui.column(lines).spacing(size::GAP / 2.0).into()
        };
        let naming = Naming::new(words.flow_name);
        let name = TextBox::new(ui, &naming, state.title.clone(), Event::Title);
        let kinds = StepKind::ALL.map(|kind| (kind.id().to_owned(), kind.name(words).to_owned()));
        let naming = Naming::new(words.flow_kind);
        let kind = Some(step.kind.id());
        let kind = Select::new(ui, &naming, kinds.to_vec(), kind, Event::Kind).empty_row(false);
        let people = PeopleFilter::new(
            ui,
            words.flow_people,
            &self.people,
            &step.people,
            Event::People,
        );
        let names = if step.people.is_empty() {
            words.flow_no_people.to_owned()
        } else {
            step.people.join(", ")
        };
        let people = titled(words.flow_people, people.into(), Some(names));
        let mut lines = vec![name.into(), kind.into(), people];
        if step.kind != StepKind::Inform {
            if step.people.len() > 1 {
                let answers = [(false, words.flow_anyone), (true, words.flow_everyone)];
                let answers = answers.map(|(all, name)| (all, name.to_owned()));
                let answer = Segments::new(
                    ui,
                    words.flow_answer,
                    answers,
                    &step.everyone,
                    Event::Everyone,
                );
                lines.push(titled(words.flow_answer, answer.into(), None));
            }
            let naming = Naming::new(words.flow_days);
            let days = TextBox::new(ui, &naming, state.days.clone(), Event::Days);
            lines.push(days.unit(words.day_unit).into());
            let before = self.flow.before(&step.id).iter();
            let before = before.filter(|one| one.kind != StepKind::Inform);
            let mut backs = vec![(AUTHOR.to_owned(), words.flow_author.to_owned())];
            backs.extend(before.map(|one| (one.id.clone(), one.name(words).to_owned())));
            let naming = Naming::new(words.flow_back);
            let back = Some(step.back.as_deref().unwrap_or(AUTHOR));
            let back = Select::new(ui, &naming, backs, back, Event::Back);
            lines.push(back.empty_row(false).into());
        }
        lines.push(self.tools(step));
        lines
    }

    fn tools(&self, step: &FlowStep) -> Element<'a, Event> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let (place, count) = (self.place(&step.id).unwrap_or(0), self.flow.steps().len());
        let free = self.is_free(&step.id);
        let when = |button: Button<'a, Event>, can: bool, event| {
            if can { button.on_press(event) } else { button }.into()
        };
        let rises = free && place > 0 && self.flow.can_add(place - 1);
        let up = Button::only_icon(ui, Icon::ArrowUp, words.move_up);
        let down = Button::only_icon(ui, Icon::ArrowDown, words.move_down);
        let delete = Button::new(ui, words.delete)
            .kind(ButtonKind::Quiet)
            .icon(Icon::Delete);
        let id = || step.id.clone();
        ui.actions(vec![
            when(up, rises, Event::Move(id(), -1)),
            when(down, free && place + 1 < count, Event::Move(id(), 1)),
            when(delete, free && count > 1, Event::Remove),
        ])
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        let mut flow = self.flow.clone();
        let mut send = |flow| out.push((self.on_change)(flow));
        match event {
            Event::Choose(id) => {
                if let Some(step) = flow.step(&id) {
                    state.choose(step);
                }
                Wish::NONE
            }
            Event::Close => {
                let id = state.chosen.take();
                id.map_or(Wish::NONE, |id| Wish::seen(self.step_id(&id)))
            }
            Event::Add(place) => {
                let Some(id) = flow.add(place) else {
                    return Wish::NONE;
                };
                if let Some(step) = flow.step(&id) {
                    state.choose(step);
                }
                send(flow);
                Wish::seen(self.step_id(&id))
            }
            Event::Drop((_, from), (_, to)) => {
                let Some(step) = self.flow.steps().get(from) else {
                    return Wish::NONE;
                };
                if flow.move_to(&step.id, to) {
                    send(flow);
                }
                Wish::seen(self.step_id(&step.id))
            }
            Event::Walk(id, by) => {
                let next = self.place(&id).and_then(|own| own.checked_add_signed(by));
                let next = next.and_then(|next| self.flow.steps().get(next));
                next.map_or(Wish::NONE, |next| Wish::seen(self.step_id(&next.id)))
            }
            Event::Move(id, by) => {
                let to = self.place(&id).and_then(|own| own.checked_add_signed(by));
                if to.is_some_and(|to| self.is_free(&id) && flow.move_to(&id, to)) {
                    send(flow);
                    return Wish::seen(self.step_id(&id));
                }
                Wish::NONE
            }
            Event::Remove => {
                let Some(id) = state.chosen.take() else {
                    return Wish::NONE;
                };
                let place = self.place(&id).unwrap_or(0);
                if !flow.remove(&id) {
                    return Wish::NONE;
                }
                let next = flow.steps().get(place).or(flow.steps().last());
                let next = next.map(|next| self.step_id(&next.id));
                send(flow);
                next.map_or(Wish::NONE, Wish::seen)
            }
            edit => {
                let step = state.chosen.as_ref().and_then(|id| self.flow.step(id));
                let Some(mut step) = step.cloned() else {
                    return Wish::NONE;
                };
                match edit {
                    Event::Title(input) => {
                        step.title.clone_from(&input.text);
                        state.title = input;
                    }
                    Event::Kind(id) => {
                        let kind = StepKind::ALL.into_iter();
                        let mut kind = kind.filter(|kind| Some(kind.id()) == id.as_deref());
                        step.kind = kind.next().unwrap_or(step.kind);
                    }
                    Event::People(people) => step.people = people,
                    Event::Everyone(everyone) => step.everyone = everyone,
                    Event::Days(input) => {
                        // En çok üç rakam kalır.
                        // At most three digits stay.
                        let digits = input.text.chars().filter(char::is_ascii_digit);
                        let digits = digits.take(3).collect::<String>();
                        step.days = digits.parse().unwrap_or(0);
                        let text = days(step.days);
                        let caret = input.caret.min(text.len());
                        state.days = Input::new(text, caret);
                    }
                    Event::Back(back) => step.back = back.filter(|back| back != AUTHOR),
                    _ => {}
                }
                if flow.change(step) {
                    send(flow);
                }
                Wish::NONE
            }
        }
    }
}

/// Görünüşün durumdan aldığı kadarı.\
/// As much of the state as the view needs.
struct Seen {
    chosen: Option<String>,
    title: Input,
    days: Input,
}

impl<'a, Message: Clone + 'a> From<FlowEditor<'a, Message>> for Element<'a, Message> {
    fn from(own: FlowEditor<'a, Message>) -> Self {
        let own = Rc::new(own);
        let shown = Rc::clone(&own);
        let view = move |state: &State| -> Element<'a, Event> {
            let own = Rc::clone(&shown);
            let step = state.chosen.as_ref().and_then(|id| own.flow.step(id));
            let (title, count) =
                step.map_or((String::new(), 0), |step| (step.title.clone(), step.days));
            let seen = Seen {
                chosen: state.chosen.clone(),
                title: State::written(&state.title, title),
                days: State::written(&state.days, days(count)),
            };
            responsive(move |room| own.view(&seen, room.width))
                .height(Length::Shrink)
                .into()
        };
        let update =
            move |state: &mut State, event, out: &mut Vec<Message>| own.update(state, event, out);
        Local::new(None, State::default, view, update).into()
    }
}
