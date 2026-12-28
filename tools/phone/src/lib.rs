//! Telefon uygulamasının Rust bölümünü derler; Kotlin kodunu, temaları, yazıların adlarını ve yazı
//! tiplerini üretir.
//!
//! Uygulamanın Rust paketinde küçük bir program bunu çağırır, çünkü temaları ve çeviri dosyalarını
//! yalnız uygulama bilir:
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

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use turevia_locale::Texts;
use turevia_messages::Words;
use turevia_theme::{Theme, output};

/// Parçaların Kotlin paketi.
const PACKAGE: &str = "io.github.atifdag.turevia";

type Result<T = ()> = std::result::Result<T, String>;

/// Telefon uygulaması: Rust paketi, temaları ve yazıları.
pub struct Phone {
    package: String,
    themes: Vec<Theme>,
    /// Yazıların Kotlin dosyaları: paketi, adı ve içeriği.
    texts: Vec<(String, String, String)>,
}

impl Phone {
    /// `package` uygulamanın Rust paketinin adıdır. İlk tema, seçim yapılmamışsa kullanılır.
    #[must_use]
    pub fn new(package: &str, themes: &[Theme]) -> Self {
        let own = Self {
            package: package.to_owned(),
            themes: themes.to_vec(),
            texts: Vec::new(),
        };
        own.texts::<Words>(PACKAGE, "Words")
    }

    /// Çeviri dosyasındaki yazıları Kotlin'de `class` adıyla açar; her anahtar bir alan olur.
    #[must_use]
    pub fn texts<T: Texts>(mut self, package: &str, class: &str) -> Self {
        let named = T::ALL[0].1.named();
        let keys: Vec<&str> = named.into_iter().map(|(key, _)| key).collect();
        self.texts.push((
            package.to_owned(),
            class.to_owned(),
            text_class(package, class, &keys),
        ));
        self
    }

    /// Komutu çalıştırır: `android [arm64-v8a] [x86_64]`. İşlemci verilmezse ikisi de derlenir.
    pub fn run(self) -> ExitCode {
        let asked: Vec<String> = std::env::args().skip(1).collect();
        let done = match asked.split_first() {
            Some((system, abis)) if system == "android" => self.android(abis),
            _ => {
                eprintln!("Kullanım: android [arm64-v8a] [x86_64]");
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

    fn android(&self, abis: &[String]) -> Result<PathBuf> {
        for theme in &self.themes {
            theme.check().map_err(|found| {
                let lines: Vec<String> = found.iter().map(ToString::to_string).collect();
                lines.join("\n")
            })?;
        }
        let abis = android::abis(abis)?;
        let target = target_folder()?;
        let out = target.join("phone").join(&self.package).join("android");

        let kotlin = out.join("kotlin");
        self.bindings(&target, &kotlin)?;
        let theme = output::kotlin(&self.themes, PACKAGE);
        write(&source(&kotlin, PACKAGE, "Theme"), theme.as_bytes())?;
        for (package, class, text) in &self.texts {
            write(&source(&kotlin, package, class), text.as_bytes())?;
        }
        self.fonts(&out.join("assets").join("fonts"))?;
        for abi in abis {
            android::library(&self.package, abi, &target, &out.join("jniLibs"))?;
        }
        Ok(out)
    }

    /// Rust işlevlerinin Kotlin karşılıkları. Bilgisayar için derlenen kitaplıktan okunur.
    fn bindings(&self, target: &Path, out: &Path) -> Result {
        run(library(&self.package, target))?;
        let name = self.package.replace('-', "_");
        let (before, after) = (std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
        let text = |path: &Path| {
            let text = path.to_str().map(str::to_owned);
            text.ok_or_else(|| format!("klasörün adı okunamıyor: {}", path.display()))
        };
        let library = target.join("debug").join(format!("{before}{name}{after}"));
        uniffi::generate(uniffi::GenerateOptions {
            languages: vec![uniffi::TargetLanguage::Kotlin],
            source: text(&library)?.into(),
            out_dir: text(out)?.into(),
            ..Default::default()
        })
        .map_err(|error| format!("Kotlin kodu üretilemedi: {error:#}"))
    }

    /// Temaların hazır yazı tipleri. Uygulamanın kendi yazı tipini uygulama ekler.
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
            let name = match name.as_str() {
                "class" | "fun" | "interface" | "is" | "null" | "object" | "package" | "this"
                | "throw" | "typealias" | "typeof" | "val" | "var" | "when" => format!("`{name}`"),
                _ => name,
            };
            format!("    val {name}: String = texts.getValue(\"{key}\")\n")
        })
        .collect();
    format!(
        "// Bu dosya üretilir, elle değiştirilmez.\npackage {package}\n\n/** Çeviri dosyasındaki yazılar. */\nclass {class}(texts: Map<String, String>) {{\n{fields}}}\n"
    )
}

/// Paketin telefona giden kitaplığını derleyen komut.
fn library(package: &str, target: &Path) -> Command {
    let mut command = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    command
        .args(["rustc", "--quiet", "--lib", "--crate-type", "cdylib"])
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
fn target_folder() -> Result<PathBuf> {
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let folder = program.ancestors().nth(3).map(Path::to_owned);
    folder.ok_or_else(|| "Cargo'nun çıktı klasörü bulunamadı".to_owned())
}

/// Dosyayı yalnız içeriği değişmişse yazar; yoksa Gradle her seferinde baştan derler.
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

    #[test]
    fn a_text_key_becomes_a_kotlin_name() {
        let code = text_class("com.example", "ShopTexts", &["select_all", "when"]);
        assert!(code.contains("package com.example\n"));
        assert!(code.contains("val selectAll: String = texts.getValue(\"select_all\")"));
        assert!(code.contains("val `when`: String = texts.getValue(\"when\")"));
    }

    #[test]
    fn an_unknown_processor_is_refused_by_name() {
        let error = android::abis(&["mips".to_owned()]).unwrap_err();
        assert!(error.contains("mips") && error.contains("arm64-v8a"));
        assert_eq!(android::abis(&[]).unwrap().len(), 2);
    }
}
