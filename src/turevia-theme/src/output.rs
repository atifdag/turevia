//! Temaların, ölçülerin ve simgelerin CSS, Kotlin ve Swift karşılıkları.\
//! The CSS, Kotlin and Swift versions of the themes, sizes and icons.
//!
//! Listedeki ilk tema, seçim yapılmamışsa kullanılan temadır.\
//! The first theme in the list is the one used when no choice was made.

use std::fmt::Write;

use crate::theme::SELECTED_COVER;
use crate::{
    BAR_GLOW, BAR_TINT, ButtonKind, Color, Colors, GLASS_COVER, HOVER, Icon, Look, PRESS,
    SCENE_COVER, SERIES, SeriesColor, Theme, Tone, size,
};

/// Web'in değişkenleri. Tema `data-theme`, görünüm `data-look` özelliğinden okunur.\
/// The variables of the web. The theme is read from the `data-theme` attribute, the look from
/// `data-look`.
///
/// Ölçüler `rem` ile yazılır; kullanıcı yazıyı büyütünce parçalar da büyür.\
/// Sizes are written in `rem`; when the user enlarges the text, the parts grow too.
///
/// # Panics
///
/// Temanın kısa adında küçük harf, rakam ve tireden, yazı tipinin adında harf, rakam, boşluk ve
/// tireden başka karakter varsa durur.\
/// Stops if the short name of the theme has a character other than lowercase letters, digits and
/// hyphens, or the font name one other than letters, digits, spaces and hyphens.
#[must_use]
pub fn css(themes: &[Theme]) -> String {
    let mut out = String::from(
        ":root{color-scheme:light dark}\n[data-look=light]{color-scheme:light}\n[data-look=dark]{color-scheme:dark}\n:root:has([data-look=light]){color-scheme:light}\n:root:has([data-look=dark]){color-scheme:dark}\n",
    );
    let [light, dark] = SCENE_COVER;
    let _ = write!(
        out,
        ":root,[data-look]{{--tv-scene-cover:var(--scene-alpha);--tv-picture:none;--tv-picture-dim:transparent;--tv-picture-lift:transparent}}\n:root{{--scene-alpha:{light}}}\n[data-look=dark]{{--scene-alpha:{dark}}}\n@media (prefers-color-scheme:dark){{[data-look=system]{{--scene-alpha:{dark}}}}}\n:root{{",
    );
    for (name, value) in size::ALL {
        let _ = write!(out, "--tv-{}:{}rem;", dashed(name), value / 16.0);
    }
    for (name, share) in [
        ("glass-cover", GLASS_COVER),
        ("hover", HOVER),
        ("press", PRESS),
        ("bar-light", BAR_GLOW),
    ] {
        let _ = write!(out, "--tv-{name}:{}%;", (share * 100.0).round());
    }
    for (index, SeriesColor { light, dark }) in SERIES.iter().enumerate() {
        let _ = write!(out, "--tv-series-{}:light-dark({light},{dark});", index + 1);
    }
    out.push_str("}\n");
    for (index, theme) in themes.iter().enumerate() {
        checked(theme);
        if index == 0 {
            out.push_str(":root,");
        }
        let font = theme
            .font
            .map_or("system-ui".to_owned(), |font| format!("\"{font}\""));
        let _ = write!(out, "[data-theme=\"{}\"]{{--tv-font:{font};", theme.id);
        for ((name, light), (_, dark)) in theme.light.named().iter().zip(theme.dark.named()) {
            let _ = write!(out, "--tv-{}:light-dark({light},{dark});", dashed(name));
        }
        let (light, dark) = (theme.motif(false), theme.motif(true));
        let _ = write!(out, "--tv-motif:light-dark({light},{dark});");
        let _ = write!(out, "--tv-motifs:{};", motifs(theme.motifs));
        let _ = write!(
            out,
            "--tv-bar-tint:{}%;",
            (theme.bar_tint() * 100.0).round()
        );
        let picture = |svg: Option<&str>| svg.map_or("none".to_owned(), drawing);
        let _ = write!(out, "--tv-scene:{};", picture(theme.scene));
        if let Some(bar) = theme.bar {
            let (light, dark) = (bar.light, bar.dark);
            for (name, light, dark) in [
                ("start", light.start, dark.start),
                ("middle", light.middle, dark.middle),
                ("end", light.end, dark.end),
            ] {
                let _ = write!(out, "--tv-bar-{name}:light-dark({light},{dark});");
            }
            let _ = write!(
                out,
                "--tv-bar-glow:{};--tv-bar-ink:#FFFFFF;--tv-bar-line:rgb(0 0 0/.14);--tv-bar-shade:rgb(0 0 0/.22);",
                bar.glow
            );
        } else {
            for name in ["start", "middle", "end", "glow"] {
                let _ = write!(out, "--tv-bar-{name}:var(--tv-background);");
            }
            out.push_str("--tv-bar-ink:var(--tv-text);--tv-bar-line:var(--tv-line);--tv-bar-shade:transparent;");
        }
        let _ = write!(
            out,
            "--tv-bar-picture:{};",
            picture(theme.bar.and_then(|bar| bar.picture))
        );
        for (name, light, dark) in [
            ("heading", theme.heading(false), theme.heading(true)),
            (
                "navigation",
                theme.navigation(false),
                theme.navigation(true),
            ),
        ] {
            let _ = write!(out, "--tv-{name}:light-dark({light},{dark});");
        }
        let (light, dark) = (theme.scroll(false), theme.scroll(true));
        let _ = write!(out, "--tv-scroll:light-dark({light},{dark});");
        out.push_str("}\n");
        // Sayfanın kendi çubuğu köktedir; temanın değişkenleri oraya ulaşmaz.
        // The bar of the page itself is on the root, where the variables of the theme do not reach.
        let (above, below) = (theme.light.background, theme.dark.background);
        let _ = writeln!(
            out,
            ":root:has([data-theme=\"{}\"]){{scrollbar-color:light-dark({light},{dark}) light-dark({above},{below})}}",
            theme.id,
        );
        if theme.follows_accent {
            let root = if index == 0 { ":root," } else { "" };
            let _ = writeln!(
                out,
                "@supports (color:oklch(from AccentColor l c h)){{{root}[data-theme=\"{}\"]{{--tv-accent:{SYSTEM_ACCENT};--tv-selected:color-mix(in srgb,var(--tv-surface),var(--tv-accent) {}%)}}}}",
                theme.id,
                (SELECTED_COVER * 100.0).round(),
            );
        }
    }
    out
}

/// Tarayıcının bildirdiği vurgu rengi; açık görünümde koyulaştırılır, koyu görünümde açılır.\
/// The accent color the browser tells; it is made darker in the light look, lighter in the dark one.
const SYSTEM_ACCENT: &str =
    "light-dark(oklch(from AccentColor .48 min(c,.17) h),oklch(from AccentColor .82 min(c,.13) h))";

/// Tema menüsündeki renk dairesinin stili: temanın ana rengi. Sistemin vurgu rengini izleyen temada
/// tarayıcının bildirdiği renktir; onu tanımayan tarayıcı temanın kendi rengini gösterir.\
/// The style of the color disc in the theme menu: the accent color of the theme. In a theme that
/// follows the accent color of the system it is the one the browser tells; a browser that does not
/// know it shows the theme's own.
///
/// ```
/// use turevia_theme::{Theme, output::swatch};
///
/// assert!(swatch(&Theme::PLAIN).contains("AccentColor"));
/// assert!(!swatch(&Theme::SPRING).contains("AccentColor"));
/// ```
#[must_use]
pub fn swatch(theme: &Theme) -> String {
    let (light, dark) = (theme.light.accent, theme.dark.accent);
    let mut style = format!("background:light-dark({light},{dark})");
    if theme.follows_accent {
        let _ = write!(style, ";background:{SYSTEM_ACCENT}");
    }
    style
}

/// Temanın sayfa zeminini kaplayan fotoğraf. `address` fotoğrafın sunulduğu adrestir; metin,
/// [`css`] metninden sonra yazılır.\
/// The photo that covers the page ground of the theme. `address` is where the photo is served; the
/// text is written after that of [`css`].
///
/// ```
/// use turevia_theme::{Theme, output::picture};
///
/// let css = picture(&Theme::SPRING, "/pictures/spring.webp");
/// assert!(css.contains("--tv-picture:url(\"/pictures/spring.webp\");"));
/// ```
///
/// # Panics
///
/// Adreste tırnak, ters bölü, `<` veya satır sonu varsa durur.\
/// Stops if the address has a quotation mark, a backslash, `<` or a line break.
#[must_use]
pub fn picture(theme: &Theme, address: &str) -> String {
    checked(theme);
    assert!(
        !address.contains(['"', '\\', '<', '\n', '\r']),
        "fotoğrafın adresi tırnak, ters bölü, < veya satır sonu içeremez"
    );
    let (lift, dim) = (theme.picture_limit(false), theme.picture_limit(true));
    format!(
        "[data-theme=\"{}\"]{{--tv-picture:url(\"{address}\");--tv-picture-lift:light-dark({lift},#000000);--tv-picture-dim:light-dark(#FFFFFF,{dim});--tv-motifs:{};}}\n",
        theme.id,
        motifs(&[]),
    )
}

/// Desenin bir karesindeki çizimler: yeri, boyu ve dönüşü. Kareler yan yana gelince dizi belli
/// olmasın diye düzensiz durur; kenara değmez.\
/// The drawings in one square of the pattern: place, size and turn. They are placed unevenly so that
/// no rows are seen when the squares repeat; they do not touch the edges.
const SCATTER: [(u16, u16, f32, i16); 9] = [
    (34, 40, 1.1, -14),
    (150, 26, 0.8, 22),
    (262, 58, 1.3, 9),
    (88, 128, 0.75, 38),
    (204, 142, 1.0, -28),
    (316, 170, 0.8, 16),
    (42, 226, 1.2, 12),
    (150, 268, 0.9, -20),
    (268, 292, 1.1, 30),
];

/// Desenin karesi, CSS'te maske olarak kullanılan SVG. Çizim yoksa boş maskedir.\
/// The square of the pattern, an SVG used as a mask in CSS. Without drawings it is an empty mask.
fn motifs(paths: &[&str]) -> String {
    if paths.is_empty() {
        return "linear-gradient(transparent,transparent)".to_owned();
    }
    let mut out = String::from(
        "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='350' height='330' fill-opacity='.4' stroke='%23000' stroke-width='1.5' stroke-linecap='round' stroke-linejoin='round'%3E",
    );
    for ((x, y, size, turn), path) in SCATTER.iter().zip(paths.iter().cycle()) {
        let _ = write!(
            out,
            "%3Cpath transform='translate({x} {y}) rotate({turn}) scale({size}) translate(-12 -12)' d='{path}'/%3E",
        );
    }
    out + "%3C/svg%3E\")"
}

/// SVG metninin CSS adresi.\
/// The CSS address of an SVG text.
fn drawing(svg: &str) -> String {
    let mut out = String::from("url(\"data:image/svg+xml,");
    for letter in svg.trim().chars() {
        match letter {
            '<' | '>' | '#' | '"' | '%' | '\\' | '\n' | '\r' => {
                let _ = write!(out, "%{:02X}", u32::from(letter));
            }
            _ => out.push(letter),
        }
    }
    out + "\")"
}

/// Android'in Kotlin dosyası.\
/// The Kotlin file for Android.
///
/// # Panics
///
/// Temanın kısa adında küçük harf, rakam ve tireden, yazı tipinin adında harf, rakam, boşluk ve
/// tireden başka karakter varsa durur.\
/// Stops if the short name of the theme has a character other than lowercase letters, digits and
/// hyphens, or the font name one other than letters, digits, spaces and hyphens.
#[must_use]
pub fn kotlin(themes: &[Theme], package: &str) -> String {
    let mut out = format!(
        "// Bu dosya üretilir, elle değiştirilmez.\n// This file is generated and is not edited by hand.\npackage {package}\n\nimport androidx.compose.ui.graphics.Color\nimport androidx.compose.ui.unit.dp\n\ndata class TureviaColors(\n"
    );
    for (name, _) in Theme::TUREVIA.light.named() {
        let _ = writeln!(out, "    val {}: Color,", camel(name));
    }
    out.push_str(")\n\nenum class TureviaTheme(\n    val id: String,\n    val font: String?,\n    val light: TureviaColors,\n    val dark: TureviaColors,\n    internal val lightBar: List<Pair<Float, Color>>,\n    internal val darkBar: List<Pair<Float, Color>>,\n    internal val paintsBar: Boolean,\n    internal val hasScene: Boolean,\n) {\n");
    for theme in themes {
        checked(theme);
        let font = theme
            .font
            .map_or("null".to_owned(), |font| format!("\"{font}\""));
        let _ = writeln!(
            out,
            "    {}(\n        \"{}\", {font},",
            pascal(theme.id),
            theme.id
        );
        for dark in [false, true] {
            out.push_str("        TureviaColors(\n");
            for (name, Color { red, green, blue }) in theme.colors(dark).named() {
                let _ = writeln!(
                    out,
                    "            {} = Color(0xFF{red:02X}{green:02X}{blue:02X}),",
                    camel(name)
                );
            }
            out.push_str("        ),\n");
        }
        for dark in [false, true] {
            let stops = stops(theme, dark, |at, tone| {
                format!("{at}f to Color(0xFF{tone})")
            });
            let _ = writeln!(out, "        listOf({stops}),");
        }
        let _ = writeln!(
            out,
            "        {},\n        {},\n    ),",
            theme.bar.is_some(),
            theme.scene.is_some()
        );
    }
    out.push_str("}\n\nobject TureviaSize {\n");
    for (name, value) in size::ALL {
        let _ = writeln!(out, "    val {} = {value}.dp", camel(name));
    }
    let _ = writeln!(
        out,
        "}}\n\ninternal const val HOVER = {HOVER}f\ninternal const val PRESS = {PRESS}f\ninternal const val BAR_TINT = {BAR_TINT}f\ninternal const val SCENE_LIGHT = {}f\ninternal const val SCENE_DARK = {}f",
        SCENE_COVER[0], SCENE_COVER[1]
    );
    for (name, dark) in [("seriesLight", false), ("seriesDark", true)] {
        let colors = series(dark, |tone| format!("Color(0xFF{tone})"));
        let _ = writeln!(out, "internal val {name} = listOf({colors})");
    }
    out.push_str("\nenum class TureviaLook(val id: String) {\n");
    for look in Look::ALL {
        let _ = writeln!(out, "    {}(\"{}\"),", pascal(look.id()), look.id());
    }
    out.push_str("}\n\nenum class TureviaButtonKind(\n    val id: String,\n    internal val text: (TureviaColors) -> Color,\n    internal val ground: ((TureviaColors) -> Color)?,\n    internal val border: ((TureviaColors) -> Color)?,\n) {\n");
    for kind in ButtonKind::ALL {
        let role = |name: Option<&str>| {
            name.map_or("null".to_owned(), |name| {
                format!("{{ it.{} }}", camel(name))
            })
        };
        let [text, ground, border] = button_roles(kind).map(role);
        let _ = writeln!(
            out,
            "    {}(\"{}\", {text}, {ground}, {border}),",
            pascal(kind.id()),
            kind.id()
        );
    }
    out.push_str("}\n\nenum class TureviaTone(\n    val id: String,\n    internal val color: (TureviaColors) -> Color,\n    internal val icon: TureviaIcon?,\n) {\n");
    for tone in Tone::ALL {
        let icon = tone.icon().map(|icon| pascal(icon.id()));
        let icon = icon.map_or("null".to_owned(), |icon| format!("TureviaIcon.{icon}"));
        let _ = writeln!(
            out,
            "    {}(\"{}\", {{ it.{} }}, {icon}),",
            pascal(tone.id()),
            tone.id(),
            camel(tone_role(tone))
        );
    }
    out.push_str(
        "}\n\nenum class TureviaIcon(val id: String, internal val path: String, internal val turns: Boolean) {\n",
    );
    for icon in Icon::ALL {
        let _ = writeln!(
            out,
            "    {}(\"{}\", \"{}\", {}),",
            pascal(icon.id()),
            icon.id(),
            icon.path(),
            icon.turns()
        );
    }
    let _ = writeln!(
        out,
        "    ;\n\n    companion object {{\n        internal const val STROKE = {}f\n    }}\n}}",
        Icon::STROKE
    );
    out
}

/// iPhone'un Swift dosyası. Simgelerin çizimi ayrıca SVG olarak yazılır.\
/// The Swift file for the iPhone. The drawings of the icons are written separately as SVG.
///
/// # Panics
///
/// Temanın kısa adında küçük harf, rakam ve tireden, yazı tipinin adında harf, rakam, boşluk ve
/// tireden başka karakter varsa durur.\
/// Stops if the short name of the theme has a character other than lowercase letters, digits and
/// hyphens, or the font name one other than letters, digits, spaces and hyphens.
#[must_use]
pub fn swift(themes: &[Theme]) -> String {
    let mut out = String::from(
        "// Bu dosya üretilir, elle değiştirilmez.\n// This file is generated and is not edited by hand.\nimport SwiftUI\n\npublic struct TureviaColors {\n",
    );
    for (name, _) in Theme::TUREVIA.light.named() {
        let _ = writeln!(out, "    public let {}: Color", camel(name));
    }
    out.push_str("}\n\nprivate func tone(_ value: UInt32) -> Color {\n    let part = { (shift: UInt32) in Double((value >> shift) & 0xFF) / 255 }\n    return Color(.sRGB, red: part(16), green: part(8), blue: part(0), opacity: 1)\n}\n\n");

    for theme in themes {
        checked(theme);
    }
    let cases = themes.iter().map(|theme| theme.id);
    swift_cases(&mut out, "TureviaTheme", cases);
    let fonts = themes.iter().map(|theme| {
        let font = theme.font.map(|font| format!("\"{font}\""));
        (theme.id, font.unwrap_or_else(|| "nil".to_owned()))
    });
    swift_switch(&mut out, "public var font: String?", fonts);
    for (name, dark) in [("light", false), ("dark", true)] {
        let colors = themes.iter().map(|theme| {
            let mut colors = String::from("TureviaColors(");
            for (index, (name, color)) in theme.colors(dark).named().into_iter().enumerate() {
                let Color { red, green, blue } = color;
                let _ = write!(
                    colors,
                    "{}\n            {}: tone(0x{red:02X}{green:02X}{blue:02X})",
                    if index == 0 { "" } else { "," },
                    camel(name)
                );
            }
            (theme.id, colors + ")")
        });
        swift_switch(
            &mut out,
            &format!("public var {name}: TureviaColors"),
            colors,
        );
    }

    for (name, dark) in [("lightBar", false), ("darkBar", true)] {
        let bars = themes.iter().map(|theme| {
            let write = |at, tone| format!(".init(color: tone(0x{tone}), location: {at})");
            (theme.id, format!("[{}]", stops(theme, dark, write)))
        });
        swift_switch(&mut out, &format!("var {name}: [Gradient.Stop]"), bars);
    }
    let scenes = themes.iter();
    let scenes = scenes.map(|theme| (theme.id, theme.scene.is_some().to_string()));
    swift_switch(&mut out, "var hasScene: Bool", scenes);
    let painted = themes.iter();
    let painted = painted.map(|theme| (theme.id, theme.bar.is_some().to_string()));
    swift_switch(&mut out, "var paintsBar: Bool", painted);
    out.push_str("}\n\npublic enum TureviaSize {\n");
    for (name, value) in size::ALL {
        let _ = writeln!(
            out,
            "    public static let {}: CGFloat = {value}",
            camel(name)
        );
    }
    let _ = writeln!(
        out,
        "}}\n\nlet pressShare: Double = {PRESS}\nlet barTint: Double = {BAR_TINT}\nlet sceneLight: Double = {}\nlet sceneDark: Double = {}",
        SCENE_COVER[0], SCENE_COVER[1]
    );
    for (name, dark) in [("seriesLight", false), ("seriesDark", true)] {
        let colors = series(dark, |tone| format!("tone(0x{tone})"));
        let _ = writeln!(out, "let {name}: [Color] = [{colors}]");
    }
    out.push('\n');

    let cases = Look::ALL.into_iter().map(Look::id);
    swift_cases(&mut out, "TureviaLook", cases);
    out.push_str("}\n\n");

    let kinds = ButtonKind::ALL;
    swift_cases(
        &mut out,
        "TureviaButtonKind",
        kinds.into_iter().map(ButtonKind::id),
    );
    for (place, name) in ["text", "ground", "border"].into_iter().enumerate() {
        let roles = kinds.into_iter().map(|kind| {
            let role = button_roles(kind)[place];
            let color = role.map(|role| format!("colors.{}", camel(role)));
            (kind.id(), color.unwrap_or_else(|| "nil".to_owned()))
        });
        let maybe = if name == "text" { "" } else { "?" };
        let start = format!("func {name}(_ colors: TureviaColors) -> Color{maybe}");
        swift_switch(&mut out, &start, roles);
    }
    out.push_str("}\n\n");

    swift_cases(&mut out, "TureviaTone", Tone::ALL.into_iter().map(Tone::id));
    let colors = Tone::ALL.map(|tone| (tone.id(), format!("colors.{}", camel(tone_role(tone)))));
    let start = "func color(_ colors: TureviaColors) -> Color";
    swift_switch(&mut out, start, colors.into_iter());
    let icons = Tone::ALL.map(|tone| {
        let icon = tone.icon().map(|icon| format!(".{}", camel(icon.id())));
        (tone.id(), icon.unwrap_or_else(|| "nil".to_owned()))
    });
    swift_switch(&mut out, "var icon: TureviaIcon?", icons.into_iter());
    out.push_str("}\n\n");

    swift_cases(
        &mut out,
        "TureviaIcon",
        Icon::ALL.iter().map(|icon| icon.id()),
    );
    let turning: Vec<String> = Icon::ALL
        .iter()
        .filter(|icon| icon.turns())
        .map(|icon| format!(".{}", camel(icon.id())))
        .collect();
    let _ = writeln!(
        out,
        "\n    var turns: Bool {{ [{}].contains(self) }}\n}}",
        turning.join(", ")
    );
    out
}

/// Üst çubuğun renkleri ve yerleri, araları virgüllü.\
/// The colors of the top bar and their places, separated by commas.
fn stops(theme: &Theme, dark: bool, write: impl Fn(f32, String) -> String) -> String {
    let stops = theme.bar_stops(dark).into_iter();
    let stop = |(at, Color { red, green, blue }): (f32, Color)| {
        write(at, format!("{red:02X}{green:02X}{blue:02X}"))
    };
    stops.map(stop).collect::<Vec<_>>().join(", ")
}

/// Grafik serilerinin renkleri, araları virgüllü.\
/// The colors of the chart series, separated by commas.
fn series(dark: bool, write: impl Fn(String) -> String) -> String {
    let color = |one: &SeriesColor| {
        let Color { red, green, blue } = if dark { one.dark } else { one.light };
        write(format!("{red:02X}{green:02X}{blue:02X}"))
    };
    SERIES.iter().map(color).collect::<Vec<_>>().join(", ")
}

/// Swift'te saklanan değeri kısa adı olan seçenekler. Türün sonunu çağıran kapatır.\
/// Options in Swift whose stored value is their short name. The caller closes the type.
fn swift_cases(out: &mut String, name: &str, ids: impl Iterator<Item = &'static str>) {
    let _ = writeln!(
        out,
        "public enum {name}: String, CaseIterable, Identifiable, Sendable {{"
    );
    for id in ids {
        let _ = writeln!(out, "    case {} = \"{id}\"", camel(id));
    }
    out.push_str("\n    public var id: String { rawValue }\n");
}

/// Swift'te her seçeneğin değerini veren özellik veya işlev.\
/// The Swift property or function that gives the value of each option.
fn swift_switch(
    out: &mut String,
    start: &str,
    values: impl Iterator<Item = (&'static str, String)>,
) {
    let _ = writeln!(out, "\n    {start} {{\n        switch self {{");
    for (id, value) in values {
        let _ = writeln!(out, "        case .{}: return {value}", camel(id));
    }
    out.push_str("        }\n    }\n");
}

fn checked(theme: &Theme) {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    assert!(
        theme.id.starts_with(|c: char| c.is_ascii_lowercase()) && theme.id.chars().all(plain),
        "temanın kısa adı küçük harfle başlar; küçük harf, rakam ve tire içerir: {:?}",
        theme.id
    );
    assert!(
        theme.font.is_none_or(|font| {
            font.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '-')
        }),
        "yazı tipinin adı yalnız harf, rakam, boşluk ve tire içerir: {:?}",
        theme.font
    );
}

/// Düğmenin yazısında, zemininde ve çerçevesinde kullanılan renklerin görevleri.\
/// The roles of the colors used in a button's text, ground and border.
fn button_roles(kind: ButtonKind) -> [Option<&'static str>; 3] {
    let probe = Colors::distinct();
    let colors = kind.colors(&probe);
    [Some(colors.text), colors.ground, colors.border].map(|color| role(&probe, color?))
}

/// Türün renginin görevi.\
/// The role of the color of the kind.
fn tone_role(tone: Tone) -> &'static str {
    let probe = Colors::distinct();
    role(&probe, tone.color(&probe)).expect("türün rengi temadan gelir")
}

/// Her rengi ayrı olan temada `color` renginin görevi.\
/// The role of `color` in a theme where every color is different.
fn role(probe: &Colors, color: Color) -> Option<&'static str> {
    let mut named = probe.named().into_iter();
    named.find(|(_, one)| *one == color).map(|(name, _)| name)
}

fn dashed(name: &str) -> String {
    name.replace('_', "-")
}

fn pascal(name: &str) -> String {
    name.split(['_', '-'])
        .map(|word| word[..1].to_ascii_uppercase() + &word[1..])
        .collect()
}

/// Alanın Kotlin ve Swift'teki adı: `on_accent`, `onAccent` olur.\
/// The name of the field in Kotlin and Swift: `on_accent` becomes `onAccent`.
#[doc(hidden)]
#[must_use]
pub fn camel(name: &str) -> String {
    let name = pascal(name);
    name[..1].to_ascii_lowercase() + &name[1..]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uygulamanın kendi teması dört platformda da aynı renklerle çıkmalı. Bir renk değiştirilip
    /// yeni ad verilir; CSS, Kotlin ve Swift metinlerinde o ad ve renk aranır.
    /// The own theme of an app must come out with the same colors on all platforms. A color is
    /// changed and a new name is given; that name and color are looked for in the CSS, Kotlin and
    /// Swift texts.
    #[test]
    fn an_added_theme_reaches_every_platform() {
        let mut own = Theme::WINTER;
        own.id = "my-shop";
        own.font = None;
        own.dark.on_accent = Color::hex("#010203");
        let themes = [Theme::TUREVIA, own];

        let css = css(&themes);
        let light = own.light.on_accent;
        assert!(css.contains(":root,[data-theme=\"turevia\"]{"));
        let own_rule = css.split("[data-theme=\"my-shop\"]{").nth(1).unwrap();
        assert!(own_rule.contains(&format!("--tv-on-accent:light-dark({light},#010203);")));

        let kotlin = kotlin(&themes, "com.example");
        assert!(kotlin.contains("    MyShop(\n        \"my-shop\", null,"));
        assert!(kotlin.contains("onAccent = Color(0xFF010203)"));
        assert!(kotlin.contains("    Primary(\"primary\", { it.onAccent }, { it.accent }, null),"));
        assert!(kotlin.contains("    Quiet(\"quiet\", { it.text }, null, null),"));

        assert!(
            kotlin.contains("    Danger(\"danger\", { it.danger }, TureviaIcon.Error),"),
            "hatanın rengi ve simgesi"
        );

        let swift = swift(&themes);
        assert!(swift.contains("case myShop = \"my-shop\""));
        assert!(swift.contains("case .myShop: return nil"));
        assert!(swift.contains("onAccent: tone(0x010203)"));
        assert!(swift.contains("case .primary: return colors.onAccent"));
        assert!(swift.contains("case .quiet: return nil"));
        assert!(swift.contains("case .danger: return .error"));
    }

    /// Hazır temadan türetilen tema kendi üst çubuğunu taşımalı, vermediği çizimi de ilk yazılan
    /// temadan almamalı; yoksa uygulamanın sayfasında başka temanın resmi görünür. Çubuğun rengi
    /// değiştirilir, çizimler kaldırılır ve temanın kendi satırına bakılır.
    /// A theme derived from a ready one must carry its own top bar, and must not take a drawing it
    /// does not give from the theme written first; otherwise the picture of another theme is seen on
    /// the page of the app. The color of the bar is changed, the drawings are removed and the own
    /// line of the theme is looked at.
    #[test]
    fn an_added_theme_has_its_own_bar_and_no_borrowed_drawing() {
        let mut own = Theme::SPRING;
        own.id = "shop";
        own.scene = None;
        let bar = own.bar.as_mut().expect("çubuk");
        bar.picture = None;
        bar.light.middle = Color::hex("#123456");
        let css = css(&[Theme::TUREVIA, own]);
        let line = css
            .lines()
            .find(|line| line.starts_with("[data-theme=\"shop\"]"))
            .unwrap();
        let dark = own.bar.expect("çubuk").dark.middle;
        assert!(line.contains(&format!("--tv-bar-middle:light-dark(#123456,{dark});")));
        assert!(line.contains("--tv-scene:none;") && line.contains("--tv-bar-picture:none;"));
    }

    /// Üst çubukta düğmelerin zemini boyasız temada daha açık olmalı; aynı oran sayfanın açık
    /// zemininde koyu gri görünür. Sade ile boyalı bir temanın satırlarındaki pay karşılaştırılır.
    /// The ground of the buttons in the top bar must be lighter in a theme without paint; the same
    /// share looks dark gray on the light ground of the page. The shares in the lines of the plain
    /// theme and of a painted one are compared.
    #[test]
    fn a_bar_without_paint_has_a_lighter_button_ground() {
        let css = css(&[Theme::PLAIN, Theme::TUREVIA]);
        let share = |id: &str| {
            let line = css
                .split(&format!("[data-theme=\"{id}\"]{{"))
                .nth(1)
                .unwrap();
            let share = line.split("--tv-bar-tint:").nth(1).unwrap();
            share.split_once('%').unwrap().0.parse::<u8>().unwrap()
        };
        assert_eq!((share("plain"), share("turevia")), (5, 10));
    }

    /// Temanın adı sayfanın stiline yazıldığından araya kural sokmamalı. Adına tırnak ve ayraç
    /// konan tema yazdırılır ve durması beklenir.
    /// The name of a theme is written into the style of the page, so it must not slip in a rule. A
    /// theme with quotes and brackets in its name is written and is expected to stop.
    #[test]
    #[should_panic(expected = "temanın kısa adı")]
    fn a_theme_name_cannot_break_out_of_the_style() {
        let mut own = Theme::WINTER;
        own.id = "x\"]{}";
        let _ = css(&[own]);
    }
}
