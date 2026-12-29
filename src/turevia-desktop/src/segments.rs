use accesskit::Role;
use iced::keyboard::key::Named;
use iced::widget::{button, container, space, stack, text};
use iced::{Border, Element, Length};
use turevia_theme::{HOVER, size};

use crate::part::Part;
use crate::ui::{Ui, paint};

/// Yan yana duran, biri hep seçili olan seçenekler. Tab grupta bir kez durur, ok tuşları seçer.
/// Options side by side, one of which is always selected. Tab stops once in the group and the arrow
/// keys select.
pub struct Segments<'a, Message> {
    ui: Ui,
    label: String,
    options: Vec<(String, bool, Message)>,
    lifetime: std::marker::PhantomData<&'a ()>,
}

impl<'a, Message: Clone + 'a> Segments<'a, Message> {
    /// Seçenekleri kurar. `label` ekran okuyucuda okunan addır.
    /// Sets up the options. `label` is the name read by the screen reader.
    pub fn new<T: PartialEq>(
        ui: &Ui,
        label: impl Into<String>,
        options: impl IntoIterator<Item = (T, String)>,
        selected: &T,
        on_select: impl Fn(T) -> Message,
    ) -> Self {
        let options = options.into_iter();
        Self {
            ui: *ui,
            label: label.into(),
            options: options
                .map(|(value, text)| (text, value == *selected, on_select(value)))
                .collect(),
            lifetime: std::marker::PhantomData,
        }
    }
}

/// Ok tuşunun kaç seçenek ilerlettiği. Sağdan sola dilde sağ ve sol yer değiştirir.
/// How many options an arrow key moves. In a right-to-left language right and left change places.
fn step(key: Named, rtl: bool) -> Option<isize> {
    match key {
        Named::ArrowDown => Some(1),
        Named::ArrowUp => Some(-1),
        Named::ArrowRight => Some(if rtl { -1 } else { 1 }),
        Named::ArrowLeft => Some(if rtl { 1 } else { -1 }),
        _ => None,
    }
}

impl<'a, Message: Clone + 'a> From<Segments<'a, Message>> for Element<'a, Message> {
    fn from(own: Segments<'a, Message>) -> Self {
        let ui = own.ui;
        let colors = *ui.colors();
        let selected = own.options.iter().position(|(_, checked, _)| *checked);
        let messages: Vec<Message> = own.options.iter().map(|one| one.2.clone()).collect();

        let mut items = Vec::new();
        for (label, checked, message) in own.options {
            let ground = if checked {
                colors.selected
            } else {
                colors.surface
            };
            let words = text(label.clone()).size(size::TEXT).font(ui.font());
            let drawn = button(words)
                .padding([(size::BUTTON - size::TEXT * 1.3) / 2.0, size::GAP * 1.5])
                .on_press(message.clone())
                .style(move |_, status| {
                    let share = match status {
                        button::Status::Hovered | button::Status::Pressed if !checked => HOVER,
                        _ => 0.0,
                    };
                    button::Style {
                        background: Some(paint(ground.mix(colors.text, share)).into()),
                        text_color: paint(colors.text),
                        border: iced::border::rounded(size::CONTROL_RADIUS - 1.0),
                        ..button::Style::default()
                    }
                });
            // Seçili olan yalnız renkle değil, altındaki çizgiyle de belli olur.
            // The selected one is told apart not only by color but also by the line under it.
            let mut layers = stack![drawn];
            if checked {
                let line = container(space().width(Length::Fill).height(3))
                    .style(move |_| container::background(paint(colors.accent)));
                let line = container(line).padding([0.0, size::CONTROL_RADIUS]);
                layers = layers.push(line.align_bottom(Length::Fill));
            }
            let mut part = Part::new(Role::RadioButton, label, layers).on_press(message);
            part.facts.checked = Some(checked);
            items.push(part.into());
        }
        let frame = container(ui.row(items).spacing(0))
            .padding(1)
            .style(move |_| {
                container::background(paint(colors.surface)).border(Border {
                    color: paint(colors.control),
                    width: 1.0,
                    radius: size::CONTROL_RADIUS.into(),
                })
            });
        Part::new(Role::RadioGroup, own.label, frame)
            .keys(&ui, move |key| {
                let count = isize::try_from(messages.len()).ok()?;
                let now = isize::try_from(selected.unwrap_or(0)).ok()?;
                let next = (now + step(key, ui.rtl())?).rem_euclid(count.max(1));
                messages.get(usize::try_from(next).ok()?).cloned()
            })
            .into()
    }
}
