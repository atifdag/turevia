//! İşin ve kaydın durumunu gösteren parçalar.
//! The parts that show the state of work and of a record.

use accesskit::Role;
use iced::advanced::layout::Node;
use iced::widget::{Space, container, row, space};
use iced::{Border, Element, Length, Point, Size};
use turevia_locale::{Locale, fill};
use turevia_messages::Words;
use turevia_theme::{Color, Icon, Tone, size};

use crate::motion::{LINE, Late, Motion, Shape};
use crate::over::Over;
use crate::part::Part;
use crate::ui::{Ui, paint};

/// Yüzdenin dildeki yazılışı.
/// How the percentage is written in the language.
pub(crate) fn percent(value: u8, locale: &Locale) -> String {
    let value = [("value", i64::from(value).into())];
    fill(Words::of(locale).percent, locale, &value)
}

/// İlerleme çizgisi; yüzde bilinmiyorsa hareket eder.
/// The progress line; it moves if the percentage is not known.
pub(crate) fn line<'a, Message: 'a>(ui: &Ui, value: Option<u8>) -> Element<'a, Message> {
    let (accent, ground) = (paint(ui.colors().accent), paint(ui.colors().line));
    let Some(value) = value else {
        return Element::new(Motion::new(Shape::Slide(accent, ground), ui.still));
    };
    let value = u16::from(value.min(100));
    let bar = |share: u16, color| {
        let bar = container(Space::new().width(Length::Fill).height(LINE));
        let bar = bar.width(Length::FillPortion(share));
        bar.style(move |_| container::background(color).border(iced::border::rounded(LINE / 2.0)))
    };
    let (done, rest) = (bar(value, accent), bar(100 - value, ground));
    match value {
        0 => rest.into(),
        100 => done.into(),
        _ if ui.rtl() => row![rest, done].into(),
        _ => row![done, rest].into(),
    }
}

/// Küçük yazılı, dolu ve yuvarlak zemin.
/// A filled round ground with a small text.
fn pill<'a, Message: 'a>(
    ui: &Ui,
    text: String,
    (ink, ground): (Color, Color),
) -> container::Container<'a, Message> {
    let words = ui.text(text).size(size::SMALL_TEXT).font(ui.strong());
    container(words.color(paint(ink))).style(move |_| {
        container::background(paint(ground)).border(iced::border::rounded(size::PANEL_RADIUS))
    })
}

impl Ui {
    /// Türün ekran okuyucuda okunan adı.
    /// The name of the kind read by the screen reader.
    pub(crate) fn told(&self, tone: Tone, text: &str) -> String {
        let words = Words::of(&self.locale);
        let kind = match tone {
            Tone::Plain => return text.to_owned(),
            Tone::Info => words.info,
            Tone::Success => words.success,
            Tone::Warning => words.warning,
            Tone::Danger => words.error,
        };
        format!("{kind}: {text}")
    }

    /// Sorun bitene kadar kalan uyarı şeridi; `action` çözüm düğmesidir.
    /// An alert strip that stays until the problem is over; `action` is the button that solves it.
    pub fn alert<'a, Message: Clone + 'a>(
        &self,
        tone: Tone,
        text: &str,
        action: Option<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let colors = self.colors();
        let ink = tone.color(colors);
        let mut inside = Vec::new();
        inside.extend(tone.icon().map(|icon| self.icon(icon, ink)));
        inside.push(self.filling(self.passage(text, colors.text, size::TEXT)));
        let role = if tone == Tone::Danger {
            Role::Alert
        } else {
            Role::Status
        };
        // Düğme, okunan yazının içinde değil yanındadır.
        // The button is next to the text that is read, not inside it.
        let said = Part::new(role, self.told(tone, text), self.row(inside)).live();
        let mut all = vec![self.filling(said)];
        all.extend(action);
        let ground = paint(colors.surface.mix(ink, 0.08));
        container(self.row(all))
            .padding([size::GAP, size::GAP * 1.5])
            .width(Length::Fill)
            .style(move |_| {
                container::background(ground).border(Border {
                    color: paint(ink),
                    width: 1.0,
                    radius: size::CONTROL_RADIUS.into(),
                })
            })
            .into()
    }

    /// Satırda kalan yeri kaplayan, okuma yönünün başına yaslı içerik.
    /// Content that takes the room left in the row and leans on the start of the reading direction.
    pub(crate) fn filling<'a, Message: 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let side = if self.rtl() {
            iced::Alignment::End
        } else {
            iced::Alignment::Start
        };
        container(content).width(Length::Fill).align_x(side).into()
    }

    /// İlerleme çizgisi: işin adı ve yüzdesi. Süresi bilinmeyen işte `value` `None` olur.
    /// Progress line: the name of the work and its percentage. `value` is `None` for work whose
    /// length is not known.
    pub fn progress<'a, Message: Clone + 'a>(
        &self,
        label: &str,
        value: Option<u8>,
    ) -> Element<'a, Message> {
        let value = value.map(|value| value.min(100));
        let written = value.map(|value| percent(value, &self.locale));
        let mut head = vec![self.filling(self.passage(label, self.colors().text, size::TEXT))];
        head.extend(written.clone().map(|text| self.text(text).into()));
        let content = self.column(vec![self.row(head).into(), line(self, value)]);
        let mut part = Part::new(
            Role::ProgressIndicator,
            label,
            content.spacing(size::GAP / 2.0),
        );
        part.facts.range = value.map(|value| [value.into(), 0.0, 100.0]);
        part.facts.value = written;
        part.into()
    }

    /// Dönen simge ve yapılan işin adı; ad verilmezse “Yükleniyor” yazar. 0,3 saniyeden kısa işte
    /// görünmez.
    /// A turning icon and the name of the work being done; it says “Loading” if no name is given.
    /// It is not seen for work shorter than 0.3 seconds.
    #[must_use]
    pub fn loading<'a, Message: Clone + 'a>(&self, label: Option<&str>) -> Element<'a, Message> {
        let label = label.unwrap_or(Words::of(&self.locale).loading);
        let color = self.colors().muted;
        let icon = Motion::new(Shape::Spinner(paint(self.colors().accent)), self.still);
        let content = self.row(vec![
            Element::new(icon),
            self.passage(label, color, size::TEXT),
        ]);
        let part = Part::new(Role::Status, label, content).live();
        Element::new(Late(part.into()))
    }

    /// Liste ilk kez yüklenirken satırların yerini tutan taslak.
    /// A placeholder that keeps the place of the rows while a list loads for the first time.
    #[must_use]
    pub fn skeleton<'a, Message: Clone + 'a>(&self, rows: u16) -> Element<'a, Message> {
        let color = paint(self.colors().line);
        let drawn = Motion::new(Shape::Rows(rows, color, self.rtl()), self.still);
        let label = Words::of(&self.locale).loading;
        let mut part = Part::new(Role::Status, label, Element::new(drawn)).live();
        part.facts.busy = true;
        part.into()
    }

    /// Durumu bir iki sözcükle yazan rozet.
    /// A badge that tells a state in a word or two.
    pub fn badge<'a, Message: 'a>(
        &self,
        label: impl Into<String>,
        tone: Tone,
    ) -> Element<'a, Message> {
        let colors = self.colors();
        let paints = match tone {
            Tone::Plain => (colors.accent, colors.selected),
            _ => (colors.surface, tone.color(colors)),
        };
        pill(self, label.into(), paints)
            .padding([2.0, size::GAP])
            .into()
    }

    /// Etkin durumun rozeti; temanın ana rengiyle doludur.
    /// The badge of an active state; it is filled with the accent color of the theme.
    pub fn active_badge<'a, Message: 'a>(&self, label: impl Into<String>) -> Element<'a, Message> {
        let colors = (self.colors().on_accent, self.colors().accent);
        pill(self, label.into(), colors)
            .padding([2.0, size::GAP])
            .into()
    }

    /// Öğenin köşesindeki sayı; sıfırken görünmez. `label` ekran okuyucuda okunan tam adıdır:
    /// “3 okunmamış ileti”.
    /// The number at the corner of an item; it is not seen while it is zero. `label` is its full
    /// name read by the screen reader: “3 unread messages”.
    pub fn count_badge<'a, Message: Clone + 'a>(
        &self,
        count: u32,
        label: impl Into<String>,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let written = match count {
            0..=99 => self.locale.numbers.format(count.into(), 0),
            _ => "99+".to_owned(),
        };
        let colors = (self.colors().on_danger, self.colors().danger);
        let bubble = pill(self, written, colors)
            .padding([1.0, 5.0])
            .center_x(Length::Shrink);
        self.corner(count, label.into(), bubble.into(), content.into())
    }

    /// Öğenin köşesinde sayı yerine nokta; sayı sıfırken görünmez.
    /// A dot at the corner of an item instead of a number; it is not seen while the number is zero.
    pub fn dot_badge<'a, Message: Clone + 'a>(
        &self,
        count: u32,
        label: impl Into<String>,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let color = paint(self.colors().danger);
        let dot = container(space().width(10).height(10))
            .style(move |_| container::background(color).border(iced::border::rounded(5)));
        self.corner(count, label.into(), dot.into(), content.into())
    }

    fn corner<'a, Message: Clone + 'a>(
        &self,
        count: u32,
        label: String,
        bubble: Element<'a, Message>,
        content: Element<'a, Message>,
    ) -> Element<'a, Message> {
        fn place(below: Size, above: Node, rtl: bool) -> Node {
            let size = above.size();
            let out = size.width * 0.25;
            let x = if rtl {
                -out
            } else {
                below.width - size.width + out
            };
            above.move_to(Point::new(x, size.height * -0.25))
        }
        // Sayı sıfırlanınca da ağacın biçimi aynı kalır; öğe odağını korur.
        // The shape of the tree stays the same when the number becomes zero too; the item keeps its
        // focus.
        let above: Element<'a, Message> = if count == 0 {
            space().into()
        } else {
            Part::new(Role::Status, label, bubble).into()
        };
        Over::new(content, above, |_| Size::INFINITE, place, self.rtl()).into()
    }

    /// Gösterilecek kayıt olmayınca görünen açıklama: ne olmadığı, ne yapılabileceği ve düğmesi.
    /// The explanation shown when there is nothing to show: what is missing, what can be done and
    /// its button.
    pub fn empty<'a, Message: 'a>(
        &self,
        icon: Option<Icon>,
        title: &str,
        text: &str,
        action: Option<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let muted = self.colors().muted;
        let mut lines = Vec::new();
        lines.extend(icon.map(|icon| self.sized_icon(icon, paint(muted), 32.0)));
        lines.push(self.strong_text(title.to_owned()).size(16).into());
        if !text.is_empty() {
            lines.push(self.passage(text, muted, size::TEXT));
        }
        lines.extend(action);
        let content = iced::widget::Column::with_children(lines)
            .spacing(size::GAP)
            .align_x(iced::Alignment::Center);
        container(content)
            .padding([size::GAP * 4.0, size::GAP * 2.0])
            .center_x(Length::Fill)
            .into()
    }
}
