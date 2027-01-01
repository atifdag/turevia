//! Sayfa içindeki sekmeler.\
//! Tabs inside a page.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::alignment::Horizontal;
use iced::keyboard::key::Named;
use iced::widget::{Stack, button, container, space};
use iced::{Element, Length, Padding};
use turevia_theme::{HOVER, size};

use crate::local::{Local, Once, Wish};
use crate::part::Part;
use crate::segments::step;
use crate::ui::{Ui, paint};

/// Ana ve alt sekmenin yüksekliği.\
/// The height of a main tab and of a sub tab.
const HEIGHT: [f32; 2] = [44.0, 36.0];

/// Seçili ana sekmenin altındaki çizginin kalınlığı.\
/// The thickness of the line under the chosen main tab.
const MARK: f32 = 3.0;

/// Uzun sayfayı bölümlere ayıran sekmeler. Tab bir kez durur; oklar komşu sekmeyi, Home ve End ilk
/// ve son sekmeyi açar.\
/// Tabs that divide a long page into parts. Tab stops once; the arrows open the neighbor tab, Home
/// and End the first and the last one.
///
/// ```
/// use turevia_desktop::{Tabs, Ui};
/// use turevia_messages::Words;
///
/// #[derive(Clone, PartialEq)]
/// enum Part {
///     Messages,
///     Notes,
/// }
///
/// fn customer<'a>(ui: &Ui, open: &Part) -> iced::Element<'a, Part> {
///     let words = Words::of(&ui.locale);
///     let content = match open {
///         Part::Messages => ui.text(words.no_messages),
///         Part::Notes => ui.text(words.no_notes),
///     };
///     let all = [
///         (Part::Messages, words.messages.to_owned()),
///         (Part::Notes, words.notes.to_owned()),
///     ];
///     Tabs::new(ui, words.workspace, all, open, |part| part, content).into()
/// }
/// ```
pub struct Tabs<'a, Message> {
    ui: Ui,
    label: String,
    options: Vec<(String, Message)>,
    selected: usize,
    /// Başka bir sekmenin içinde mi?\
    /// Is it inside another tab?
    inner: bool,
    flush: bool,
    content: Once<Element<'a, Message>>,
}

impl<'a, Message: Clone + 'a> Tabs<'a, Message> {
    /// Sekmeleri ve seçili olanın içeriğini kurar. `label` ekran okuyucuda okunan addır.\
    /// Sets up the tabs and the content of the selected one. `label` is the name read by the screen
    /// reader.
    pub fn new<T: PartialEq>(
        ui: &Ui,
        label: impl Into<String>,
        options: impl IntoIterator<Item = (T, String)>,
        selected: &T,
        on_select: impl Fn(T) -> Message,
        content: impl Into<Element<'a, Message>>,
    ) -> Self {
        let mut at = 0;
        let mut all = Vec::new();
        for (index, (value, text)) in options.into_iter().enumerate() {
            if value == *selected {
                at = index;
            }
            all.push((text, on_select(value)));
        }
        Self {
            ui: *ui,
            label: label.into(),
            options: all,
            selected: at,
            inner: false,
            flush: false,
            content: Once::new(content.into()),
        }
    }

    /// Başka bir sekmenin içinde duran alt sekmeler. Çizgileri yoktur, seçilisi zeminlidir.\
    /// Sub tabs inside another tab. They have no line and the chosen one has a ground.
    #[must_use]
    pub fn inner(mut self) -> Self {
        self.inner = true;
        self
    }

    /// İçerik sekmelerin hemen altında başlar, arada boşluk kalmaz.\
    /// The content starts right under the tabs, with no space between.
    #[must_use]
    pub fn flush(mut self) -> Self {
        self.flush = true;
        self
    }

    fn view(&self, state: &State) -> Element<'a, Event<Message>> {
        let ui = &self.ui;
        let colors = *ui.colors();
        let tabs = (0..self.options.len()).map(|index| self.tab(index, state));
        let between = if self.inner { 0.5 } else { 1.0 };
        let tabs = ui.row(tabs.collect()).spacing(size::GAP * between);
        let strip = ui.wide_scroll(tabs);
        let list = Part::new(Role::TabList, self.label.clone(), strip);
        let above = match (self.flush, self.inner) {
            (true, _) => 0.0,
            (_, true) => size::GAP * 1.5,
            _ => size::GAP * 2.0,
        };
        let content = container(self.content.take().map(Event::Own)).width(Length::Fill);
        let content = content.padding(Padding::ZERO.top(above));
        let name = self.options.get(self.selected);
        let name = name.map(|(name, _)| name.clone()).unwrap_or_default();
        let content = Part::new(Role::TabPanel, name, content);
        if self.inner {
            return ui
                .column(vec![list.into(), content.into()])
                .spacing(0)
                .into();
        }
        // Eksi boşluk sekmeleri dışarı taşırır; ilk sekmenin yazısı sayfa başlığıyla aynı hizada
        // başlar.
        // The negative space lets the tabs stand out; the text of the first tab starts in line with
        // the page heading.
        let (side, out) = if ui.rtl() {
            (Horizontal::Right, Padding::ZERO.right(-size::GAP))
        } else {
            (Horizontal::Left, Padding::ZERO.left(-size::GAP))
        };
        let list = container(list)
            .width(Length::Fill)
            .align_x(side)
            .padding(out);
        let line = container(space().width(Length::Fill).height(1))
            .style(move |_| container::background(paint(colors.line)));
        let line = container(line).align_bottom(Length::Fill);
        let strip = Stack::new().push(list).push_under(line);
        ui.column(vec![strip.into(), content.into()])
            .spacing(0)
            .into()
    }

    fn tab(&self, index: usize, state: &State) -> Element<'a, Event<Message>> {
        let ui = &self.ui;
        let (colors, chosen, inner) = (*ui.colors(), index == self.selected, self.inner);
        let label = self.options[index].0.clone();
        let ink = if chosen {
            colors.accent
        } else {
            colors.muted.mix(colors.text, 0.3)
        };
        let words = ui.text(label.clone()).color(paint(ink));
        let words = if chosen {
            words.font(ui.strong())
        } else {
            words
        };
        let side = if inner { size::GAP * 1.5 } else { size::GAP };
        let words = container(words).center_y(HEIGHT[usize::from(inner)]);
        let words = container(words).padding([0.0, side]);
        let mut layers = Stack::new().push(words);
        if chosen && !inner {
            let mark = container(space().width(Length::Fill).height(MARK)).style(move |_| {
                let round = iced::border::rounded(iced::border::top(MARK));
                container::background(paint(colors.accent)).border(round)
            });
            let mark = container(mark).padding([0.0, side]);
            layers = layers.push(mark.align_bottom(Length::Fill));
        }
        let radius = if inner {
            size::CONTROL_RADIUS
        } else {
            size::SMALL_RADIUS
        };
        let drawn = button(layers)
            .padding(0)
            .on_press(Event::Go(index))
            .style(move |_, status| {
                let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
                let ground = match (chosen, inner) {
                    (true, true) => paint(colors.selected),
                    (true, false) => iced::Color::TRANSPARENT,
                    _ if hovered => paint(colors.text).scale_alpha(HOVER),
                    _ => iced::Color::TRANSPARENT,
                };
                button::Style {
                    background: Some(ground.into()),
                    text_color: paint(ink),
                    border: iced::border::rounded(radius),
                    ..button::Style::default()
                }
            });
        let mut part = Part::new(Role::Tab, label, drawn)
            .id(state.tabs[index].clone())
            .on_press(Event::Go(index));
        part.facts.selected = Some(chosen);
        if chosen {
            let (count, rtl) = (self.options.len(), ui.rtl());
            part = part.keys(ui, move |key| {
                let next = match key {
                    Named::Home => 0,
                    Named::End => count - 1,
                    // Yukarı ve aşağı ok sayfayı kaydırmak içindir.
                    // The up and down arrows are for scrolling the page.
                    Named::ArrowUp | Named::ArrowDown => return None,
                    _ => index
                        .checked_add_signed(step(key, rtl)?)
                        .map_or(count - 1, |next| next % count),
                };
                Some(Event::Go(next))
            });
            part = part.ring_within(colors.accent);
        }
        part.into()
    }
}

struct State {
    tabs: Vec<Id>,
}

#[derive(Debug, Clone)]
enum Event<Message> {
    Own(Message),
    Go(usize),
}

impl<'a, Message: Clone + 'a> From<Tabs<'a, Message>> for Element<'a, Message> {
    fn from(own: Tabs<'a, Message>) -> Self {
        let own = Rc::new(own);
        let count = own.options.len();
        // Sekme sayısı değişince kimlikler baştan kurulur.
        // The identities are set up again when the number of tabs changes.
        let id = Id::from(format!("tabs-{count}"));
        let start = move || State {
            tabs: (0..count).map(|_| Id::unique()).collect(),
        };
        let shown = Rc::clone(&own);
        let view = move |state: &State| shown.view(state);
        let update = move |state: &mut State, event, out: &mut Vec<Message>| match event {
            Event::Own(message) => {
                out.push(message);
                Wish::NONE
            }
            Event::Go(index) => {
                if index != own.selected {
                    out.push(own.options[index].1.clone());
                }
                Wish::seen(state.tabs[index].clone())
            }
        };
        Local::new(Some(id), start, view, update).into()
    }
}
