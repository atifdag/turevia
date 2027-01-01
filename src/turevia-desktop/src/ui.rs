use iced::font::{Font, Weight};
use iced::widget::{Column, Container, Text, container, svg, text};
use iced::{Alignment, Element, Length, theme};
use turevia_locale::{Direction, Locale};
use turevia_theme::{Color, Colors, Icon, Theme, size};

use crate::frame::LINE;
use crate::row::Row;
use crate::system::system_locale;

/// Sistemin kendi yazı tipi. Linux'ta seçimi dağıtımın ayarları yapar.\
/// The system's own font. On Linux the settings of the distribution choose it.
const SYSTEM_FONT: Option<&str> = if cfg!(target_os = "windows") {
    Some("Segoe UI")
} else if cfg!(target_os = "macos") {
    Some(".SF NS")
} else {
    None
};

/// Bütün parçaların ortak görünümü: tema, koyu veya açık, dil ve hareket.\
/// The look shared by all parts: theme, dark or light, language and motion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ui {
    /// Tema.\
    /// Theme.
    pub theme: Theme,
    /// Koyu mu çizilecek?\
    /// Is it drawn dark?
    pub dark: bool,
    /// Dil; yerleşimin yönünü de belirler.\
    /// Language; it also decides the direction of the layout.
    pub locale: Locale,
    /// Sistemde hareket azaltılmışsa doğrudur.\
    /// True if motion is reduced in the system.
    pub still: bool,
}

impl Ui {
    /// Görünümü işletim sisteminin diliyle kurar; başka dil için `locale` alanı değiştirilir.\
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

    /// Seçili görünümün renkleri.\
    /// The colors of the chosen look.
    #[must_use]
    pub const fn colors(&self) -> &Colors {
        self.theme.colors(self.dark)
    }

    /// Başlıkların rengi.\
    /// The color of the headings.
    pub(crate) const fn heading(&self) -> Color {
        self.theme.heading(self.dark)
    }

    /// Pencerenin zeminini ve yazı rengini belirleyen Iced teması.\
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

    /// Camın üstünde duran yazıların görünümü: ikincil yazı ana yazının rengini alır. Camın
    /// örtücülüğü yalnız ana yazının okunmasını güvenceye alır; durum çubuğundakiler ve çerçevesiz
    /// bir sayfanın başlığı gibi doğrudan camda duranlar bu görünümle yazılır, düz zemindekiler
    /// değişmez. `glass` yanlışsa görünüm aynı kalır; değeri [`glass`](crate::glass) verir.\
    /// The look of the texts that stand on the glass: secondary text takes the color of the main
    /// text. The cover of the glass only makes sure that the main text can be read; what stands
    /// straight on the glass, such as the status bar and the heading of a page without the frame, is
    /// written with this look, and what is on a solid ground does not change. If `glass` is false the
    /// look stays the same; [`glass`](crate::glass) gives the value.
    ///
    /// ```
    /// use turevia_desktop::Ui;
    /// use turevia_theme::Theme;
    ///
    /// let ui = Ui::new(Theme::TUREVIA, false);
    /// assert_eq!(ui.on_glass(true).colors().muted, ui.colors().text);
    /// assert_eq!(ui.on_glass(false), ui);
    /// ```
    #[must_use]
    pub fn on_glass(mut self, glass: bool) -> Self {
        if glass {
            self.theme.light.muted = self.theme.light.text;
            self.theme.dark.muted = self.theme.dark.text;
        }
        self
    }

    /// Temanın yazı tipi; dosyasını uygulama yükler. Tema yazı tipi vermiyorsa sisteminkidir.\
    /// The font of the theme; the app loads its file. It is that of the system if the theme gives
    /// none.
    #[must_use]
    pub fn font(&self) -> Font {
        let own = self.theme.font.or(SYSTEM_FONT);
        own.map_or(Font::DEFAULT, Font::with_name)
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

    /// Öğeleri okuma yönünde yan yana dizer.\
    /// Lays the items side by side in the reading direction.
    #[must_use]
    pub fn row<'a, Message: 'a>(&self, items: Vec<Element<'a, Message>>) -> Row<'a, Message> {
        Row::new(items, self.rtl())
    }

    /// Öğeleri alt alta, okuma yönünün başına yaslayarak dizer.\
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

    /// Olağan yazı.\
    /// Normal text.
    #[must_use]
    pub fn text<'a>(&self, words: impl text::IntoFragment<'a>) -> Text<'a> {
        text(words)
            .size(size::TEXT)
            .font(self.font())
            .color(paint(self.colors().text))
    }

    /// İkincil yazı.\
    /// Secondary text.
    #[must_use]
    pub fn muted<'a>(&self, words: impl text::IntoFragment<'a>) -> Text<'a> {
        self.text(words).color(paint(self.colors().muted))
    }

    /// Bölüm başlığı.\
    /// Section heading.
    #[must_use]
    pub fn strong_text<'a>(&self, words: impl text::IntoFragment<'a>) -> Text<'a> {
        self.text(words).font(self.strong())
    }

    /// Sayfa başlığı.\
    /// Page title.
    #[must_use]
    pub fn title<'a>(&self, words: impl text::IntoFragment<'a>) -> Text<'a> {
        self.strong_text(words).size(size::TITLE)
    }

    /// Üstü çizili, soluk yazı. Çizgi ayrı çizilir: Iced onu Arapça yazıda başka yere koyar.\
    /// Muted text that is struck through. The line is drawn apart: Iced puts it elsewhere in Arabic
    /// text.
    pub(crate) fn crossed<'a, Message: 'a>(&self, words: &str) -> Element<'a, Message> {
        let color = paint(self.colors().muted);
        let line = container("").width(Length::Fill).height(1);
        let line = line.style(move |_| container::background(color));
        iced::widget::stack![
            self.muted(words.to_owned()),
            container(line).center_y(Length::Fill)
        ]
        .into()
    }

    /// Yazıyı verilen genişlikte, okuma yönünün başına yaslar.\
    /// Leans the text on the start of the reading direction within the given width.
    ///
    /// Yazının kendi hizası kullanılmaz: Iced, hizası verilen tek satırlık Arapça yazıyı iki kez
    /// kaydırıp alanın dışına çıkarır.\
    /// The text's own alignment is not used: Iced shifts a one-line Arabic text with an alignment
    /// twice and takes it out of the area.
    pub(crate) fn leaned<'a, Message: 'a>(
        &self,
        words: Text<'a>,
        width: impl Into<Length>,
    ) -> Container<'a, Message> {
        container(words).width(width).align_x(if self.rtl() {
            Alignment::End
        } else {
            Alignment::Start
        })
    }

    /// Birden çok satıra bölünebilen küçük yazı.\
    /// A small text that can break into several lines.
    pub(crate) fn flowing<'a, Message: 'a>(
        &self,
        text: &str,
        color: Color,
    ) -> Element<'a, Message> {
        self.passage(text, color, size::SMALL_TEXT)
    }

    /// Birden çok satıra bölünebilen, boyu verilen yazı.\
    /// A text of the given size that can break into several lines.
    pub(crate) fn passage<'a, Message: 'a>(
        &self,
        text: &str,
        color: Color,
        height: f32,
    ) -> Element<'a, Message> {
        let piece = |words: String| {
            self.text(words)
                .size(height)
                .line_height(text::LineHeight::Relative(LINE))
                .color(paint(color))
        };
        if !self.rtl() || !text.split_whitespace().any(is_latin) {
            return piece(text.to_owned()).into();
        }
        // Iced, Arapça satırda sığmayan Latin harfli sözü alt satıra geçirmez. Sözler tek tek
        // dizilir; yan yana duran Latin harfliler kendi yönünde kalsın diye birlikte durur.
        // Iced does not move a word in Latin letters that does not fit in an Arabic line to the
        // next one. The words are laid out one by one; neighbors in Latin letters stay together so
        // that they keep their own direction.
        let mut pieces: Vec<(bool, String)> = Vec::new();
        for word in text.split_whitespace() {
            let latin = is_latin(word);
            match pieces.last_mut() {
                Some((true, last)) if latin => {
                    last.push(' ');
                    last.push_str(word);
                }
                _ => pieces.push((latin, word.to_owned())),
            }
        }
        let pieces = pieces.into_iter().map(|(_, words)| piece(words).into());
        self.row(pieces.collect())
            .wrap()
            .spacing(height / 4.0)
            .into()
    }

    /// Simge. Ekran okuyucuda okunmaz; yanında yazı bulunur.\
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
        self.sized_icon(icon, color, size::ICON)
    }

    pub(crate) fn sized_icon<'a, Message: 'a>(
        &self,
        icon: Icon,
        color: iced::Color,
        side: f32,
    ) -> Element<'a, Message> {
        let mut drawing = icon.svg();
        if self.rtl() && icon.turns() {
            drawing = drawing.replacen("<path", "<path transform=\"matrix(-1 0 0 1 24 0)\"", 1);
        }
        svg(svg::Handle::from_memory(drawing.into_bytes()))
            .width(side)
            .height(side)
            // Iced rengin saydamlığını simgeye uygulamaz.
            // Iced does not apply the transparency of the color to the icon.
            .opacity(color.a)
            .style(move |_, _| svg::Style { color: Some(color) })
            .into()
    }
}

fn is_latin(word: &str) -> bool {
    word.chars().any(|letter| letter.is_ascii_alphabetic())
}

/// Rengin Iced karşılığı.\
/// The color as Iced knows it.
pub(crate) fn paint(color: Color) -> iced::Color {
    iced::Color::from_rgb8(color.red, color.green, color.blue)
}
