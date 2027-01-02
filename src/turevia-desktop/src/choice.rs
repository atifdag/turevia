use accesskit::Role;
use iced::keyboard::key::Named;
use iced::widget::{Space, button, container};
use iced::{Border, Element, Length, Padding};
use turevia_theme::{HOVER, Icon, size};

use crate::frame::Naming;
use crate::grid::Grid;
use crate::part::Part;
use crate::segments::step;
use crate::ui::{Ui, paint};

/// Seçim alanının seçenekleri: kısa adı ve ekrandaki yazısı.\
/// The options of a choice field: the short name and the text on the screen.
pub type Options = Vec<(String, String)>;

/// Onay kutusunun kenarı.\
/// The side of a checkbox.
const TICK: f32 = 18.0;
/// Yan yana seçeneklerin arası.\
/// The space between options side by side.
const APART: f32 = size::GAP * 2.5;
/// Onay listesindeki bir sütunun en dar hâli.\
/// The narrowest a column of a list of checkboxes gets.
const COLUMN: f32 = 176.0;

/// Seçeneğin önündeki işaretin biçimi.\
/// The shape of the mark in front of an option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    Tick,
    /// Listenin yalnız bir bölümü işaretli.\
    /// Only some of the list is ticked.
    Some,
    Dot,
    Switch,
}

impl Ui {
    /// Onay kutusunun, yuvarlak seçeneğin veya anahtarın çizimi.\
    /// The drawing of a checkbox, a round option or a switch.
    pub(crate) fn mark<'a, Message: 'a>(
        &self,
        mark: Mark,
        on: bool,
        wrong: bool,
    ) -> Element<'a, Message> {
        let colors = *self.colors();
        let full = on && mark != Mark::Dot;
        let ground = if full { colors.accent } else { colors.field };
        let edge = match (on, wrong) {
            (true, _) => colors.accent,
            (_, true) => colors.danger,
            _ => colors.control,
        };
        let (width, height, radius) = match mark {
            Mark::Switch => (36.0, 20.0, 10.0),
            Mark::Dot => (TICK, TICK, TICK / 2.0),
            _ => (TICK, TICK, size::SMALL_RADIUS),
        };
        let bead = |side: f32, color| {
            container(Space::new().width(side).height(side)).style(move |_| {
                container::background(paint(color)).border(iced::border::rounded(side / 2.0))
            })
        };
        let inside: Element<'a, Message> = match mark {
            Mark::Switch if on => bead(12.0, colors.on_accent).into(),
            Mark::Switch => bead(12.0, colors.control).into(),
            Mark::Dot if on => bead(8.0, colors.accent).into(),
            Mark::Some if on => {
                let line = container(Space::new().width(10).height(2));
                line.style(move |_| container::background(paint(colors.on_accent)))
                    .into()
            }
            Mark::Tick if on => self.sized_icon(Icon::Check, paint(colors.on_accent), 14.0),
            _ => Space::new().into(),
        };
        // Açık anahtarın düğmesi okuma yönünün sonundadır.
        // The knob of a switch that is on stands at the end of the reading direction.
        let side = match mark {
            Mark::Switch if on != self.rtl() => iced::Alignment::End,
            Mark::Switch => iced::Alignment::Start,
            _ => iced::Alignment::Center,
        };
        container(inside)
            .width(width)
            .height(height)
            .padding(if mark == Mark::Switch {
                Padding::from([0, 4])
            } else {
                Padding::ZERO
            })
            .align_x(side)
            .align_y(iced::Alignment::Center)
            .style(move |_| {
                container::background(paint(ground)).border(Border {
                    color: paint(edge),
                    width: 1.0,
                    radius: radius.into(),
                })
            })
            .into()
    }

    /// İşareti ve yazısıyla basılabilen seçenek.\
    /// An option that can be pressed, with its mark and text.
    fn option<'a, Message: Clone + 'a>(
        &self,
        mark: Element<'a, Message>,
        label: &str,
        height: f32,
        message: Option<Message>,
    ) -> Element<'a, Message> {
        self.written_option(mark, self.text(label.to_owned()).into(), height, message)
    }

    /// Yazısını çağıranın çizdiği seçenek.\
    /// An option whose text is drawn by the caller.
    fn written_option<'a, Message: Clone + 'a>(
        &self,
        mark: Element<'a, Message>,
        words: Element<'a, Message>,
        height: f32,
        message: Option<Message>,
    ) -> Element<'a, Message> {
        let content = container(self.row(vec![mark, words])).center_y(height);
        self.pressable(content, message)
    }

    /// Kendi görünüşü olmayan, basılabilen içerik.\
    /// Content that can be pressed and has no look of its own.
    fn pressable<'a, Message: Clone + 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
        message: Option<Message>,
    ) -> Element<'a, Message> {
        let ink = self.colors().text;
        button(content)
            .padding(0)
            .on_press_maybe(message)
            .style(move |_, _| button::Style {
                text_color: paint(ink),
                ..button::Style::default()
            })
            .into()
    }
}

/// Onay kutusu veya açma kapama. Etiketine basınca ve boşluk tuşuyla değişir.\
/// A checkbox or a switch. It changes with a press on its label and with the space key.
pub struct Checkbox<Message> {
    ui: Ui,
    naming: Naming,
    checked: bool,
    switch: bool,
    crossed: bool,
    message: Message,
}

impl<Message: Clone> Checkbox<Message> {
    /// Adı ve işaretiyle bir kutu; `on_change` yeni hâlini alır.\
    /// A box with its name and tick; `on_change` takes its new state.
    pub fn new(
        ui: &Ui,
        naming: &Naming,
        checked: bool,
        on_change: impl Fn(bool) -> Message,
    ) -> Self {
        Self {
            ui: *ui,
            naming: naming.clone(),
            checked,
            switch: false,
            crossed: false,
            message: on_change(!checked),
        }
    }

    /// Onay kutusu yerine açma kapama çizilir.\
    /// A switch is drawn instead of a checkbox.
    #[must_use]
    pub fn switch(mut self) -> Self {
        self.switch = true;
        self
    }

    /// Biten iş gibi, işaretlenince yazısının üstü çizilir.\
    /// Like a finished task, its text is struck through when it is ticked.
    pub(crate) fn crossed(mut self) -> Self {
        self.crossed = true;
        self
    }
}

impl<'a, Message: Clone + 'a> From<Checkbox<Message>> for Element<'a, Message> {
    fn from(own: Checkbox<Message>) -> Self {
        let (ui, naming) = (own.ui, &own.naming);
        let (mark, role) = if own.switch {
            (Mark::Switch, Role::Switch)
        } else {
            (Mark::Tick, Role::CheckBox)
        };
        let mark = ui.mark(mark, own.checked, naming.is_wrong());
        let message = (!naming.locked).then_some(own.message);
        let drawn = if naming.is_bare() {
            ui.pressable(container(mark).center_y(naming.height()), message.clone())
        } else if own.crossed && own.checked {
            let words = ui.crossed(naming.name());
            ui.written_option(mark, words, size::BUTTON, message.clone())
        } else {
            let height = if own.crossed {
                size::BUTTON
            } else {
                naming.height()
            };
            ui.option(mark, naming.name(), height, message.clone())
        };
        let part = tick(&ui, naming, role, own.checked, drawn, message);
        naming.noted(&ui, false, part)
    }
}

/// Boşluk tuşuyla değişen parça.\
/// A part that changes with the space key.
pub(crate) fn tick<'a, Message: Clone + 'a>(
    ui: &Ui,
    naming: &Naming,
    role: Role,
    checked: bool,
    drawn: Element<'a, Message>,
    message: Option<Message>,
) -> Part<'a, Message> {
    let mut part = Part::new(role, naming.name(), drawn);
    part.facts = naming.facts(role);
    part.facts.checked = Some(checked);
    let press = message.clone();
    part = part.keys(ui, move |key| press.clone().filter(|_| key == Named::Space));
    if let Some(message) = message {
        part = part.on_press(message);
    }
    if let Some(id) = &naming.id {
        part = part.id(id.clone());
    }
    part
}

/// Hepsi görünen seçeneklerden biri. Tab bir kez durur, oklar seçer.\
/// One of the options, all of which are visible. Tab stops once and the arrows choose.
pub struct Radios<'a, Message> {
    ui: Ui,
    naming: Naming,
    options: Options,
    selected: Option<String>,
    on_select: Box<dyn Fn(String) -> Message + 'a>,
}

impl<'a, Message: Clone + 'a> Radios<'a, Message> {
    /// Seçenekleri ve seçili olanla kurar.\
    /// Sets up the options with the chosen one.
    pub fn new(
        ui: &Ui,
        naming: &Naming,
        options: Options,
        selected: Option<&str>,
        on_select: impl Fn(String) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            naming: naming.clone(),
            options,
            selected: selected.map(str::to_owned),
            on_select: Box::new(on_select),
        }
    }
}

impl<'a, Message: Clone + 'a> From<Radios<'a, Message>> for Element<'a, Message> {
    fn from(own: Radios<'a, Message>) -> Self {
        let (ui, naming) = (own.ui, own.naming);
        let messages: Vec<Message> = own
            .options
            .iter()
            .map(|(id, _)| (own.on_select)(id.clone()))
            .collect();
        let chosen = |id: &String| own.selected.as_ref() == Some(id);
        let at = own.options.iter().position(|(id, _)| chosen(id));
        let mut items = Vec::new();
        for ((id, label), message) in own.options.iter().zip(&messages) {
            let mark = ui.mark(Mark::Dot, chosen(id), naming.is_wrong());
            let message = (!naming.locked).then(|| message.clone());
            let drawn = ui.option(mark, label, size::BUTTON, message.clone());
            let mut part = Part::new(Role::RadioButton, label.clone(), drawn);
            part.facts.checked = Some(chosen(id));
            if let Some(message) = message {
                part = part.on_press(message);
            }
            items.push(part.into());
        }
        let locked = naming.locked;
        let mut group = Part::new(Role::RadioGroup, "", ui.row(items).wrap().spacing(APART));
        group.facts = naming.facts(Role::RadioGroup);
        let mut group = group.keys(&ui, move |key| {
            let count = isize::try_from(messages.len()).ok()?;
            let next = match at {
                Some(at) => isize::try_from(at).ok()? + step(key, ui.rtl())?,
                None if key == Named::Space => 0,
                None => step(key, ui.rtl())?.min(0),
            };
            let next = next.rem_euclid(count.max(1));
            let message = messages.get(usize::try_from(next).ok()?);
            message.filter(|_| !locked).cloned()
        });
        if let Some(id) = &naming.id {
            group = group.id(id.clone());
        }
        naming.headed(&ui, group)
    }
}

/// Hepsi görünen onay kutularından oluşan çoklu seçim.\
/// A multiple choice made of checkboxes, all of which are visible.
pub struct Checks<'a, Message> {
    ui: Ui,
    naming: Naming,
    options: Options,
    selected: Vec<String>,
    on_toggle: Box<dyn Fn(String) -> Message + 'a>,
}

impl<'a, Message: Clone + 'a> Checks<'a, Message> {
    /// Seçenekleri ve seçili olanlarla kurar; `on_toggle` hâli değişen seçeneği alır.\
    /// Sets up the options with the chosen ones; `on_toggle` takes the option whose state changes.
    pub fn new(
        ui: &Ui,
        naming: &Naming,
        options: Options,
        selected: &[String],
        on_toggle: impl Fn(String) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            naming: naming.clone(),
            options,
            selected: selected.to_vec(),
            on_toggle: Box::new(on_toggle),
        }
    }
}

impl<'a, Message: Clone + 'a> From<Checks<'a, Message>> for Element<'a, Message> {
    fn from(own: Checks<'a, Message>) -> Self {
        let (ui, naming) = (own.ui, own.naming);
        let mut items = Vec::new();
        for (index, (id, label)) in own.options.iter().enumerate() {
            let on = own.selected.contains(id);
            let mark = ui.mark(Mark::Tick, on, naming.is_wrong());
            let message = (!naming.locked).then(|| (own.on_toggle)(id.clone()));
            let drawn = ui.option(mark, label, size::BUTTON, message.clone());
            // Hatalı alana gidince odak ilk kutuya gelir.
            // Going to a wrong field brings the focus to the first box.
            let mut one = Naming::new(label.clone());
            one.id = naming.id.clone().filter(|_| index == 0);
            items.push(tick(&ui, &one, Role::CheckBox, on, drawn, message).into());
        }
        let grid = Grid::new(&ui, items)
            .least(COLUMN)
            .most(usize::MAX)
            .spacing(0.0, APART);
        let mut group = Part::new(Role::Group, "", grid);
        group.facts = naming.facts(Role::Group);
        naming.headed(&ui, group)
    }
}

/// Açılan listedeki bir satır.\
/// A row in a list that opens.
pub(crate) struct Line<'a, Message> {
    pub content: Element<'a, Message>,
    pub chosen: bool,
    /// Klavyenin üstünde durduğu satır mı?\
    /// Is it the row the keyboard is on?
    pub current: bool,
    pub message: Option<Message>,
}

impl<'a, Message: Clone + 'a> Line<'a, Message> {
    pub(crate) fn draw(self, ui: &Ui) -> Element<'a, Message> {
        let colors = *ui.colors();
        let (chosen, current) = (self.chosen, self.current);
        let content = container(self.content)
            .width(Length::Fill)
            .center_y(size::BUTTON)
            .clip(true);
        button(content)
            .padding([0.0, size::GAP])
            .width(Length::Fill)
            .on_press_maybe(self.message)
            .style(move |_, status| {
                let ground = if chosen {
                    paint(colors.selected)
                } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                    paint(colors.surface.mix(colors.text, HOVER))
                } else {
                    iced::Color::TRANSPARENT
                };
                button::Style {
                    background: Some(ground.into()),
                    text_color: paint(colors.text),
                    border: Border {
                        color: paint(colors.accent),
                        width: if current { size::FOCUS } else { 0.0 },
                        radius: size::ITEM_RADIUS.into(),
                    },
                    ..button::Style::default()
                }
            })
            .into()
    }
}
