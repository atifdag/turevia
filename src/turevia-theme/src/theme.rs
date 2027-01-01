//! Tema, renklerin görevleri ve okunurluk denetimi.\
//! The theme, the roles of colors and the readability check.

use std::fmt;

use crate::Color;

/// Web'de sayfanın üstünde duran cam çubuğun örtücülüğü. Bu değerde yazı, arkadaki görüntü ne
/// olursa olsun okunur. Masaüstünde pencerenin camı [`Theme::glass_cover`] kadar örter.\
/// How much the glass bar that stays over the page covers on the web. At this value text can be
/// read whatever the picture behind is. On the desktop the glass of the window covers as much as
/// [`Theme::glass_cover`].
pub const GLASS_COVER: f32 = 0.8;

/// Koyu görünümde zemindeki küçük çizimlere katılan ana rengin payı.\
/// The share of the accent color mixed into the small drawings on the ground in the dark look.
const MOTIF_COVER: f32 = 0.16;

const TEXT: f64 = 4.5;
const CONTROL: f64 = 3.0;
/// Kaydırma çubuğunda ana rengin payı.\
/// The share of the accent color in the scroll bar.
const SCROLL_COVER: f32 = 0.8;
/// Menüdeki manzaranın örtücülüğü; açık ve koyu görünümde.\
/// How much the scene in the menu covers, in the light and dark looks.
pub const SCENE_COVER: [f32; 2] = [0.55, 0.38];
/// Üst çubuktaki ışığın örtücülüğü.\
/// How much the light in the top bar covers.
pub const BAR_GLOW: f32 = 0.2;
/// Boyalı üst çubukta düğmelerin arkasındaki beyazın payı.\
/// The share of white behind the buttons in a painted top bar.
pub const BAR_TINT: f32 = 0.1;

/// Sistemin vurgu rengini izleyen temada seçili satırın zeminindeki ana rengin payı.\
/// The share of the accent color in the ground of a chosen row, in a theme that follows the accent
/// color of the system.
pub(crate) const SELECTED_COVER: f32 = 0.1;
/// Büyük yazı, örneğin sayfanın başlığı.\
/// Large text, such as the page heading.
const LARGE: f64 = 3.0;

macro_rules! colors {
    ($($(#[doc = $about:literal])+ $name:ident,)*) => {
        /// Bir görünümün renkleri, görevlerine göre.\
        /// The colors of a look, by their roles.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct Colors {
            $($(#[doc = $about])+ pub $name: Color,)*
        }

        impl Colors {
            /// Görevlerin adları ve renkleri.\
            /// The names of the roles and their colors.
            #[must_use]
            pub const fn named(&self) -> [(&'static str, Color); Self::COUNT] {
                [$((stringify!($name), self.$name),)*]
            }

            /// Her görevi ayrı renkte olan, yalnız görevleri ayırt etmeye yarayan renkler.\
            /// Colors in which every role has a different color, only for telling the roles apart.
            pub(crate) fn distinct() -> Self {
                let mut count = 0;
                let mut next = || {
                    count += 1;
                    Color { red: count, ..Color::BLACK }
                };
                Self { $($name: next(),)* }
            }

            const COUNT: usize = [$(stringify!($name),)*].len();
        }
    };
}

colors! {
    /// Pencerenin ve sayfanın zemini.\
    /// The ground of the window and the page.
    background,
    /// Kart, panel ve açılan pencere.\
    /// Card, panel and a window that opens.
    surface,
    /// Yazı kutusu.\
    /// Text box.
    field,
    /// Seçili satır.\
    /// Selected row.
    selected,
    /// İnce ayırma çizgisi, kartın ve yazı kutusunun çerçevesi.\
    /// Thin dividing line, the border of a card and a text box.
    line,
    /// Ana yazı.\
    /// Main text.
    text,
    /// İkincil yazı.\
    /// Secondary text.
    muted,
    /// Onay kutusunun, seçeneğin ve çerçeveli düğmenin çizgisi.\
    /// The line of a checkbox, an option and a button with a border.
    control,
    /// Ana düğme, odak ve etkin denetim.\
    /// The main button, the focus and an active control.
    accent,
    /// Vurgu üstündeki yazı.\
    /// Text on the accent.
    on_accent,
    /// Olumlu sonuç.\
    /// Successful result.
    success,
    /// Uyarı.\
    /// Warning.
    warning,
    /// Bilgi.\
    /// Information.
    info,
    /// Hata ve silme.\
    /// Error and deletion.
    danger,
    /// Silme düğmesinin yazısı.\
    /// The text of the delete button.
    on_danger,
}

/// Açık ve koyu hâliyle bir tema.\
/// A theme with its light and dark looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    /// Değişmeyen kısa adı; küçük harf, rakam ve tire içerir.\
    /// Its short name, which never changes; it has lowercase letters, digits and hyphens.
    pub id: &'static str,
    /// Ana renk kullanıcının işletim sisteminde seçtiği vurgu renginden mi gelir? Masaüstünde
    /// [`Theme::with_accent`] ile verilir, web'de tarayıcı bildirir.\
    /// Does the accent color come from the one the user chose in the operating system? On the
    /// desktop it is given with [`Theme::with_accent`]; on the web the browser tells it.
    pub follows_accent: bool,
    /// [`Theme::with_accent`] ile verilen sistem rengi. Rengi izlemeyen tema da onu hatırlar; tema
    /// menüsü, izleyen temaları o seçiliyken de doğru renkle gösterir.\
    /// The system color given with [`Theme::with_accent`]. A theme that does not follow it remembers
    /// it too, so the theme menu shows the ones that do in the right color while it is chosen.
    pub accent: Option<Color>,
    /// Yazı tipi ailesinin adı; yoksa sistemin yazı tipi kullanılır.\
    /// The name of the font family; if there is none, the system font is used.
    pub font: Option<&'static str>,
    /// Açık görünümün renkleri.\
    /// The colors of the light look.
    pub light: Colors,
    /// Koyu görünümün renkleri.\
    /// The colors of the dark look.
    pub dark: Colors,
    /// Zemine seyrek ve soluk serpilen küçük çizimlerin yolları, 24 birimlik karede ve SVG'nin `d`
    /// yazımıyla. Boşsa zemin düzdür.\
    /// The paths of the small drawings scattered sparsely and faintly on the ground, on a 24-unit
    /// square and written like the `d` of SVG. If it is empty the ground is plain.
    pub motifs: &'static [&'static str],
    /// Gezinme menüsünün altında duran manzara, SVG metni. Yoksa menünün zemini düzdür.\
    /// The scene at the bottom of the navigation menu, as SVG text. If there is none, the ground of
    /// the menu is plain.
    pub scene: Option<&'static str>,
    /// Uygulamanın üst çubuğu. Yoksa çubuk pencerenin zemininde durur, yazısı ana yazı
    /// rengindedir.\
    /// The top bar of the app. If there is none, the bar stands on the ground of the window and its
    /// text has the main text color.
    pub bar: Option<Bar>,
}

/// Uygulama, giriş ve tanıtım sayfalarının üst çubuğu. Yazısı iki görünümde de beyazdır.\
/// The top bar of the app, sign-in and welcome pages. Its text is white in both looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bar {
    /// Açık görünümün renkleri.\
    /// The colors of the light look.
    pub light: BarColors,
    /// Koyu görünümün renkleri.\
    /// The colors of the dark look.
    pub dark: BarColors,
    /// Uygulamanın adının yanındaki hafif ışık.\
    /// The faint light beside the name of the app.
    pub glow: Color,
    /// Geniş ekranda adın yanında duran çizim, SVG metni. Yoksa çubuk düzdür.\
    /// The drawing beside the name on a wide screen, as SVG text. If there is none, the bar is plain.
    pub picture: Option<&'static str>,
}

/// Çubukta soldan sağa birbirine geçen renkler.\
/// The colors that turn into each other along the bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarColors {
    /// Baştaki renk.\
    /// The color at the start.
    pub start: Color,
    /// Ortadaki renk.\
    /// The color in the middle.
    pub middle: Color,
    /// Sondaki renk.\
    /// The color at the end.
    pub end: Color,
}

impl Bar {
    /// Çubuktaki renklerin yerleri: 0 çubuğun başı, 1 sonu. Hafif ışık adın yanına düşer.\
    /// The places of the colors in the bar: 0 is the start of the bar, 1 the end. The faint light
    /// falls beside the name.
    #[must_use]
    pub fn stops(&self, dark: bool) -> [(f32, Color); 4] {
        let own = if dark { self.dark } else { self.light };
        let lit = own.start.mix(own.middle, 0.5).mix(self.glow, BAR_GLOW);
        [
            (0.0, own.start),
            (0.28, lit),
            (0.58, own.middle),
            (1.0, own.end),
        ]
    }
}

impl Theme {
    /// Üst çubuğun yazı rengi: boyalı çubukta beyaz, boyasız çubukta ana yazı rengi.\
    /// The text color of the top bar: white on a painted bar, the main text color on one without
    /// paint.
    #[must_use]
    pub const fn bar_ink(&self, dark: bool) -> Color {
        if self.bar.is_some() {
            Color::WHITE
        } else {
            self.colors(dark).text
        }
    }

    /// Üst çubukta düğmelerin arkasına serilen yazı renginin payı. Boyasız çubukta yarıya iner;
    /// yoksa açık zeminde koyu bir leke gibi durur.\
    /// The share of the text color laid behind the buttons in the top bar. It is halved on a bar
    /// without paint; otherwise it looks like a dark stain on a light ground.
    #[must_use]
    pub const fn bar_tint(&self) -> f32 {
        if self.bar.is_some() {
            BAR_TINT
        } else {
            BAR_TINT / 2.0
        }
    }

    /// Üst çubuktaki renkler ve yerleri. Boyasız çubuk sayfanın zemini rengindedir.\
    /// The colors in the top bar and their places. A bar without paint has the color of the page
    /// ground.
    #[must_use]
    pub fn bar_stops(&self, dark: bool) -> [(f32, Color); 4] {
        let ground = self.colors(dark).background;
        let plain = [0.0, 0.28, 0.58, 1.0].map(|at| (at, ground));
        self.bar.map_or(plain, |bar| bar.stops(dark))
    }

    /// Başlıkların rengi: boyalı temada ana renk, sade temada ana yazı rengi.\
    /// The color of the headings: the accent color in a painted theme, the main text color in a
    /// plain one.
    #[must_use]
    pub const fn heading(&self, dark: bool) -> Color {
        let colors = self.colors(dark);
        if self.bar.is_some() {
            colors.accent
        } else {
            colors.text
        }
    }

    /// Gezinme panelinin zemini: boyalı temada ana renge çalar, sade temada düzdür.\
    /// The ground of the navigation pane: close to the accent color in a painted theme, flat in a
    /// plain one.
    #[must_use]
    pub fn navigation(&self, dark: bool) -> Color {
        let colors = self.colors(dark);
        if self.bar.is_some() {
            colors.surface.mix(colors.accent, 0.04)
        } else {
            colors.surface
        }
    }

    /// Ana rengi kullanıcının sistemde seçtiği vurgu renginden alır. Renk olduğu gibi okunmuyorsa
    /// açık görünümde koyulaştırılır, koyu görünümde açılır. Vurgu rengini izlemeyen temanın
    /// renkleri değişmez, verileni yalnız hatırlar.\
    /// Takes the accent color from the one the user chose in the system. If the color cannot be
    /// read as it is, it is made darker in the light look and lighter in the dark one. The
    /// colors of a theme that does not follow the system do not change, it only remembers the one
    /// given.
    ///
    /// ```
    /// use turevia_theme::{Color, Theme};
    ///
    /// let own = Theme::PLAIN.with_accent(Some(Color::hex("#FFB900")));
    /// assert!(own.check().is_ok());
    /// ```
    #[must_use]
    pub fn with_accent(mut self, accent: Option<Color>) -> Self {
        let Some(accent) = accent else {
            return self;
        };
        self.accent = Some(accent);
        if !self.follows_accent {
            return self;
        }
        for (dark, end) in [(false, Color::BLACK), (true, Color::WHITE)] {
            let colors = if dark {
                &mut self.dark
            } else {
                &mut self.light
            };
            let reads = |one: &Color| {
                let selected = colors.surface.mix(*one, SELECTED_COVER);
                let grounds = [colors.background, colors.surface, colors.field, selected];
                let seen = |ground: Color| one.contrast(ground) >= TEXT;
                grounds.into_iter().all(seen) && one.contrast(colors.on_accent) >= TEXT
            };
            let mut tried = (0_u8..=100).map(|step| accent.mix(end, f32::from(step) / 100.0));
            if let Some(found) = tried.find(reads) {
                colors.accent = found;
                colors.selected = colors.surface.mix(found, SELECTED_COVER);
            }
        }
        self
    }

    /// Masaüstünde pencere zeminindeki camın örtücülüğü: ana yazının, camın arkasındaki görüntü
    /// simsiyah da bembeyaz da olsa okunduğu en düşük değer. Temanın kendi renklerinden bulunur;
    /// uygulamanın yazdığı tema da kendi değerini alır. Yüzde adımlarıyla, opaktan saydama doğru
    /// aranır; yazı zemininde zaten okunmuyorsa cam arkasını göstermez.\
    /// How much the glass on the window ground covers on the desktop: the lowest value at which the
    /// main text can be read whether the picture behind the glass is pure black or pure white. It
    /// is found from the theme's own colors; a theme written by the app gets its own value too. It
    /// is searched in steps of one percent, from solid toward clear; if the text cannot be read on
    /// its ground anyway, the glass does not show what is behind it.
    #[must_use]
    pub fn glass_cover(&self, dark: bool) -> f32 {
        let colors = self.colors(dark);
        let reads = |percent: &u8| {
            let ground = |behind: Color| behind.mix(colors.background, f32::from(*percent) / 100.0);
            let behind = [Color::BLACK, Color::WHITE];
            (behind.into_iter()).all(|one| colors.text.contrast(ground(one)) >= TEXT)
        };
        let lowest = (0..100).rev().take_while(reads).last();
        f32::from(lowest.unwrap_or(100)) / 100.0
    }

    /// Kaydırma çubuğunun rengi: ana renge çalan zemin.\
    /// The color of the scroll bar: a ground close to the accent color.
    #[must_use]
    pub fn scroll(&self, dark: bool) -> Color {
        let colors = self.colors(dark);
        colors.background.mix(colors.accent, SCROLL_COVER)
    }

    /// Zemindeki çizimlerin rengi: açıkta kartın zemini, koyuda ana renge çalan zemin.\
    /// The color of the drawings on the ground: the ground of a card when light, a ground close to
    /// the accent color when dark.
    #[must_use]
    pub fn motif(&self, dark: bool) -> Color {
        let colors = self.colors(dark);
        if dark {
            colors.background.mix(colors.accent, MOTIF_COVER)
        } else {
            colors.surface
        }
    }

    /// Fotoğrafın üstündeki yazı okunsun diye konan sınır: açık görünümde fotoğrafın hiçbir noktası
    /// bu griden koyu, koyu görünümde açık olmaz. Ana renk fotoğrafın üstünde yalnız büyük başlıkta
    /// kullanılır.\
    /// The limit set so that text over a photo can be read: when light no point of the photo is
    /// darker than this gray, when dark none is lighter. Over a photo the accent color is used only
    /// for a large heading.
    #[must_use]
    pub fn picture_limit(&self, dark: bool) -> Color {
        let c = self.colors(dark);
        let reads = |gray: &Color| {
            let texts = [(c.text, TEXT), (c.muted, TEXT), (c.accent, LARGE)];
            let mut texts = texts.into_iter();
            texts.all(|(text, needed)| text.contrast(*gray) >= needed)
        };
        let mut grays = (0..=u8::MAX).map(Color::gray);
        if dark {
            grays.rfind(reads).unwrap_or(Color::BLACK)
        } else {
            grays.find(reads).unwrap_or(Color::WHITE)
        }
    }

    /// Görünümün renkleri.\
    /// The colors of the look.
    #[must_use]
    pub const fn colors(&self, dark: bool) -> &Colors {
        if dark { &self.dark } else { &self.light }
    }

    /// Bütün yazıların ve çerçevelerin okunur olduğunu denetler.\
    /// Checks that all texts and borders are readable.
    ///
    /// # Errors
    ///
    /// Zemininden yeterince ayrılmayan her renk için bir kayıt döner.\
    /// Returns one record for every color that does not stand out enough from its ground.
    pub fn check(&self) -> Result<(), Vec<Unreadable>> {
        let mut found = Vec::new();
        for dark in [false, true] {
            let c = self.colors(dark);
            let grounds = [
                ("background", c.background),
                ("surface", c.surface),
                ("field", c.field),
                ("selected", c.selected),
            ];
            let texts = [
                ("text", c.text),
                ("muted", c.muted),
                ("accent", c.accent),
                ("success", c.success),
                ("warning", c.warning),
                ("info", c.info),
                ("danger", c.danger),
            ];
            let mut pairs = Vec::new();
            for text in texts {
                pairs.extend(grounds.map(|ground| (text, ground, TEXT)));
            }
            for ground in &grounds[..3] {
                pairs.push((("control", c.control), *ground, CONTROL));
            }
            pairs.push((("on_accent", c.on_accent), ("accent", c.accent), TEXT));
            pairs.push((("on_danger", c.on_danger), ("danger", c.danger), TEXT));
            for behind in [("black", Color::BLACK), ("white", Color::WHITE)] {
                let glass = behind.1.mix(c.background, GLASS_COVER);
                pairs.push((("text", c.text), (behind.0, glass), TEXT));
            }

            // Işık çubuğun başına, düğmelerin açık zemini ortasına ve sonuna düşer.
            // The light falls on the start of the bar, the light ground of the buttons on its middle
            // and end.
            if let Some(own) = self.bar {
                let bar = if dark { own.dark } else { own.light };
                for ground in [
                    ("bar.start", bar.start.mix(own.glow, BAR_GLOW)),
                    ("bar.middle", bar.middle.mix(Color::WHITE, BAR_TINT)),
                    ("bar.end", bar.end.mix(Color::WHITE, BAR_TINT)),
                ] {
                    pairs.push((("white", Color::WHITE), ground, TEXT));
                }
            }

            // Zemindeki çizimlerin üstüne sayfanın yazıları gelir.
            // The texts of the page come over the drawings on the ground.
            if !self.motifs.is_empty() {
                let ground = ("motifs", self.motif(dark));
                pairs.extend(texts[..3].iter().map(|&text| (text, ground, TEXT)));
            }

            for ((color, value), (on, ground), needed) in pairs {
                let contrast = value.contrast(ground);
                if contrast < needed {
                    found.push(Unreadable {
                        theme: self.id,
                        dark,
                        color,
                        on,
                        contrast,
                        needed,
                    });
                }
            }
        }
        if found.is_empty() { Ok(()) } else { Err(found) }
    }
}

/// Zemininden yeterince ayrılmayan renk.\
/// A color that does not stand out enough from its ground.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Unreadable {
    /// Temanın kısa adı.\
    /// The short name of the theme.
    pub theme: &'static str,
    /// Koyu görünümde mi?\
    /// Is it in the dark look?
    pub dark: bool,
    /// Rengin görevi.\
    /// The role of the color.
    pub color: &'static str,
    /// Zeminin görevi. `black` ve `white`, camın arkasındaki görüntüdür.\
    /// The role of the ground. `black` and `white` are the picture behind the glass.
    pub on: &'static str,
    /// Ölçülen karşıtlık.\
    /// The contrast that was measured.
    pub contrast: f64,
    /// Gereken karşıtlık.\
    /// The contrast that is needed.
    pub needed: f64,
}

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let look = if self.dark { "koyu" } else { "açık" };
        write!(
            f,
            "{} teması, {look} görünüm: {} rengi {} üstünde okunmuyor; karşıtlık {:.2}, en az {} olmalı",
            self.theme, self.color, self.on, self.contrast, self.needed
        )
    }
}

impl std::error::Error for Unreadable {}

/// Kullanıcının açık veya koyu seçimi.\
/// The user's choice of light or dark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Look {
    /// İşletim sisteminin seçimi.\
    /// The operating system's choice.
    #[default]
    System,
    /// Hep açık.\
    /// Always light.
    Light,
    /// Hep koyu.\
    /// Always dark.
    Dark,
}

impl Look {
    /// Bütün seçenekler, ekrandaki sırayla.\
    /// All options, in their order on the screen.
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    /// Saklanacak kısa ad.\
    /// The short name to store.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// Saklanan addan seçimi bulur.\
    /// Finds the choice from the stored name.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|look| look.id() == id)
    }

    /// Koyu mu çizilecek? Sistemin seçimi bilinmiyorsa açık çizilir.\
    /// Is it drawn dark? If the system's choice is not known, it is drawn light.
    #[must_use]
    pub fn is_dark(self, system: Option<bool>) -> bool {
        match self {
            Self::System => system.unwrap_or(false),
            Self::Light => false,
            Self::Dark => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hazır temalarda okunmayan yazı olmamalı. Her temanın açık ve koyu görünümü denetlenir ve
    /// kusur çıkmaması beklenir.
    /// The ready themes must have no unreadable text. The light and dark look of every theme is
    /// checked and no fault is expected.
    #[test]
    fn every_ready_theme_is_readable() {
        for theme in Theme::ALL {
            assert_eq!(theme.check(), Ok(()), "{}", theme.id);
        }
    }

    /// Geliştirici kendi temasında hangi rengin okunmadığını bilmeli; yoksa deneyerek arar. Bir
    /// renk zeminiyle aynı yapılır, dönen kayıtta temanın, rengin ve zeminin adına bakılır.
    /// A developer must know which color of their theme cannot be read; otherwise they search by
    /// trial. A color is made the same as its ground, and the names of the theme, color and ground
    /// are checked in the record.
    #[test]
    fn an_unreadable_theme_names_the_color_and_its_ground() {
        let mut own = Theme::SPRING;
        own.id = "own";
        own.dark.muted = own.dark.surface;
        let found = own.check().unwrap_err();
        assert!(found.iter().all(|one| one.dark && one.color == "muted"));
        assert!(found.iter().any(|one| one.on == "surface"));
        assert!(
            found[0]
                .to_string()
                .starts_with("own teması, koyu görünüm: muted")
        );
    }

    /// Kullanıcı sistemde her rengi seçebilir; hiçbiri yazıyı okunmaz kılmamalı ve öteki temalara
    /// dokunmamalı. Çok açık, çok koyu ve gri vurgu renkleri verilir, tema denetlenir.
    /// The user can choose any color in the system; none may make the text unreadable or touch the
    /// other themes. Very light, very dark and gray accent colors are given and the theme is checked.
    #[test]
    fn any_system_accent_stays_readable() {
        for accent in [
            "#FFFF00", "#FFFFFF", "#000000", "#7F7F7F", "#FF4343", "#0078D4",
        ] {
            let accent = Some(Color::hex(accent));
            assert_eq!(Theme::PLAIN.with_accent(accent).check(), Ok(()));
            let spring = Theme {
                accent,
                ..Theme::SPRING
            };
            assert_eq!(Theme::SPRING.with_accent(accent), spring);
        }
        assert_eq!(Theme::PLAIN.with_accent(None), Theme::PLAIN);
    }

    /// Üst çubuğun yazısı beyazdır; açık renk verilen çubukta uygulamanın adı ve araçları kaybolur.
    /// Çubuğun ortası açık bir renk yapılır ve denetimin onu bildirdiğine bakılır.
    /// The text of the top bar is white; on a bar given a light color the name of the app and its
    /// tools are lost. The middle of the bar is made a light color and the check is seen to report it.
    #[test]
    fn a_light_top_bar_is_reported() {
        let mut own = Theme::WINTER;
        own.bar.as_mut().expect("çubuk").light.middle = Color::hex("#9CC4DD");
        let found = own.check().unwrap_err();
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].on, found[0].dark), ("bar.middle", false));
    }

    /// Fotoğrafın üstündeki yazı, altına hangi nokta gelirse gelsin okunmalı; yoksa fotoğraf değişince
    /// sayfanın başlığı kaybolur. Fotoğraf boydan boya örtülürse de görünmez. Her hazır temanın
    /// sınırında karşıtlık ölçülür ve fotoğrafın açık ile koyu yerlerinin ayrılabildiğine bakılır.
    /// Text over the photo must be readable whatever point comes under it; otherwise the page heading
    /// is lost when the photo changes. If the photo were covered all over it would not be seen either.
    /// The contrast is measured at the limit of every ready theme, and the light and dark points of the
    /// photo are seen to stay apart.
    #[test]
    fn text_over_any_photo_can_be_read() {
        for theme in Theme::ALL {
            for dark in [false, true] {
                let c = theme.colors(dark);
                let limit = theme.picture_limit(dark);
                for (text, needed) in [(c.text, 4.5), (c.muted, 4.5), (c.accent, 3.0)] {
                    assert!(text.contrast(limit) >= needed, "{} {limit}", theme.id);
                }
                let left = if dark {
                    limit.contrast(Color::BLACK)
                } else {
                    Color::WHITE.contrast(limit)
                };
                assert!(left > 1.15, "{} {dark} {limit}", theme.id);
            }
        }
    }

    /// Sistemin seçimi okunamayınca ekran belirsiz kalmamalı. Bilinmeyen, koyu ve elle seçilmiş
    /// görünümler denenir, kısa adlardan geri okunur.
    /// The screen must not be left undecided when the system choice cannot be read. Unknown, dark
    /// and hand-picked looks are tried and read back from their short names.
    #[test]
    fn an_unknown_system_choice_is_drawn_light() {
        assert!(!Look::System.is_dark(None));
        assert!(Look::System.is_dark(Some(true)));
        assert!(Look::Dark.is_dark(Some(false)));
        assert_eq!(Look::from_id("dark"), Some(Look::Dark));
        assert_eq!(Look::from_id("blue"), None);
    }

    /// Cam, temanın izin verdiği kadar saydam olmalı: daha saydamı yazıyı okunmaz kılar, daha
    /// örtücüsü camı gizler. Uygulamanın kendi teması da kendi değerini almalı. Her hazır temada ve
    /// renkleri değiştirilmiş bir temada, bulunan örtücülükte yazının simsiyah ve bembeyaz görüntü
    /// önünde okunduğuna, bir adım altında okunmadığına bakılır.
    /// The glass must be as clear as the theme allows: clearer makes the text unreadable, more
    /// covering hides the glass. The app's own theme must get its own value too. In every ready
    /// theme and in a theme with changed colors, the text is seen to be readable at the found cover
    /// in front of pure black and pure white, and not to be one step below it.
    #[test]
    fn glass_is_as_clear_as_the_text_allows() {
        let mut own = Theme::TUREVIA;
        own.id = "own";
        (own.light.text, own.light.background) = (Color::BLACK, Color::WHITE);
        for theme in Theme::ALL.into_iter().chain([own]) {
            for dark in [false, true] {
                let c = theme.colors(dark);
                let worst = |cover: f32| {
                    let behind = [Color::BLACK, Color::WHITE].into_iter();
                    let ratios = behind.map(|one| c.text.contrast(one.mix(c.background, cover)));
                    ratios.fold(f64::MAX, f64::min)
                };
                let cover = theme.glass_cover(dark);
                assert!(worst(cover) >= TEXT, "{} {dark} {cover}", theme.id);
                assert!(worst(cover - 0.01) < TEXT, "{} {dark} {cover}", theme.id);
            }
        }
        assert!(own.glass_cover(false) < Theme::TUREVIA.glass_cover(false));
    }

    /// Menünün yazıları manzaranın üstüne gelebilir; hiçbir temada okunmaz olmamalı. Her manzaranın
    /// bütün renkleri menünün zeminine karıştırılır, yazıyla ve çubuğun zeminle karşıtlığı ölçülür.
    /// The texts of the menu may come over the scene; they must be readable in every theme. All
    /// colors of each scene are mixed into the ground, and their contrast with the text and that of
    /// the scroll bar with the ground are measured.
    #[test]
    fn text_over_the_scene_can_be_read() {
        for theme in Theme::ALL {
            let scene = theme.scene.unwrap_or_default();
            for (dark, cover) in [false, true].into_iter().zip(SCENE_COVER) {
                let c = theme.colors(dark);
                assert!(theme.scroll(dark).contrast(c.background) >= CONTROL);
                for (at, _) in scene.match_indices('#') {
                    let color = Color::hex(&scene[at..at + 7]);
                    let ratio = c.text.contrast(c.background.mix(color, cover));
                    assert!(ratio >= TEXT, "{} {dark} {color}: {ratio}", theme.id);
                }
            }
        }
    }
}
