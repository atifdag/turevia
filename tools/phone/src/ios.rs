//! Rust kitaplığını iPhone için derleme ve Swift paketini hazırlama.
//! Building the Rust library for the iPhone and preparing the Swift package.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use turevia_theme::{Icon, output};

use crate::{Phone, Result, run, target_folder, text_class_swift, write};

/// Swift parçalarının klasörü. Uygulamanın paketine buradan kopyalanır, çünkü bir Swift paketi
/// kendi klasörünün dışındaki kaynağı derlemez.
/// The folder of the Swift parts. They are copied from here into the app's package, because a Swift
/// package does not compile sources outside its own folder.
const PARTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/ios");

const LIBRARY: &str = "Core.xcframework";

pub(crate) fn package(phone: &Phone) -> Result<PathBuf> {
    phone.check()?;
    let target = target_folder()?;
    let folder = target.join("phone").join(&phone.package);
    let out = folder.join("ios");
    let bridge = folder.join("ios-bridge");
    clear(&out.join("Sources"))?;
    clear(&bridge)?;

    copy(Path::new(PARTS), &out)?;
    let sources = out.join("Sources/Turevia");
    let made = sources.join("Generated");
    phone.bindings(uniffi::TargetLanguage::Swift, &target, &bridge)?;
    let headers = bridge.join("headers");
    for file in files(&bridge)? {
        place(&file, &made, &headers)?;
    }
    write(
        &made.join("Theme.swift"),
        output::swift(&phone.themes).as_bytes(),
    )?;
    for text in &phone.texts {
        let code = text_class_swift(&text.class, &text.keys);
        write(&made.join(format!("{}.swift", text.class)), code.as_bytes())?;
    }
    let resources = sources.join("Resources");
    phone.fonts(&resources.join("fonts"))?;
    phone.scenes(&resources.join("scenes"))?;
    icons(&resources.join("Icons.xcassets"))?;

    if !cfg!(target_os = "macos") {
        return Err(format!(
            "Swift kodu {} klasörüne yazıldı. iPhone kitaplığı yalnız Mac'te derlenir.",
            out.display()
        ));
    }
    library(&phone.package, &target, &headers, &out)?;
    Ok(out)
}

/// Swift kodunu pakete, C başlıklarını kitaplığın yanına koyar. Her başlık kendi adını taşıyan
/// klasördedir; böylece başka bir kitaplığın aynı adlı dosyasıyla çakışmaz.
/// Puts the Swift code into the package and the C headers next to the library. Every header is in a
/// folder with its own name, so it does not clash with a file of the same name in another library.
fn place(file: &Path, made: &Path, headers: &Path) -> Result {
    let name = file.file_name().unwrap_or_default();
    let module = headers.join(file.file_stem().unwrap_or_default());
    let to = match file.extension().and_then(|end| end.to_str()) {
        Some("swift") => made.join(name),
        Some("h") => module.join(name),
        Some("modulemap") => module.join("module.modulemap"),
        _ => return Ok(()),
    };
    write(&to, &read(file)?)
}

/// Kitaplığı gerçek iPhone ve bu Mac'teki sanal telefon için derleyip tek dosyada toplar.
/// Builds the library for a real iPhone and for the simulator on this Mac and gathers them in one
/// file.
fn library(package: &str, target: &Path, headers: &Path, out: &Path) -> Result {
    let simulator = if cfg!(target_arch = "aarch64") {
        "aarch64-apple-ios-sim"
    } else {
        "x86_64-apple-ios"
    };
    let whole = out.join(LIBRARY);
    clear(&whole)?;
    let mut join = Command::new("xcodebuild");
    join.arg("-create-xcframework");
    for one in ["aarch64-apple-ios", simulator] {
        let mut command = crate::library(package, "staticlib", target);
        command
            .args(["--release", "--target", one])
            .env("CARGO_PROFILE_RELEASE_LTO", "true")
            .env("IPHONEOS_DEPLOYMENT_TARGET", lowest_ios()?);
        run(command)?;
        let file = format!("lib{}.a", package.replace('-', "_"));
        join.arg("-library")
            .arg(target.join(one).join("release").join(file))
            .arg("-headers")
            .arg(headers);
    }
    join.arg("-output").arg(whole);
    run(join)
}

/// Parçaların çalıştığı en düşük iOS sürümü.
/// The lowest iOS version the parts run on.
fn lowest_ios() -> Result<String> {
    let settings = include_str!("../../../src/ios/Package.swift");
    let after = settings.split(".iOS(.v").nth(1).unwrap_or_default();
    let number: String = after.chars().take_while(char::is_ascii_digit).collect();
    if number.is_empty() {
        return Err("en düşük iOS sürümü Package.swift dosyasında yok".to_owned());
    }
    Ok(format!("{number}.0"))
}

/// Simgeler. Rengini ekrandaki yazıdan alır, her boyutta keskin kalır.
/// Icons. They take their color from the text on the screen and stay sharp at every size.
fn icons(folder: &Path) -> Result {
    let info = r#""info":{"author":"xcode","version":1}"#;
    write(
        &folder.join("Contents.json"),
        format!("{{{info}}}").as_bytes(),
    )?;
    for icon in Icon::ALL {
        let id = icon.id();
        let set = folder.join(format!("{id}.imageset"));
        let svg = icon.svg().replace("currentColor", "#000000").replacen(
            "<svg ",
            r#"<svg width="24" height="24" "#,
            1,
        );
        write(&set.join(format!("{id}.svg")), svg.as_bytes())?;
        let contents = format!(
            r#"{{"images":[{{"filename":"{id}.svg","idiom":"universal"}}],{info},"properties":{{"preserves-vector-representation":true,"template-rendering-intent":"template"}}}}"#
        );
        write(&set.join("Contents.json"), contents.as_bytes())?;
    }
    Ok(())
}

fn copy(from: &Path, to: &Path) -> Result {
    for path in files(from)? {
        let name = path.file_name().unwrap_or_default();
        // Xcode'un ve Swift'in çıktı klasörleri noktayla başlar.
        // The output folders of Xcode and Swift start with a dot.
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        if path.is_dir() {
            copy(&path, &to.join(name))?;
        } else {
            write(&to.join(name), &read(&path)?)?;
        }
    }
    Ok(())
}

fn files(folder: &Path) -> Result<Vec<PathBuf>> {
    fs::read_dir(folder)
        .and_then(|list| list.map(|one| one.map(|one| one.path())).collect())
        .map_err(|error| format!("{} okunamadı: {error}", folder.display()))
}

fn read(file: &Path) -> Result<Vec<u8>> {
    fs::read(file).map_err(|error| format!("{} okunamadı: {error}", file.display()))
}

/// Önceki hazırlıktan kalan klasörü kaldırır; adı değişen dosyanın eskisi derlenmesin.
/// Removes the folder left from the previous preparation, so that the old copy of a renamed file is
/// not compiled.
fn clear(folder: &Path) -> Result {
    if !folder.exists() {
        return Ok(());
    }
    fs::remove_dir_all(folder).map_err(|error| format!("{} silinemedi: {error}", folder.display()))
}
