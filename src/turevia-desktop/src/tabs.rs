//! Sayfa içindeki sekmeler.
//! Tabs inside a page.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::{button, container, space};
use iced::{Border, Element, Length, Padding, gradient};
use turevia_theme::{Color, HOVER, size};

use crate::local::{Local, Once, Wish};
use crate::part::Part;
use crate::segments::step;
use crate::ui::{Ui, paint};

/// Ana ve alt sekmenin yüksekliği.
/// The height of a main tab and of a sub tab.
const HEIGHT: [f32; 2] = [46.0, 42.0];

/// Ana sekmenin yazı boyu.
/// The text size of a main tab.
const TEXT: f32 = 15.0;

/// Uzun sayfayı bölümlere ayıran sekmeler. Tab bir kez durur; oklar komşu sekmeyi, Home ve End ilk
/// ve son sekmeyi açar.
/// Tabs that divide a long page into parts. Tab stops once; the arrows open the neighbor tab, Home
/// and End the first and the last one.
///
/// ```
/// use turevia_desktop::{Tabs, Ui};
///
/// #[derive(Clone, PartialEq)]
/// enum Part {
///     Orders,
///     Notes,
/// }
///
/// fn customer<'a>(ui: &Ui, open: &Part) -> iced::Element<'a, Part> {
///     let content = match open {
///         Part::Orders => ui.text("Siparişler"),
///         Part::Notes => ui.text("Notlar"),
///     };
///     let all = [(Part::Orders, "Siparişler".to_owned()), (Part::Notes, "Notlar".to_owned())];
///     Tabs::new(ui, "Müşteri", all, open, |part| part, content).into()
/// }
/// ```
pub struct Tabs<'a, Message> {
    ui: Ui,
    label: String,
    options: Vec<(String, Message)>,
    selected: usize,
    /// Başka bir sekmenin içinde mi?
    /// Is it inside another tab?
    inner: bool,
    flush: bool,
    content: Once<Element<'a, Message>>,
}

impl<'a, Message: Clone + 'a> Tabs<'a, Message> {
    /// Sekmeleri ve seçili olanın içeriğini kurar. `label` ekran okuyucuda okunan addır.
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

    /// Başka bir sekmenin içinde duran alt sekmeler. Dıştaki sekme [`flush`](Self::flush) ile
    /// kurulur.
    /// Sub tabs inside another tab. The outer tabs are set up with [`flush`](Self::flush).
    #[must_use]
    pub fn inner(mut self) -> Self {
        self.inner = true;
        self
    }

    /// İçerik panelin kenarına dayanır, çevresinde boşluk kalmaz.
    /// The content reaches the edge of the panel, with no space around it.
    #[must_use]
    pub fn flush(mut self) -> Self {
        self.flush = true;
        self
    }

    fn view(&self, state: &State) -> Element<'a, Event<Message>> {
        let ui = &self.ui;
        let colors = *ui.colors();
        let tabs = (0..self.options.len()).map(|index| self.tab(index, state));
        let tabs = ui.row(tabs.collect()).spacing(size::GAP / 2.0);
        let strip = ui.wide_scroll(tabs);
        let list = Part::new(Role::TabList, self.label.clone(), strip);
        let content = container(self.content.take().map(Event::Own)).width(Length::Fill);
        let content = content.padding(if self.flush { 0.0 } else { size::GAP * 2.0 });
        let name = self.options.get(self.selected);
        let name = name.map(|(name, _)| name.clone()).unwrap_or_default();
        let content = Part::new(Role::TabPanel, name, content);
        let line = |height: f32, color: Color| {
            let line = container(space().width(Length::Fill).height(height));
            line.style(move |_| container::background(paint(color)))
        };
        if self.inner {
            let ground = colors.surface.mix(colors.accent, 0.09);
            let strip = container(list).width(Length::Fill).padding(Padding {
                top: size::GAP,
                right: size::GAP * 2.0,
                bottom: 0.0,
                left: size::GAP * 2.0,
            });
            let strip = strip.style(move |_| container::background(paint(ground)));
            let parts = vec![strip.into(), line(1.0, colors.line).into(), content.into()];
            return ui.column(parts).spacing(0).into();
        }
        let round = size::PANEL_RADIUS;
        let panel = container(content).padding(1).style(move |_| {
            container::background(paint(colors.surface)).border(Border {
                color: paint(colors.line),
                width: 1.0,
                radius: iced::border::bottom(round),
            })
        });
        let parts = vec![list.into(), line(2.0, colors.accent).into(), panel.into()];
        ui.column(parts).spacing(0).into()
    }

    fn tab(&self, index: usize, state: &State) -> Element<'a, Event<Message>> {
        let ui = &self.ui;
        let (colors, chosen, inner) = (*ui.colors(), index == self.selected, self.inner);
        let label = self.options[index].0.clone();
        let ink = match (chosen, inner) {
            (true, true) => colors.accent,
            (true, false) => colors.on_accent,
            (false, _) => colors.muted.mix(colors.text, 0.3),
        };
        let words = ui.text(label.clone()).color(paint(ink));
        let words = if chosen || !inner {
            words.font(ui.strong())
        } else {
            words
        };
        let words = words.size(if inner { size::TEXT } else { TEXT });
        let height = HEIGHT[usize::from(inner)];
        let round = if inner {
            size::CONTROL_RADIUS
        } else {
            size::PANEL_RADIUS
        };
        let drawn = button(container(words).center_y(height))
            .padding([0.0, size::GAP * 2.0])
            .on_press(Event::Go(index))
            .style(move |_, status| {
                let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
                let ground: iced::Background = match (chosen, inner) {
                    (true, true) => paint(colors.surface).into(),
                    (true, false) => {
                        let light = colors.accent.mix(colors.on_accent, 0.1);
                        gradient::Linear::new(iced::Degrees(165.0))
                            .add_stop(0.0, paint(light))
                            .add_stop(0.8, paint(colors.accent))
                            .into()
                    }
                    _ if hovered => paint(colors.text).scale_alpha(HOVER).into(),
                    _ => iced::Color::TRANSPARENT.into(),
                };
                button::Style {
                    background: Some(ground),
                    text_color: paint(ink),
                    border: Border {
                        radius: iced::border::top(round),
                        ..Border::default()
                    },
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
            part = part.ring_within(if inner {
                colors.accent
            } else {
                colors.on_accent
            });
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
