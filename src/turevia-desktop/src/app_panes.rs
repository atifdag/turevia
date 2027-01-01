//! Çerçevenin ayrıntı paneli ve alt paneli: başlık, inceltme düğmesi ve kendi içinde kayan içerik.\
//! The details pane and the bottom pane of the frame: the heading, the shrinking button and the
//! content that scrolls on its own.

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::widget::{Space, container};
use iced::{Border, Element, Length, Padding};
use turevia_messages::Words;
use turevia_shell::{PaneLook, Panel, Region};
use turevia_theme::{Icon, size};

use crate::Button;
use crate::local::Once;
use crate::panes::HEAD;
use crate::part::Part;
use crate::ui::{Ui, paint};

pub(crate) type OnPanel<'a, Message> = Box<dyn Fn(Panel) -> Message + 'a>;

/// Uygulamanın çerçeveye verdiği panel.\
/// The pane the app gives to the frame.
pub(crate) struct Pane<'a, Message> {
    pub panel: Panel,
    pub on_change: OnPanel<'a, Message>,
    pub content: Once<Option<Element<'a, Message>>>,
}

/// Paneli ince şeride indiren veya genişleten düğme. Oku, panelin gideceği yönü gösterir.\
/// The button that takes the pane down to a thin strip or widens it. Its arrow shows where the
/// pane will go.
pub(crate) fn shrink_button<'a, Message: Clone + 'a>(
    ui: &Ui,
    region: Region,
    look: PaneLook,
    id: Id,
    press: Message,
) -> Button<'a, Message> {
    let words = Words::of(&ui.locale);
    let thin = look == PaneLook::Strip;
    let icon = match (region, thin) {
        (Region::Bottom, false) => Icon::ChevronDown,
        (Region::Bottom, true) => Icon::ChevronUp,
        (Region::Details, false) | (Region::Navigation, true) => Icon::ChevronEnd,
        _ => Icon::ChevronStart,
    };
    let name = if look == PaneLook::Over {
        region.toggle_name(words, true)
    } else {
        region.shrink_name(words, thin)
    };
    Button::only_icon(ui, icon, name).on_press(press).id(id)
}

/// Panelin çizimi.\
/// The drawing of the pane.
pub(crate) fn pane<'a, Message: Clone + 'a>(
    ui: &Ui,
    region: Region,
    look: PaneLook,
    shrink: Button<'a, Message>,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    let colors = *ui.colors();
    let name = region.name(Words::of(&ui.locale));
    let thin = look == PaneLook::Strip;
    let (start, end) = (size::GAP * 2.0, size::GAP);
    let inside: Element<'a, Message> = if thin && region == Region::Details {
        let mark = ui.icon(Icon::Info, colors.muted);
        let strip = ui.column(vec![shrink.into(), mark]);
        let strip = container(strip.align_x(iced::Center)).center_x(Length::Fill);
        strip.padding([size::GAP, 0.0]).into()
    } else {
        let title = ui.strong_text(name).size(16).color(paint(ui.heading()));
        let head = ui.row(vec![ui.filling(title), shrink.into()]);
        let (left, right) = if ui.rtl() { (end, start) } else { (start, end) };
        let head = container(head).center_y(HEAD - 2.0).padding(Padding {
            left,
            right,
            ..Padding::ZERO
        });
        let body = if thin {
            Space::new().into()
        } else {
            let content = container(content).width(Length::Fill).padding(Padding {
                top: size::GAP / 2.0,
                right: start,
                bottom: start - size::GAP,
                left: start,
            });
            // Kaydırma çubuğu alttaki yuvarlak köşeye taşmaz.
            // The scroll bar does not run over the round corner at the bottom.
            let area = ui.bare_scroll(content).height(Length::Fill);
            let area: Element<'a, Message> = container(area)
                .padding(Padding::ZERO.bottom(size::GAP))
                .into();
            area
        };
        ui.column(vec![head.into(), body]).spacing(0).into()
    };
    let body = container(inside)
        .padding(1)
        .clip(true)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| {
            container::background(paint(colors.surface)).border(Border {
                color: paint(colors.line),
                width: 1.0,
                radius: size::PANEL_RADIUS.into(),
            })
        });
    Part::new(Role::Region, name, body).mark(region.id()).into()
}
