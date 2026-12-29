use std::time::Instant;

use accesskit::Role;
use iced::advanced::svg::{Renderer as _, Svg};
use iced::advanced::widget::{Id, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer};
use iced::keyboard::key::Named;
use iced::widget::{button, container, svg, text};
use iced::{Border, Element, Event, Length, Rectangle, Size, Theme, mouse, window};
use turevia_theme::{ButtonKind, HOVER, Icon, PRESS, size};

use crate::part::Part;
use crate::ui::{Ui, paint};

/// Düğme. `on_press` verilmezse pasiftir.
/// Button. It is disabled if `on_press` is not given.
pub struct Button<'a, Message> {
    ui: Ui,
    label: String,
    kind: ButtonKind,
    icon: Option<Icon>,
    only_icon: bool,
    busy: bool,
    tip: Option<String>,
    on_press: Option<Message>,
    id: Option<Id>,
    lifetime: std::marker::PhantomData<&'a ()>,
}

impl<'a, Message: Clone + 'a> Button<'a, Message> {
    /// Yazılı düğme.
    /// Button with a text.
    pub fn new(ui: &Ui, label: impl Into<String>) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            kind: ButtonKind::default(),
            icon: None,
            only_icon: false,
            busy: false,
            tip: None,
            on_press: None,
            id: None,
            lifetime: std::marker::PhantomData,
        }
    }

    /// Yalnız simge taşıyan düğme. `label` ekran okuyucuda okunur ve ipucunda görünür.
    /// Button that carries only an icon. `label` is read by the screen reader and shown in the
    /// tooltip.
    pub fn only_icon(ui: &Ui, icon: Icon, label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            tip: Some(label.clone()),
            only_icon: true,
            kind: ButtonKind::Quiet,
            ..Self::new(ui, label).icon(icon)
        }
    }

    /// Düğmenin türü.
    /// The kind of the button.
    #[must_use]
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }

    /// Yazının önündeki simge.
    /// The icon in front of the text.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// İş sürüyor mu? Bekleyen düğme basılmaz ama odağı kaybetmez.
    /// Is work in progress? A waiting button cannot be pressed but keeps the focus.
    #[must_use]
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// İpucunda görünen ve ekran okuyucuda okunan ek açıklama.
    /// Extra explanation shown in the tooltip and read by the screen reader.
    #[must_use]
    pub fn tip(mut self, text: impl Into<String>) -> Self {
        self.tip = Some(text.into());
        self
    }

    /// Basılınca gönderilecek ileti.
    /// The message to send when pressed.
    #[must_use]
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// Klavye odağını [`focus`](crate::focus()) ile buraya getirmek için kullanılan kimlik.
    /// The identity used to bring the keyboard focus here with [`focus`](crate::focus()).
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl<'a, Message: Clone + 'a> From<Button<'a, Message>> for Element<'a, Message> {
    fn from(own: Button<'a, Message>) -> Self {
        let ui = own.ui;
        let disabled = own.on_press.is_none();
        let fade = if disabled { 0.5 } else { 1.0 };
        let (tones, ink) = (own.kind.colors(ui.colors()), ui.colors().text);
        let color = paint(tones.text).scale_alpha(fade);

        let mut items = Vec::new();
        if own.busy {
            items.push(Element::new(Spinner {
                color,
                still: ui.still,
            }));
        } else if let Some(icon) = own.icon {
            items.push(ui.painted_icon(icon, color));
        }
        if !own.only_icon {
            let label = text(own.label.clone()).size(size::TEXT).font(ui.strong());
            items.push(label.color(color).into());
        }
        let side = if own.only_icon { 0.0 } else { size::GAP * 2.0 };
        let content = container(ui.row(items))
            .center_y(Length::Shrink)
            .padding([(size::BUTTON - size::ICON) / 2.0 - 1.0, side]);
        let content = if own.only_icon {
            content.center_x(size::BUTTON)
        } else {
            content
        };

        let press = own.on_press.clone().filter(|_| !own.busy);
        let drawn = button(content)
            .padding(0)
            .on_press_maybe(press.clone())
            .style(move |_, status| {
                let share = match status {
                    button::Status::Hovered => HOVER,
                    button::Status::Pressed => PRESS,
                    _ => 0.0,
                };
                let ground = match tones.ground {
                    Some(ground) => paint(ground.mix(ink, share)),
                    None => paint(ink).scale_alpha(share),
                };
                button::Style {
                    background: Some(ground.scale_alpha(fade).into()),
                    text_color: color,
                    border: Border {
                        color: tones.border.map_or(iced::Color::TRANSPARENT, |border| {
                            paint(border).scale_alpha(fade)
                        }),
                        width: 1.0,
                        radius: size::CONTROL_RADIUS.into(),
                    },
                    ..button::Style::default()
                }
            });

        let mut part = Part::new(Role::Button, own.label.clone(), drawn);
        (part.facts.busy, part.facts.disabled) = (own.busy, disabled);
        if !disabled {
            let message = press.clone();
            part = part.keys(&ui, move |key| {
                let pressed = matches!(key, Named::Enter | Named::Space);
                message.clone().filter(|_| pressed)
            });
        }
        if let Some(message) = press {
            part = part.on_press(message);
        }
        if let Some(id) = own.id {
            part = part.id(id);
        }
        match own.tip {
            Some(tip) => part.tip(&ui, tip).into(),
            None => part.into(),
        }
    }
}

/// Bekleyen düğmedeki dönen simge. Hareket azaltılmışsa durur.
/// The spinning icon in a waiting button. It stands still if motion is reduced.
struct Spinner {
    color: iced::Color,
    still: bool,
}

/// Bir turun süresi.
/// How long one turn takes.
const TURN: f32 = 1.0;

struct Spin {
    start: Instant,
    turn: f32,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Spinner {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Spin>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Spin {
            start: Instant::now(),
            turn: 0.0,
        })
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(size::ICON), Length::Fixed(size::ICON))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::new(size::ICON, size::ICON))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && !self.still
        {
            let spin: &mut Spin = tree.state.downcast_mut();
            spin.turn = now.duration_since(spin.start).as_secs_f32() / TURN % 1.0;
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        const ARC: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2.5" stroke-linecap="round"><path d="M12 3a9 9 0 1 1-9 9"/></svg>"#;
        let spin: &Spin = tree.state.downcast_ref();
        let drawing = Svg::new(svg::Handle::from_memory(ARC))
            .color(self.color)
            .rotation(iced::Radians(spin.turn * std::f32::consts::TAU));
        renderer.draw_svg(drawing, layout.bounds(), *viewport);
    }
}
