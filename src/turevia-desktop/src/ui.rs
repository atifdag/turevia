use iced::font::{Font, Weight};
use iced::widget::{Column, Text, svg, text};
use iced::{Alignment, Element, Length, theme};
use turevia_locale::{Direction, Locale};
use turevia_theme::{Color, Colors, Icon, Theme, size};

use crate::row::Row;
use crate::system::system_locale;

/// Bütün parçaların ortak görünümü: tema, koyu veya açık, dil ve hareket.
/// The look shared by all parts: theme, dark or light, language and motion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ui {
    /// Tema.
    /// Theme.
    pub theme: Theme,
    /// Koyu mu çizilecek?
    /// Is it drawn dark?
    pub dark: bool,
    /// Dil; yerleşimin yönünü de belirler.
    /// Language; it also decides the direction of the layout.
    pub locale: Locale,
    /// Sistemde hareket azaltılmışsa doğrudur.
    /// True if motion is reduced in the system.
    pub still: bool,
}

impl Ui {
    /// Görünümü işletim sisteminin diliyle kurar; başka dil için `locale` alanı değiştirilir.
    /// Sets up the look with the operating system's language; for another language the `locale`
    /// field is changed.
    #[must_use]
    pub fn new(theme: Theme, dark: bool) -> Self {
        Self {
            theme,
            dark,
            locale: system_locale(),
            still: false,
        }
    }

    /// Seçili görünümün renkleri.
    /// The colors of the chosen look.
    #[must_use]
    pub const fn colors(&self) -> &Colors {
        self.theme.colors(self.dark)
    }

    /// Pencerenin zeminini ve yazı rengini belirleyen Iced teması.
    /// The Iced theme that decides the ground of the window and the text color.
    #[must_use]
    pub fn iced(&self) -> iced::Theme {
        let colors = self.colors();
        iced::Theme::custom(
            self.theme.id,
            theme::Palette {
                background: paint(colors.background),
                text: paint(colors.text),
                primary: paint(colors.accent),
                success: paint(colors.success),
                warning: paint(colors.warning),
                danger: paint(colors.danger),
            },
        )
    }

    /// Temanın yazı tipi. Dosyasını uygulama yükler.
    /// The font of the theme. The app loads its file.
    #[must_use]
    pub fn font(&self) -> Font {
        self.theme.font.map_or(Font::DEFAULT, Font::with_name)
    }

    pub(crate) fn strong(&self) -> Font {
        Font {
            weight: Weight::Semibold,
            ..self.font()
        }
    }

    pub(crate) fn rtl(&self) -> bool {
        self.locale.direction == Direction::RightToLeft
    }

    /// Öğeleri okuma yönünde yan yana dizer.
    /// Lays the items side by side in the reading direction.
    #[must_use]
    pub fn row<'a, Message: 'a>(&self, items: Vec<Element<'a, Message>>) -> Row<'a, Message> {
        Row::new(items, self.rtl())
    }

    /// Öğeleri alt alta, okuma yönünün başına yaslayarak dizer.
    /// Stacks the items, leaning them on the start of the reading direction.
    #[must_use]
    pub fn column<'a, Message: 'a>(&self, items: Vec<Element<'a, Message>>) -> Column<'a, Message> {
        let side = if self.rtl() {
            Alignment::End
        } else {
            Alignment::Start
        };
        Column::with_children(items)
            .spacing(size::GAP)
            .width(Length::Fill)
            .align_x(side)
    }

    /// Olağan yazı.
    /// Normal text.
    #[must_use]
    pub fn text<'a>(&self, words: impl text::IntoFragment<'a>) -> Text<'a> {
        text(words)
            .size(size::TEXT)
            .font(self.font())
            .color(paint(self.colors().text))
    }

    /// İkincil yazı.
    /// Secondary text.
    #[must_use]
    pub fn muted<'a>(&self, words: impl text::IntoFragment<'a>) -> Text<'a> {
        self.text(words).color(paint(self.colors().muted))
    }

    /// Bölüm başlığı.
    /// Section heading.
    #[must_use]
    pub fn strong_text<'a>(&self, words: impl text::IntoFragment<'a>) -> Text<'a> {
        self.text(words).font(self.strong())
    }

    /// Sayfa başlığı.
    /// Page title.
    #[must_use]
    pub fn title<'a>(&self, words: impl text::IntoFragment<'a>) -> Text<'a> {
        self.strong_text(words).size(size::TITLE)
    }

    /// Simge. Ekran okuyucuda okunmaz; yanında yazı bulunur.
    /// Icon. It is not read by the screen reader; there is a text next to it.
    #[must_use]
    pub fn icon<'a, Message: 'a>(&self, icon: Icon, color: Color) -> Element<'a, Message> {
        self.painted_icon(icon, paint(color))
    }

    pub(crate) fn painted_icon<'a, Message: 'a>(
        &self,
        icon: Icon,
        color: iced::Color,
    ) -> Element<'a, Message> {
        let mut drawing = icon.svg();
        if self.rtl() && icon.turns() {
            drawing = drawing.replacen("<path", "<path transform=\"matrix(-1 0 0 1 24 0)\"", 1);
        }
        svg(svg::Handle::from_memory(drawing.into_bytes()))
            .width(size::ICON)
            .height(size::ICON)
            .style(move |_, _| svg::Style { color: Some(color) })
            .into()
    }
}

/// Rengin Iced karşılığı.
/// The color as Iced knows it.
pub(crate) fn paint(color: Color) -> iced::Color {
    iced::Color::from_rgb8(color.red, color.green, color.blue)
}
