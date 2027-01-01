use accesskit::Role;
use iced::widget::scrollable::{self, Direction, Scrollable, Scrollbar};
use iced::widget::{container, space};
use iced::{Border, Element, Length};
use turevia_theme::size;

use crate::part::Part;
use crate::ui::{Ui, paint};

/// Kaydırma çubuğunun eni ve kenara uzaklığı.\
/// The width of the scroll bar and its distance from the edge.
const THIN: f32 = 6.0;

fn thin() -> Scrollbar {
    Scrollbar::new().width(THIN).scroller_width(THIN).margin(2)
}

impl Ui {
    /// İlgili içeriği arkası görünmeyen bir zeminde toplar.\
    /// Gathers related content on a solid ground.
    pub fn card<'a, Message: 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let colors = *self.colors();
        container(content)
            .padding(size::GAP * 2.0)
            .width(Length::Fill)
            .style(move |_| {
                container::background(paint(colors.surface)).border(Border {
                    color: paint(colors.line),
                    width: 1.0,
                    radius: size::PANEL_RADIUS.into(),
                })
            })
            .into()
    }

    /// Bölümleri ayıran ince çizgi.\
    /// Thin line that separates sections.
    #[must_use]
    pub fn separator<'a, Message: 'a>(&self) -> Element<'a, Message> {
        let color = paint(self.colors().line);
        container(space().width(Length::Fill).height(1))
            .style(move |_| container::background(color))
            .into()
    }

    /// Pencerenin zemini. `glass` doğruysa arkası bulanık görünür; değeri [`crate::glass`] verir.
    /// Cam, temanın `glass_cover` değeri kadar örter: ana yazı her görüntünün önünde okunur.
    /// Zeminde duran öteki yazılar [`on_glass`](Self::on_glass) ile yazılır.\
    /// The ground of the window. If `glass` is true, what is behind looks blurred; [`crate::glass`]
    /// gives the value. The glass covers as much as the `glass_cover` of the theme: the main text is
    /// readable in front of any picture. The other texts that stand on the ground are written with
    /// [`on_glass`](Self::on_glass).
    pub fn ground<'a, Message: 'a>(
        &self,
        glass: bool,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let cover = if glass {
            self.theme.glass_cover(self.dark)
        } else {
            1.0
        };
        let color = paint(self.colors().background).scale_alpha(cover);
        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::background(color))
            .into()
    }

    /// Sığmayan içeriği kendi içinde kaydırır. `label` ekran okuyucuda okunur.\
    /// Scrolls content that does not fit inside itself. `label` is read by the screen reader.
    pub fn scroll<'a, Message: Clone + 'a>(
        &self,
        label: impl Into<String>,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let area = self.bare_scroll(content);
        Part::new(Role::ScrollView, label, area)
            .scrolls(self)
            .into()
    }

    /// Yalnız kaydırılan alan; odağı ve adı onu kullanan parça verir.\
    /// Only the area that scrolls; the part that uses it gives the focus and the name.
    pub(crate) fn bare_scroll<'a, Message: 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Scrollable<'a, Message> {
        self.scrolled(content, Direction::Vertical(thin()))
    }

    /// Yana kayan alan; çubuğu içeriğin altında kendi yerinde durur.\
    /// An area that scrolls sideways; its bar has its own place under the content.
    pub(crate) fn wide_scroll<'a, Message: 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Scrollable<'a, Message> {
        let area = self.scrolled(content, Direction::Horizontal(thin().spacing(0)));
        self.starting(area)
    }

    /// Her yöne kayan alan. Yatay çubuk içeriğin üstünde durur; içerik ona altında yer bırakır.\
    /// An area that scrolls in every direction. The sideways bar stands over the content; the
    /// content leaves room for it at its end.
    pub(crate) fn free_scroll<'a, Message: 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Scrollable<'a, Message> {
        let (vertical, horizontal) = (thin(), thin());
        let direction = Direction::Both {
            vertical,
            horizontal,
        };
        self.starting(self.scrolled(content, direction))
    }

    /// Her yöne kayan ve hep soldan başlayan alan; kod ve çıktı içindir.\
    /// An area that scrolls in every direction and always starts from the left; for code and
    /// output.
    pub(crate) fn code_scroll<'a, Message: 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Scrollable<'a, Message> {
        let (vertical, horizontal) = (thin(), thin());
        let direction = Direction::Both {
            vertical,
            horizontal,
        };
        self.scrolled(content, direction)
            .width(Length::Fill)
            .height(Length::Fill)
    }

    /// Kodun, konsolun ve günlüğün çerçevesi.\
    /// The frame of code, console and log.
    pub(crate) fn code_frame<'a, Message: 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
        height: f32,
    ) -> Element<'a, Message> {
        let colors = *self.colors();
        container(content)
            .padding(1)
            .width(Length::Fill)
            .height(height)
            .clip(true)
            .style(move |_| {
                container::background(paint(colors.surface)).border(Border {
                    color: paint(colors.line),
                    width: 1.0,
                    radius: size::CONTROL_RADIUS.into(),
                })
            })
            .into()
    }

    /// Yana kayan alan okuma yönünün başından açılır.\
    /// An area that scrolls sideways opens at the start of the reading direction.
    fn starting<'a, Message>(&self, area: Scrollable<'a, Message>) -> Scrollable<'a, Message> {
        if self.rtl() {
            area.anchor_right()
        } else {
            area
        }
    }

    fn scrolled<'a, Message: 'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
        direction: Direction,
    ) -> Scrollable<'a, Message> {
        let own = paint(self.theme.scroll(self.dark));
        let muted = paint(self.colors().muted);
        iced::widget::scrollable(content)
            .direction(direction)
            .style(move |theme, status| {
                let mut style = scrollable::default(theme, status);
                let held = !matches!(status, scrollable::Status::Active { .. });
                let color = if held { muted } else { own };
                for rail in [&mut style.vertical_rail, &mut style.horizontal_rail] {
                    rail.scroller.background = color.into();
                    rail.scroller.border.radius = (THIN / 2.0).into();
                    rail.background = None;
                }
                style
            })
    }
}
