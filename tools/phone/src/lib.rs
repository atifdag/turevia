//! Telefon uygulamasının Rust bölümünü derler; Kotlin ve Swift kodunu, temaları, yazıların adlarını ve yazı
//! tiplerini üretir.
//! Builds the Rust part of the phone app; generates the Kotlin and Swift code, the themes, the
//! names of the texts and the fonts.
//!
//! Uygulamanın Rust paketinde küçük bir program bunu çağırır, çünkü temaları ve çeviri dosyalarını
//! yalnız uygulama bilir:
//! A small program in the app's Rust package calls this, because only the app knows its themes and
//! translation files:
//!
//! ```no_run
//! use turevia_phone::Phone;
//! use turevia_theme::Theme;
//!
//! fn main() -> std::process::ExitCode {
//!     Phone::new("my-app-mobile", &Theme::ALL).run()
//! }
//! ```

mod android;
mod ios;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use turevia_locale::Texts;
use turevia_messages::Words;
use turevia_theme::{Theme, output};

/// Parçaların Kotlin paketi.
/// The Kotlin package of the parts.
const PACKAGE: &str = "io.github.atifdag.turevia";

type Result<T = ()> = std::result::Result<T, String>;

/// Telefon uygulaması: Rust paketi, temaları ve yazıları.
/// The phone app: its Rust package, themes and texts.
pub struct Phone {
    package: String,
    themes: Vec<Theme>,
    texts: Vec<TextClass>,
}

/// Çeviri dosyasındaki yazıların Kotlin ve Swift'teki karşılığı.
/// The texts of a translation file as Kotlin and Swift see them.
struct TextClass {
    /// Kotlin paketi.
    /// Kotlin package.
    package: String,
    class: String,
    keys: Vec<&'static str>,
}

impl Phone {
    /// `package` uygulamanın Rust paketinin adıdır. İlk tema, seçim yapılmamışsa kullanılır.
    /// `package` is the name of the app's Rust package. The first theme is used when no choice was
    /// made.
    #[must_use]
    pub fn new(package: &str, themes: &[Theme]) -> Self {
        let own = Self {
            package: package.to_owned(),
            themes: themes.to_vec(),
            texts: Vec::new(),
        };
        own.texts::<Words>(PACKAGE, "Words")
    }

    /// Çeviri dosyasındaki yazıları Kotlin'de ve Swift'te `class` adıyla açar; her anahtar bir
    /// alan olur. `package` Kotlin paketidir.
    /// Opens the texts of a translation file in Kotlin and Swift under the name `class`; every key
    /// becomes a field. `package` is the Kotlin package.
    #[must_use]
    pub fn texts<T: Texts>(mut self, package: &str, class: &str) -> Self {
        let named = T::ALL[0].1.named();
        self.texts.push(TextClass {
            package: package.to_owned(),
            class: class.to_owned(),
            keys: named.into_iter().map(|(key, _)| key).collect(),
        });
        self
    }

    /// Komutu çalıştırır: `android [arm64-v8a] [x86_64]` veya `ios`. Android'de işlemci
    /// verilmezse ikisi de derlenir.
    /// Runs the command: `android [arm64-v8a] [x86_64]` or `ios`. If no processor is given for
    /// Android, both are built.
    pub fn run(self) -> ExitCode {
        let asked: Vec<String> = std::env::args().skip(1).collect();
        let done = match asked.split_first() {
            Some((system, abis)) if system == "android" => self.android(abis),
            Some((system, [])) if system == "ios" => ios::package(&self),
            _ => {
                eprintln!("Kullanım: android [arm64-v8a] [x86_64] | ios");
                return ExitCode::from(2);
            }
        };
        match done {
            Ok(folder) => {
                println!("{}", folder.display());
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        }
    }

    /// Yazısı okunmayan tema telefona gitmez.
    /// A theme whose text cannot be read does not go to the phone.
    fn check(&self) -> Result {
        for theme in &self.themes {
            theme.check().map_err(|found| {
                let lines: Vec<String> = found.iter().map(ToString::to_string).collect();
                lines.join("\n")
            })?;
        }
        Ok(())
    }

    fn android(&self, abis: &[String]) -> Result<PathBuf> {
        self.check()?;
        let abis = android::abis(abis)?;
        let target = target_folder()?;
        let out = target.join("phone").join(&self.package).join("android");

        let kotlin = out.join("kotlin");
        self.bindings(uniffi::TargetLanguage::Kotlin, &target, &kotlin)?;
        let theme = output::kotlin(&self.themes, PACKAGE);
        write(&source(&kotlin, PACKAGE, "Theme"), theme.as_bytes())?;
        for text in &self.texts {
            let code = text_class(&text.package, &text.class, &text.keys);
            write(
                &source(&kotlin, &text.package, &text.class),
                code.as_bytes(),
            )?;
        }
        self.fonts(&out.join("assets").join("fonts"))?;
        self.scenes(&out.join("assets").join("scenes"))?;
        for abi in abis {
            android::library(&self.package, abi, &target, &out.join("jniLibs"))?;
        }
        Ok(out)
    }

    /// Rust işlevlerinin Kotlin veya Swift karşılıkları. Bilgisayar için derlenen kitaplıktan okunur.
    /// The Kotlin or Swift versions of the Rust functions. They are read from the library built for
    /// the computer.
    fn bindings(&self, language: uniffi::TargetLanguage, target: &Path, out: &Path) -> Result {
        run(library(&self.package, "cdylib", target))?;
        let name = self.package.replace('-', "_");
        let (before, after) = (std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
        let text = |path: &Path| {
            let text = path.to_str().map(str::to_owned);
            text.ok_or_else(|| format!("klasörün adı okunamıyor: {}", path.display()))
        };
        let library = target.join("debug").join(format!("{before}{name}{after}"));
        uniffi::generate(uniffi::GenerateOptions {
            languages: vec![language],
            source: text(&library)?.into(),
            out_dir: text(out)?.into(),
            ..Default::default()
        })
        .map_err(|error| format!("telefonun kodu üretilemedi: {error:#}"))
    }

    /// Menünün altında duran manzaralar, telefonun okuduğu resim biçiminde.
    /// The scenes at the bottom of the menu, in the picture format that phones read.
    fn scenes(&self, folder: &Path) -> Result {
        // Swift paketi, içi boş olsa da klasörü bekler.
        // The Swift package expects the folder even if it is empty.
        std::fs::create_dir_all(folder)
            .map_err(|error| format!("{} açılamadı: {error}", folder.display()))?;
        for theme in &self.themes {
            let Some(scene) = theme.scene else { continue };
            let picture = picture(scene).map_err(|error| format!("{}: {error}", theme.id))?;
            write(&folder.join(format!("{}.png", theme.id)), &picture)?;
        }
        Ok(())
    }

    /// Temaların hazır yazı tipleri. Uygulamanın kendi yazı tipini uygulama ekler.
    /// The ready fonts of the themes. The app adds its own font itself.
    fn fonts(&self, folder: &Path) -> Result {
        for family in turevia_fonts::ALL {
            if self.themes.iter().any(|one| one.font == Some(family.name)) {
                let name = family.name.replace(' ', "");
                for (end, content) in [
                    ("Regular.ttf", family.regular),
                    ("SemiBold.ttf", family.semibold),
                    ("LICENSE.txt", family.license.as_bytes()),
                ] {
                    write(&folder.join(format!("{name}-{end}")), content)?;
                }
            }
        }
        Ok(())
    }
}

/// Çizimi, en keskin telefon ekranına yetecek boyda resme çevirir.
/// Turns the drawing into a picture large enough for the sharpest phone screen.
fn picture(svg: &str) -> Result<Vec<u8>> {
    const SCALE: f32 = 3.0;
    let tree = resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default())
        .map_err(|error| format!("çizim okunamadı: {error}"))?;
    let size = tree.size().to_int_size().scale_by(SCALE);
    let size = size.ok_or("çizimin boyu yok")?;
    let mut picture = resvg::tiny_skia::Pixmap::new(size.width(), size.height())
        .ok_or("çizimin boyu telefona sığmıyor")?;
    let scale = resvg::tiny_skia::Transform::from_scale(SCALE, SCALE);
    resvg::render(&tree, scale, &mut picture.as_mut());
    let failed = |error| format!("resim yazılamadı: {error}");
    picture.encode_png().map_err(failed)
}

fn source(folder: &Path, package: &str, name: &str) -> PathBuf {
    let folder = folder.join(package.replace('.', "/"));
    folder.join(format!("{name}.kt"))
}

fn text_class(package: &str, class: &str, keys: &[&str]) -> String {
    let fields: String = keys
        .iter()
        .map(|key| {
            let name = output::camel(key);
            // Kotlin'in ayırdığı sözcükler ters tırnakla ad olur.
            // Words reserved by Kotlin become names with backquotes.
            let name = match name.as_str() {
                "class" | "fun" | "interface" | "is" | "null" | "object" | "package" | "this"
                | "throw" | "typealias" | "typeof" | "val" | "var" | "when" => format!("`{name}`"),
                _ => name,
            };
            format!("    val {name}: String = texts.getValue(\"{key}\")\n")
        })
        .collect();
    format!(
        "// Bu dosya üretilir, elle değiştirilmez.\n// This file is generated and is not edited by hand.\npackage {package}\n\n/**\n * Çeviri dosyasındaki yazılar.\n * Texts of the translation file.\n */\nclass {class}(texts: Map<String, String>) {{\n{fields}}}\n"
    )
}

/// Yazıların Swift karşılığı.
/// The texts as Swift sees them.
fn text_class_swift(class: &str, keys: &[&str]) -> String {
    let (mut fields, mut values) = (String::new(), String::new());
    for key in keys {
        let name = output::camel(key);
        // Swift'in ayırdığı sözcükler ters tırnakla ad olur.
        // Words reserved by Swift become names with backquotes.
        let name = match name.as_str() {
            "any" | "case" | "catch" | "class" | "default" | "defer" | "deinit" | "extension"
            | "fallthrough" | "func" | "guard" | "import" | "init" | "inout" | "internal"
            | "is" | "nil" | "operator" | "protocol" | "public" | "repeat" | "rethrows"
            | "subscript" | "switch" | "throw" | "throws" | "typealias" | "var" => {
                format!("`{name}`")
            }
            _ => name,
        };
        let _ = writeln!(fields, "    public let {name}: String");
        let _ = writeln!(values, "        {name} = texts[\"{key}\"]!");
    }
    format!(
        "// Bu dosya üretilir, elle değiştirilmez.\n// This file is generated and is not edited by hand.\n\n/// Çeviri dosyasındaki yazılar.\n/// Texts of the translation file.\npublic struct {class}: Sendable {{\n{fields}\n    public init(_ texts: [String: String]) {{\n{values}    }}\n}}\n"
    )
}

/// Paketin telefona giden kitaplığını derleyen komut.
/// The command that builds the package's library that goes to the phone.
fn library(package: &str, kind: &str, target: &Path) -> Command {
    let mut command = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    command
        .args(["rustc", "--quiet", "--lib", "--crate-type", kind])
        .args(["--package", package, "--target-dir"])
        .arg(target);
    command
}

fn run(mut command: Command) -> Result {
    let status = command
        .status()
        .map_err(|error| format!("{command:?} çalışmadı: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{command:?} başarısız: {status}"))
    }
}

/// Cargo'nun çıktı klasörü. Çalışan program onun `debug/examples` klasöründedir.
/// Cargo's output folder. The running program is in its `debug/examples` folder.
fn target_folder() -> Result<PathBuf> {
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let folder = program.ancestors().nth(3).map(Path::to_owned);
    folder.ok_or_else(|| "Cargo'nun çıktı klasörü bulunamadı".to_owned())
}

/// Dosyayı yalnız içeriği değişmişse yazar; yoksa Gradle her seferinde baştan derler.
/// Writes the file only if its content has changed; otherwise Gradle would rebuild from scratch
/// every time.
fn write(path: &Path, content: &[u8]) -> Result {
    if std::fs::read(path).is_ok_and(|old| old == content) {
        return Ok(());
    }
    path.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(path, content))
        .map_err(|error| format!("{} yazılamadı: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: çeviri anahtarının Kotlin ve Swift adına çevrilmesi. Niçin: dilin ayırdığı bir sözcük
    /// ad olursa üretilen kod derlenmez. Nasıl: iki sözcüklü ve ayrılmış sözcük olan anahtarlar iki
    /// dilde yazdırılır.
    /// What: a translation key becomes a name in Kotlin and Swift. Why: if a word reserved by the
    /// language becomes a name, the generated code does not compile. How: a key of two words and a
    /// key that is a reserved word are written in both languages.
    #[test]
    fn a_text_key_becomes_a_kotlin_and_swift_name() {
        let code = text_class("com.example", "ShopTexts", &["select_all", "when"]);
        assert!(code.contains("package com.example\n"));
        assert!(code.contains("val selectAll: String = texts.getValue(\"select_all\")"));
        assert!(code.contains("val `when`: String = texts.getValue(\"when\")"));

        let code = text_class_swift("ShopTexts", &["select_all", "default"]);
        assert!(code.contains("public struct ShopTexts: Sendable {"));
        assert!(code.contains("selectAll = texts[\"select_all\"]!"));
        assert!(code.contains("public let `default`: String"));
    }

    /// Neyi: bilinmeyen işlemci adının geri çevrilmesi. Niçin: derleme dakikalar sonra anlaşılmaz
    /// bir hatayla durmamalıdır. Nasıl: olmayan bir ad verilir ve hatada hem adın hem geçerli
    /// adların yazdığına bakılır.
    /// What: an unknown processor name is refused. Why: the build must not stop minutes later with
    /// an error that nobody understands. How: a name that does not exist is given; the error must
    /// hold that name and the valid ones.
    #[test]
    fn an_unknown_processor_is_refused_by_name() {
        let error = android::abis(&["mips".to_owned()]).unwrap_err();
        assert!(error.contains("mips") && error.contains("arm64-v8a"));
        assert_eq!(android::abis(&[]).unwrap().len(), 2);
    }
}
