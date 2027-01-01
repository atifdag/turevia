use accesskit::Role;
use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::{button, container, text};
use iced::{Border, Element, Length};
use turevia_theme::{ButtonColors, ButtonKind, Color, HOVER, Icon, PRESS, size};

use crate::motion::{Motion, Shape};
use crate::part::Part;
use crate::ui::{Ui, paint};

/// Bulunulan yerin zeminindeki ana rengin payı.\
/// The share of the accent color in the ground of the current place.
pub(crate) const LIT: f32 = 0.16;

/// Açtığı bölüm görünen düğmenin zeminindeki yazı renginin payı.\
/// The share of the text color in the ground of a button whose part is seen.
const HELD: f32 = 0.14;

/// Düğme. `on_press` verilmezse pasiftir.\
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
    ink: Option<Color>,
    tail: Option<Icon>,
    expanded: Option<bool>,
    pressed: Option<bool>,
    tight: bool,
    told: Option<String>,
    corners: iced::border::Radius,
    lit: bool,
    held: bool,
    wide: bool,
    height: Length,
    face: Option<Element<'a, Message>>,
}

impl<'a, Message: Clone + 'a> Button<'a, Message> {
    /// Yazılı düğme.\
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
            ink: None,
            tail: None,
            expanded: None,
            pressed: None,
            tight: false,
            told: None,
            corners: size::CONTROL_RADIUS.into(),
            lit: false,
            held: false,
            wide: false,
            height: Length::Shrink,
            face: None,
        }
    }

    /// Yalnız simge taşıyan düğme. `label` ekran okuyucuda okunur ve ipucunda görünür.\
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

    /// Düğmenin türü.\
    /// The kind of the button.
    #[must_use]
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }

    /// Yazının önündeki simge.\
    /// The icon in front of the text.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// İş sürüyor mu? Bekleyen düğme basılmaz ama odağı kaybetmez.\
    /// Is work in progress? A waiting button cannot be pressed but keeps the focus.
    #[must_use]
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// İpucunda görünen ve ekran okuyucuda okunan ek açıklama.\
    /// Extra explanation shown in the tooltip and read by the screen reader.
    #[must_use]
    pub fn tip(mut self, text: impl Into<String>) -> Self {
        self.tip = Some(text.into());
        self
    }

    /// Basılınca gönderilecek ileti.\
    /// The message to send when pressed.
    #[must_use]
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// Klavye odağını [`focus`](crate::focus()) ile buraya getirmek için kullanılan kimlik.\
    /// The identity used to bring the keyboard focus here with [`focus`](crate::focus()).
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub(crate) fn map<Other: Clone + 'a>(
        self,
        change: impl Fn(Message) -> Other + 'a,
    ) -> Button<'a, Other> {
        Button {
            ui: self.ui,
            label: self.label,
            kind: self.kind,
            icon: self.icon,
            only_icon: self.only_icon,
            busy: self.busy,
            tip: self.tip,
            on_press: self.on_press.map(&change),
            id: self.id,
            ink: self.ink,
            tail: self.tail,
            expanded: self.expanded,
            pressed: self.pressed,
            tight: self.tight,
            told: self.told,
            corners: self.corners,
            lit: self.lit,
            held: self.held,
            wide: self.wide,
            height: self.height,
            face: self.face.map(|face| face.map(change)),
        }
    }

    pub(crate) const fn is_busy(&self) -> bool {
        self.busy
    }

    pub(crate) const fn is_disabled(&self) -> bool {
        self.on_press.is_none()
    }

    pub(crate) const fn look(&self) -> ButtonKind {
        self.kind
    }

    pub(crate) fn name(&self) -> &str {
        &self.label
    }

    /// Dolu renkli zeminin üstünde durur; yazısı, simgesi ve odak çerçevesi verilen renktedir.\
    /// It stands on a ground filled with a color; its text, icon and focus ring have the given
    /// color.
    pub(crate) fn ink(mut self, color: Color) -> Self {
        self.ink = Some(color);
        self
    }

    /// Yazının sonundaki simge.\
    /// The icon at the end of the text.
    pub(crate) fn tail(mut self, icon: Icon) -> Self {
        self.tail = Some(icon);
        self
    }

    /// Menü açan düğmede menünün açık olup olmadığı.\
    /// For a button that opens a menu, whether the menu is open.
    pub(crate) fn expanded(mut self, open: bool) -> Self {
        self.expanded = Some(open);
        self
    }

    /// Açık kalan düğme basılı görünür, örneğin yıldızlı e-postanın yıldızı.\
    /// A button that stays on looks pressed, for example the star of a starred email.
    pub(crate) fn pressed(mut self, on: bool) -> Self {
        self.pressed = Some(on);
        self
    }

    /// Ekran okuyucuda yazısının yerine okunan ad.\
    /// The name read by the screen reader instead of its text.
    pub(crate) fn told(mut self, name: String) -> Self {
        self.told = Some(name);
        self
    }

    /// Köşelerinin yuvarlaklığı.\
    /// How round its corners are.
    pub(crate) fn corners(mut self, corners: impl Into<iced::border::Radius>) -> Self {
        self.corners = corners.into();
        self
    }

    /// Seçili duran düğme: bulunulan yer.\
    /// A button that stands chosen: the current place.
    pub(crate) fn lit(mut self, lit: bool) -> Self {
        self.lit = lit;
        self
    }

    /// Açtığı bölüm görünürken zemini belirgin duran düğme.\
    /// A button whose ground stays marked while the part it opens is seen.
    pub(crate) fn held(mut self, held: bool) -> Self {
        self.held = held;
        self
    }

    /// Yazının ve simgenin yerine duran çizim; düğme onun boyundadır.\
    /// The drawing that stands in place of the text and the icon; the button is as large as it.
    pub(crate) fn face(mut self, face: Element<'a, Message>) -> Self {
        self.face = Some(face);
        self
    }

    /// Verilen yerin bütün enini kaplar.\
    /// It takes the whole width of the place it is given.
    #[must_use]
    pub fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// Düğmenin yüksekliği.\
    /// The height of the button.
    pub(crate) fn height(mut self, height: f32) -> Self {
        self.height = Length::Fixed(height);
        self
    }

    /// Yanlarında az boşluk olan, ince yazılı düğme.\
    /// A button with little space at its sides and thin text.
    pub(crate) fn tight(mut self) -> Self {
        self.tight = true;
        self
    }
}

impl<'a, Message: Clone + 'a> From<Button<'a, Message>> for Element<'a, Message> {
    fn from(own: Button<'a, Message>) -> Self {
        let ui = own.ui;
        let disabled = own.on_press.is_none();
        let fade = if disabled { 0.5 } else { 1.0 };
        let own_ink = own.ink.map(|text| ButtonColors {
            text,
            ground: None,
            border: None,
        });
        let mut tones = own_ink.unwrap_or_else(|| own.kind.colors(ui.colors()));
        if own.lit {
            let colors = ui.colors();
            tones.ground = Some(colors.surface.mix(colors.accent, LIT));
            tones.text = colors.text.mix(colors.accent, 0.68);
        }
        if own.pressed == Some(true) {
            tones.text = ui.colors().accent;
        }
        let ink = own.ink.unwrap_or(ui.colors().text);
        let color = paint(tones.text).scale_alpha(fade);

        let mut items = Vec::new();
        if own.busy {
            items.push(Element::new(Motion::new(Shape::Spinner(color), ui.still)));
        } else if let Some(icon) = own.icon {
            items.push(ui.painted_icon(icon, color));
        }
        if !own.only_icon {
            let label = text(own.label.clone())
                .size(size::TEXT)
                .line_height(iced::Pixels(size::ICON))
                .align_y(iced::alignment::Vertical::Center)
                .font(if own.tight { ui.font() } else { ui.strong() });
            items.push(label.color(color).into());
        }
        items.extend(own.tail.map(|icon| ui.painted_icon(icon, color)));
        let side = match (own.only_icon, own.tight) {
            (true, _) => 0.0,
            (_, true) => size::GAP,
            _ => size::GAP * 2.0,
        };
        let content =
            container(ui.row(items)).padding([(size::BUTTON - size::ICON) / 2.0 - 1.0, side]);
        let content = if let Some(face) = own.face {
            container(face)
        } else if own.only_icon {
            content.center_x(size::BUTTON)
        } else {
            content
        };

        let (content, width) = if own.wide {
            (content.center_x(Length::Fill), Length::Fill)
        } else {
            (content, Length::Shrink)
        };

        let press = own.on_press.clone().filter(|_| !own.busy);
        let drawn = button(content.center_y(own.height))
            .padding(0)
            .width(width)
            .on_press_maybe(press.clone())
            .style(move |_, status| {
                let rest = if own.held { HELD } else { 0.0 };
                let share = rest
                    + match status {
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
                        radius: own.corners,
                    },
                    ..button::Style::default()
                }
            });

        let mut part = Part::new(Role::Button, own.told.unwrap_or(own.label), drawn);
        (part.facts.busy, part.facts.disabled) = (own.busy, disabled);
        part.facts.expanded = own.expanded;
        part.facts.selected = own.lit.then_some(true);
        part.facts.tell_state(&ui);
        part.facts.checked = own.pressed;
        if !disabled {
            let message = press.clone();
            part = part.keys(&ui, move |key| {
                let pressed = matches!(key, Named::Enter | Named::Space);
                message.clone().filter(|_| pressed)
            });
            if let Some(ink) = own.ink {
                part = part.ring(ink);
            }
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
