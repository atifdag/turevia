//! Temaların, ölçülerin ve simgelerin CSS, Kotlin ve Swift karşılıkları.
//!
//! Listedeki ilk tema, seçim yapılmamışsa kullanılan temadır.

use std::fmt::Write;

use crate::{ButtonKind, Color, Colors, GLASS_COVER, HOVER, Icon, Look, PRESS, Theme, size};

/// Web'in değişkenleri. Tema `data-theme`, görünüm `data-look` özelliğinden okunur.
///
/// Ölçüler `rem` ile yazılır; kullanıcı yazıyı büyütünce parçalar da büyür.
///
/// # Panics
///
/// Temanın kısa adında küçük harf, rakam ve tireden, yazı tipinin adında harf, rakam, boşluk ve
/// tireden başka karakter varsa durur.
#[must_use]
pub fn css(themes: &[Theme]) -> String {
    let mut out = String::from(
        ":root{color-scheme:light dark}\n[data-look=light]{color-scheme:light}\n[data-look=dark]{color-scheme:dark}\n:root{",
    );
    for (name, value) in size::ALL {
        let _ = write!(out, "--tv-{}:{}rem;", dashed(name), value / 16.0);
    }
    for (name, share) in [
        ("glass-cover", GLASS_COVER),
        ("hover", HOVER),
        ("press", PRESS),
    ] {
        let _ = write!(out, "--tv-{name}:{}%;", (share * 100.0).round());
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
        out.push_str("}\n");
    }
    out
}

/// Android'in Kotlin dosyası.
///
/// # Panics
///
/// Temanın kısa adında küçük harf, rakam ve tireden, yazı tipinin adında harf, rakam, boşluk ve
/// tireden başka karakter varsa durur.
#[must_use]
pub fn kotlin(themes: &[Theme], package: &str) -> String {
    let mut out = format!(
        "// Bu dosya üretilir, elle değiştirilmez.\npackage {package}\n\nimport androidx.compose.ui.graphics.Color\nimport androidx.compose.ui.unit.dp\n\ndata class TureviaColors(\n"
    );
    for (name, _) in Theme::TUREVIA.light.named() {
        let _ = writeln!(out, "    val {}: Color,", camel(name));
    }
    out.push_str(")\n\nenum class TureviaTheme(val id: String, val font: String?, val light: TureviaColors, val dark: TureviaColors) {\n");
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
        out.push_str("    ),\n");
    }
    out.push_str("}\n\nobject TureviaSize {\n");
    for (name, value) in size::ALL {
        let _ = writeln!(out, "    val {} = {value}.dp", camel(name));
    }
    let _ = writeln!(
        out,
        "}}\n\ninternal const val HOVER = {HOVER}f\ninternal const val PRESS = {PRESS}f\n\nenum class TureviaLook(val id: String) {{"
    );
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

/// iPhone'un Swift dosyası. Simgeler ayrıca SVG olarak yazılır.
///
/// # Panics
///
/// Temanın kısa adında küçük harf, rakam ve tireden, yazı tipinin adında harf, rakam, boşluk ve
/// tireden başka karakter varsa durur.
#[must_use]
pub fn swift(themes: &[Theme]) -> String {
    let mut out = String::from(
        "// Bu dosya üretilir, elle değiştirilmez.\nimport SwiftUI\n\npublic struct TureviaColors: Sendable {\n",
    );
    for (name, _) in Theme::TUREVIA.light.named() {
        let _ = writeln!(out, "    public let {}: Color", camel(name));
    }
    out.push_str("}\n\npublic enum TureviaThemeId: String, CaseIterable, Sendable {\n");
    for theme in themes {
        checked(theme);
        let _ = writeln!(out, "    case {} = \"{}\"", camel(theme.id), theme.id);
    }
    out.push_str("\n    public var font: String? {\n        switch self {\n");
    for theme in themes {
        let font = theme
            .font
            .map_or("nil".to_owned(), |font| format!("\"{font}\""));
        let _ = writeln!(out, "        case .{}: {font}", camel(theme.id));
    }
    out.push_str("        }\n    }\n");
    out.push_str(
        "\n    public func colors(dark: Bool) -> TureviaColors {\n        switch (self, dark) {\n",
    );
    for theme in themes {
        for dark in [false, true] {
            let _ = writeln!(out, "        case (.{}, {dark}):", camel(theme.id));
            let colors: Vec<String> = theme
                .colors(dark)
                .named()
                .iter()
                .map(|(name, Color { red, green, blue })| {
                    format!(
                        "                {}: Color(.sRGB, red: {red} / 255, green: {green} / 255, blue: {blue} / 255)",
                        camel(name)
                    )
                })
                .collect();
            let _ = writeln!(
                out,
                "            TureviaColors(\n{}\n            )",
                colors.join(",\n")
            );
        }
    }
    out.push_str("        }\n    }\n}\n\npublic enum TureviaSize {\n");
    for (name, value) in size::ALL {
        let _ = writeln!(
            out,
            "    public static let {}: CGFloat = {value}",
            camel(name)
        );
    }
    out.push_str("}\n\npublic enum TureviaIcon: String, CaseIterable, Sendable {\n");
    for icon in Icon::ALL {
        let _ = writeln!(out, "    case {} = \"{}\"", camel(icon.id()), icon.id());
    }
    let turning: Vec<String> = Icon::ALL
        .iter()
        .filter(|icon| icon.turns())
        .map(|icon| format!(".{}", camel(icon.id())))
        .collect();
    let _ = writeln!(
        out,
        "\n    public var turns: Bool {{ [{}].contains(self) }}\n}}",
        turning.join(", ")
    );
    out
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

/// Düğmenin yazısında, zemininde ve çerçevesinde kullanılan renklerin görevleri.
fn button_roles(kind: ButtonKind) -> [Option<&'static str>; 3] {
    let probe = Colors::distinct();
    let colors = kind.colors(&probe);
    [Some(colors.text), colors.ground, colors.border].map(|color| {
        let mut named = probe.named().into_iter();
        named
            .find(|(_, one)| Some(*one) == color)
            .map(|(name, _)| name)
    })
}

fn dashed(name: &str) -> String {
    name.replace('_', "-")
}

fn pascal(name: &str) -> String {
    name.split(['_', '-'])
        .map(|word| word[..1].to_ascii_uppercase() + &word[1..])
        .collect()
}

/// Alanın Kotlin ve Swift'teki adı: `on_accent`, `onAccent` olur.
#[doc(hidden)]
#[must_use]
pub fn camel(name: &str) -> String {
    let name = pascal(name);
    name[..1].to_ascii_lowercase() + &name[1..]
}

#[cfg(test)]
mod tests {
    use super::*;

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

        let swift = swift(&themes);
        assert!(swift.contains("case myShop = \"my-shop\""));
        assert!(
            swift.contains("onAccent: Color(.sRGB, red: 1 / 255, green: 2 / 255, blue: 3 / 255)")
        );
    }

    #[test]
    #[should_panic(expected = "temanın kısa adı")]
    fn a_theme_name_cannot_break_out_of_the_style() {
        let mut own = Theme::WINTER;
        own.id = "x\"]{}";
        let _ = css(&[own]);
    }
}
