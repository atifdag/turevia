//! Denetimlerin tek kaynağı. Her bilgisayarda aynı denetimler çalışır.
//! The single source of the checks. The same checks run on every computer.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::demo::iphone;
use crate::needs::targets;
use crate::process::{Outcome, cargo, command, package, read, root, run, tool};
use crate::rules;

const WASM: &str = "wasm32-unknown-unknown";

/// Örnek uygulamanın derlenmiş sayfalarının klasörü.
/// The folder of the built pages of the example app.
const PAGES: &str = "src/target/gallery";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    Licenses,
    Comments,
    Lint,
    Test,
    Features,
    Web,
    Android,
    Ios,
}

impl Check {
    /// Telefon gerektirmeyenler, kısa sürenden uzun sürene.
    /// The ones that need no phone, from the shortest to the longest.
    pub const WITHOUT_PHONE: [Self; 6] = [
        Self::Licenses,
        Self::Comments,
        Self::Lint,
        Self::Test,
        Self::Features,
        Self::Web,
    ];

    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "licenses" => Self::Licenses,
            "comments" => Self::Comments,
            "lint" => Self::Lint,
            "test" => Self::Test,
            "features" => Self::Features,
            "web" => Self::Web,
            "android" => Self::Android,
            "ios" => Self::Ios,
            _ => return None,
        })
    }

    pub fn run(self) -> Outcome {
        match self {
            Self::Licenses => licenses(),
            Self::Comments => rules::comments(),
            Self::Lint => lint(),
            Self::Test => test(),
            Self::Features => features(),
            Self::Web => web(),
            Self::Android => android(),
            Self::Ios => ios(),
        }
    }
}

fn text(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{} okunamadı: {error}", path.display()))
}

/// Klasördeki dosya ve klasörler, ada göre sıralı.
/// The files and folders in a folder, sorted by name.
fn entries(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let problem = |error| format!("{} okunamadı: {error}", folder.display());
    let entries = fs::read_dir(folder).map_err(problem)?;
    let mut entries: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    entries.sort();
    Ok(entries)
}

fn licenses() -> Outcome {
    println!("> lisans metinleri");
    for package in entries(&root().join("src"))? {
        if !package.join("Cargo.toml").is_file() {
            continue;
        }
        for file in ["LICENSE-MIT", "LICENSE-APACHE"] {
            if text(&package.join(file))? != text(&root().join(file))? {
                return Err(format!(
                    "{} depodakiyle aynı değil",
                    package.join(file).display()
                ));
            }
        }
    }
    for font in entries(&root().join("src/turevia-fonts/fonts"))? {
        let name = font.to_string_lossy();
        if let Some(family) = name.strip_suffix("-Regular.ttf")
            && text(Path::new(&format!("{family}-LICENSE.txt")))?.is_empty()
        {
            return Err(format!("{name} lisans metni yok"));
        }
    }
    Ok(())
}

fn lint() -> Outcome {
    run(command("cargo")
        .current_dir(root().join("src"))
        .args(["fmt", "--all", "--", "--check"]))?;
    let strict = ["--", "-D", "warnings"];
    let all = "clippy --workspace --exclude gallery-web --exclude records-web --all-targets --all-features";
    run(cargo(all).args(strict))?;
    let doc =
        "doc --workspace --exclude gallery-web --exclude records-web --all-features --no-deps";
    run(cargo(doc).env("RUSTDOCFLAGS", "-D warnings"))
}

fn test() -> Outcome {
    rules::book()?;
    run(&mut cargo(
        "test --workspace --exclude gallery-web --exclude records-web --all-features",
    ))
}

fn features() -> Outcome {
    let alone = "check -p turevia --no-default-features";
    run(&mut cargo(alone))?;
    for feature in [
        "locale",
        "validation",
        "form",
        "messages",
        "theme",
        "data",
        "export",
        "screens",
        "shell",
        "desktop",
        "gpu",
    ] {
        run(cargo(alone).args(["--features", feature]))?;
    }
    let missing = targets(&[WASM]);
    if !missing.is_empty() {
        return Err(format!("Eksik: {}", missing.join(", ")));
    }
    let rules = "check -p turevia --features form,messages,theme --target";
    run(cargo(rules).arg(WASM))?;
    // Ayarların ekranda çalışan bölümü veritabanı olmadan derlenir.
    // The part of the settings that works on the screen builds without the database.
    run(cargo("check -p turevia-settings --target").arg(WASM))?;
    for mode in ["leptos/csr", "leptos/hydrate,export"] {
        run(cargo("check -p turevia-web --features").args([mode, "--target", WASM]))?;
    }

    let tree = "tree -p turevia --no-default-features --features form,messages,theme \
                -e normal --prefix none";
    let foreign = foreign(&read(&mut cargo(tree))?);
    if foreign.is_empty() {
        return Ok(());
    }
    Err(format!(
        "Kural ve görünüm paketleri başka üreticinin paketini kullanamaz:\n{foreign}"
    ))
}

/// `cargo tree` çıktısında Turevia'ya ait olmayan paketler.
/// The packages in the `cargo tree` output that do not belong to Turevia.
fn foreign(tree: &str) -> String {
    let packages = tree.lines().filter(|line| {
        let name = line.split(' ').next().unwrap_or_default();
        !name.is_empty() && name != "turevia" && !name.starts_with("turevia-")
    });
    packages.collect::<Vec<_>>().join("\n")
}

/// Örnek uygulamanın iki sayfasını derler ve gerçek tarayıcıda sınar.
/// Builds the two pages of the example app and tests them in a real browser.
fn web() -> Outcome {
    let (trunk, node, modules) = (tool("trunk")?, tool("node")?, modules()?);
    let playwright = modules.join("playwright/cli.js");
    let pages = root().join(PAGES);
    for mode in ["csr", "hydrate"] {
        let lint = "clippy -p gallery-web --features";
        run(cargo(lint).args([mode, "--target", WASM, "--", "-D", "warnings"]))?;
        run(command(&trunk)
            .args(["--skip-version-check", "--config"])
            .args(["src/examples/gallery/web/Trunk.toml", "build", "--features"])
            .args([mode, "--dist"])
            .arg(pages.join(mode)))?;
    }
    run(&mut cargo("build -p gallery-web --features ssr"))?;
    // Kayıt tutan örneğin ekranı yalnız tarayıcı için derlenir.
    // The screen of the example that keeps records is compiled only for the browser.
    run(cargo("clippy -p records-web --target").args([WASM, "--", "-D", "warnings"]))?;

    // Bilgisayarda olmayan tarayıcılar indirilir; başka projelerin indirdikleri silinmez.
    // Browsers missing from the computer are downloaded; those of other projects are not deleted.
    let list = "require('./tools/browser/browsers.cjs').missing.join(' ')";
    let missing = read(command(&node).args(["-p", list]))?;
    run(command(&node)
        .env("PLAYWRIGHT_SKIP_BROWSER_GC", "1")
        .arg(&playwright)
        .args(["install", "--no-shell"])
        .args(missing.split_whitespace()))?;
    run(served(&mut command(&node), &modules)
        .arg(&playwright)
        .args(["test", "--config", "tools/browser/playwright.config.js"]))
}

/// Playwright'ın kurulu olduğu klasör.
/// The folder in which Playwright is installed.
pub fn modules() -> Result<PathBuf, String> {
    let npm = tool("npm")?;
    let modules = PathBuf::from(read(command(npm).args(["root", "--global"]))?.trim());
    if modules.join("playwright/cli.js").is_file() {
        return Ok(modules);
    }
    Err("Eksik: Playwright; şu komutla kurulur: npm install --global playwright".to_owned())
}

/// Derlenmiş sayfaların ve onları sunan programın yerini komuta verir.
/// Gives the command the place of the built pages and of the program that serves them.
pub fn served<'a>(command: &'a mut Command, modules: &Path) -> &'a mut Command {
    let server = format!("src/target/debug/gallery-web{}", env::consts::EXE_SUFFIX);
    command
        .env("PAGES", root().join(PAGES))
        .env("SERVER", root().join(server))
        .env("NODE_PATH", modules)
}

/// Örneği sayfasının kendi paketine koyar. Her sayfa ayrı bir uygulamadır; ikisinde de
/// `MainActivity` bulunabilir. Ortak yazılar üst paketten gelir.
/// Puts an example into the package of its page. Every page is an app of its own; both may have a
/// `MainActivity`. The shared texts come from the package above.
fn in_own_package(page: &str, code: &str) -> String {
    const SHOP: &str = "package com.example.shop";
    let name = page.trim_end_matches(".md");
    code.replacen(
        &format!("{SHOP}\n"),
        &format!("{SHOP}.{name}\n\nimport com.example.shop.*\n"),
        1,
    )
}

/// Kitaptaki her Kotlin örneğini ayrı dosyaya yazar.
/// Writes every Kotlin example in the book into its own file.
fn kotlin_book(folder: &Path) -> Outcome {
    let problem = |error| format!("{} yazılamadı: {error}", folder.display());
    fs::create_dir_all(folder).map_err(problem)?;
    let is_kotlin = |file: &PathBuf| file.extension().is_some_and(|ending| ending == "kt");
    for old in entries(folder)?.into_iter().filter(is_kotlin) {
        fs::remove_file(old).map_err(problem)?;
    }
    for shared in entries(&root().join("tools/book"))?
        .into_iter()
        .filter(is_kotlin)
    {
        let name = shared.file_name().unwrap_or_default();
        fs::copy(&shared, folder.join(name)).map_err(problem)?;
    }
    let pages = rules::pages("tr")?;
    let examples = pages.iter().flat_map(|(name, page)| {
        rules::blocks(page, &["kotlin"]).map(move |example| (name, example))
    });
    for (number, (page, example)) in (1..).zip(examples) {
        let code = example.split_once('\n').map_or("", |(_, code)| code);
        fs::write(
            folder.join(format!("Example{number}.kt")),
            format!("{}\n", in_own_package(page, code)),
        )
        .map_err(problem)?;
    }
    Ok(())
}

/// Örnek uygulamayı derler, parçaları bağlı telefonda veya sanal telefonda sınar.
/// Builds the example app and tests the parts on a connected phone or an emulator.
fn android() -> Outcome {
    let (gradle, adb) = (tool("gradle")?, tool("adb")?);
    if !std::env::var_os("ANDROID_HOME").is_some_and(|home| Path::new(&home).is_dir()) {
        return Err("Eksik: ANDROID_HOME klasörü".to_owned());
    }
    if !read(command(adb).arg("get-state")).is_ok_and(|state| state.trim() == "device") {
        return Err("Eksik: bağlı bir Android telefonu veya açık bir sanal telefon".to_owned());
    }
    run(package("gallery-mobile").args(["--example", "phone", "--", "android"]))?;
    let folder = root().join("src/target/android");
    kotlin_book(&folder.join("book"))?;
    run(command(gradle)
        .current_dir(root().join("src/examples/gallery/android"))
        .args(["--console=plain", "--quiet", "--project-cache-dir"])
        .arg(folder.join("cache"))
        .arg("-Pturevia.book=../../../target/android/book")
        .args(["assembleDebug", ":turevia:connectedDebugAndroidTest"]))
}

/// Örnek uygulamayı sanal iPhone'da derler ve sınar. Yalnız Mac'te çalışır.
/// Builds and tests the example app on an iPhone simulator. It runs only on a Mac.
fn ios() -> Outcome {
    let (xcodebuild, xcrun) = (tool("xcodebuild")?, tool("xcrun")?);
    let phones = read(command(xcrun).args(["simctl", "list", "devices", "available"]))?;
    let phone = iphone(&phones).ok_or("Eksik: sanal iPhone")?;
    run(package("gallery-mobile").args(["--example", "phone", "--", "ios"]))?;
    run(command(xcodebuild)
        .args(["test", "-quiet", "-scheme", "Gallery"])
        .args(["-project", "src/examples/gallery/ios/Gallery.xcodeproj"])
        .args(["-derivedDataPath", "src/target/ios", "-destination"])
        .arg(format!("id={phone}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: aynı adlı sınıfı taşıyan iki sayfanın ayrı pakete konması. Niçin: tek pakette ikisi
    /// çakışır ve kitap derlenmez. Nasıl: bir örnek iki sayfanın adıyla verilir.
    /// What: two pages with a class of the same name go into separate packages. Why: in one package
    /// the two clash and the book does not compile. How: one example is given with the names of two
    /// pages.
    #[test]
    fn every_page_of_the_book_has_its_own_package() {
        let code = "package com.example.shop\n\nclass MainActivity";
        let start = in_own_package("start.md", code);
        assert!(start.starts_with("package com.example.shop.start\n\nimport com.example.shop.*\n"));
        assert_ne!(start, in_own_package("android.md", code));
    }

    /// Neyi: başkasının paketinin bizimkilerden ayrılması. Niçin: lisans denetimi yalnız dışarıdan
    /// gelenlere bakar. Nasıl: ikisi bizim olan üç paketli liste okutulur.
    /// What: packages of others are told apart from ours. Why: the license check looks only at what
    /// comes from outside. How: a list of three packages, two of them ours, is read.
    #[test]
    fn packages_of_others_are_told_apart() {
        let tree = "turevia v0.1.0 (src)\nturevia-form v0.1.0 (src)\n\nserde v1.0.0\n";
        assert_eq!(foreign(tree), "serde v1.0.0");
    }
}
