//! Örnek uygulamayı derler ve çalıştırır.
//! Builds and runs the example app.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::process::{Outcome, command, package, read, root, run, tool, tool_in};

const APP: &str = "io.github.atifdag.turevia.gallery";

/// Sanal telefonun açılması için beklenen en uzun süre.
/// The longest time to wait for the virtual phone to start.
const BOOT: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Demo {
    Web,
    Desktop,
    Android,
    Ios,
}

impl Demo {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "web" => Some(Self::Web),
            "desktop" => Some(Self::Desktop),
            "android" => Some(Self::Android),
            "ios" => Some(Self::Ios),
            _ => None,
        }
    }

    pub fn takes_extra(self) -> bool {
        matches!(self, Self::Web | Self::Desktop)
    }

    pub fn run(self, extra: &[String]) -> Outcome {
        match self {
            Self::Web => web(extra),
            Self::Desktop => run(package("gallery-desktop").arg("--").args(extra)),
            Self::Android => android(),
            Self::Ios => ios(),
        }
    }
}

fn web(extra: &[String]) -> Outcome {
    let mut trunk = command(tool("trunk")?);
    trunk
        .args(["--skip-version-check", "--config"])
        .arg("src/examples/gallery/web/Trunk.toml")
        .args(["serve", "--features", "csr", "--open", "--dist"])
        .arg(root().join("src/target/gallery/demo"))
        // Yalnız örnek uygulama değil, kütüphane değişince de sayfa yenilenir.
        // The page is refreshed when the library changes too, not only the example app.
        .arg("--watch")
        .arg(root().join("src"))
        // Derlemenin kendi çıktısı yeni bir derleme başlatmaz.
        // The output of the build itself does not start another build.
        .arg("--ignore")
        .arg(root().join("src/target"))
        .args(extra);
    run(&mut trunk)
}

fn android() -> Outcome {
    let home = env::var_os("ANDROID_HOME").ok_or("Eksik: ANDROID_HOME değişkeni")?;
    let home = PathBuf::from(home);
    let gradle = tool("gradle")?;
    let adb = tool("adb").or_else(|_| tool_in("adb", [home.join("platform-tools")]))?;
    let phone = match connected(&adb)? {
        Some(phone) => phone,
        None => start_phone(&adb, &home)?,
    };

    run(package("gallery-mobile").args(["--example", "phone", "--", "android"]))?;
    run(command(gradle)
        .current_dir(root().join("src/examples/gallery/android"))
        .env("ANDROID_SERIAL", &phone)
        .args(["--console=plain", "--quiet", "--project-cache-dir"])
        .arg(root().join("src/target/android/cache"))
        .arg("installDebug"))?;
    let activity = format!("{APP}/.GalleryActivity");
    run(command(adb).args(["-s", &phone, "shell", "am", "start", "-n", &activity]))
}

/// Kullanıma hazır ilk telefonun adı.
/// The name of the first phone ready for use.
pub fn connected(adb: &Path) -> Result<Option<String>, String> {
    Ok(ready_phone(&read(command(adb).arg("devices"))?))
}

fn ready_phone(devices: &str) -> Option<String> {
    let mut phones = devices.lines().filter_map(|line| line.split_once('\t'));
    phones
        .find(|(_, state)| state.trim() == "device")
        .map(|(name, _)| name.to_owned())
}

/// Kurulu ilk sanal telefonu başlatır ve açılmasını bekler. Telefon sonra kapatılmaz;
/// sonraki çalıştırma onu kullanır.
/// Starts the first virtual phone installed and waits for it. The phone is not closed afterwards;
/// the next run uses it.
fn start_phone(adb: &Path, home: &Path) -> Result<String, String> {
    let emulator = tool_in("emulator", [home.join("emulator")])?;
    let phones = read(command(&emulator).arg("-list-avds"))?;
    let name = phones
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.contains(' '))
        .ok_or("Bağlı telefon veya kurulu sanal telefon yok")?;
    println!("> sanal telefon açılıyor: {name}");
    let mut phone = command(&emulator)
        .args(["-avd", name])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("Sanal telefon başlamadı: {error}"))?;

    let end = Instant::now() + BOOT;
    while Instant::now() < end {
        if let Ok(Some(status)) = phone.try_wait() {
            return Err(format!("Sanal telefon kapandı ({status})"));
        }
        if let Some(serial) = connected(adb)? {
            let booted = ["-s", &serial, "shell", "getprop", "sys.boot_completed"];
            if read(command(adb).args(booted)).is_ok_and(|answer| answer.trim() == "1") {
                return Ok(serial);
            }
        }
        sleep(Duration::from_secs(1));
    }
    Err("Sanal telefon beş dakikada açılmadı".to_owned())
}

fn ios() -> Outcome {
    let (xcodebuild, xcrun) = (tool("xcodebuild")?, tool("xcrun")?);
    let list = ["simctl", "list", "devices", "available"];
    let phones = read(command(&xcrun).args(list))?;
    let phone = iphone(&phones).ok_or("Eksik: sanal iPhone")?;

    run(package("gallery-mobile").args(["--example", "phone", "--", "ios"]))?;
    run(command(xcodebuild)
        .args(["build", "-quiet", "-scheme", "Gallery"])
        .args(["-project", "src/examples/gallery/ios/Gallery.xcodeproj"])
        .args(["-derivedDataPath", "src/target/ios", "-destination"])
        .arg(format!("id={phone}")))?;
    run(command(&xcrun).args(["simctl", "bootstatus", phone, "-b"]))?;
    run(command("open").args(["-a", "Simulator"]))?;
    let app = "src/target/ios/Build/Products/Debug-iphonesimulator/Gallery.app";
    run(command(&xcrun).args(["simctl", "install", phone, app]))?;
    run(command(&xcrun).args(["simctl", "launch", phone, APP]))
}

/// Listedeki ilk iPhone'un kimliği.
/// The identity of the first iPhone in the list.
pub fn iphone(phones: &str) -> Option<&str> {
    let mut lines = phones.lines().map(str::trim);
    lines
        .find(|line| line.starts_with("iPhone"))
        .and_then(|line| {
            let mut parts = line.split(['(', ')']);
            parts.find(|part| part.len() == 36 && part.matches('-').count() == 4)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: hazır olmayan telefonun atlanması. Niçin: kapanmakta olan telefona kurulum yapılmak
    /// istenirse örnek uygulama açılmaz. Nasıl: biri çevrimdışı iki telefonlu ve boş listeler
    /// okutulur.
    /// What: a phone that is not ready is passed over. Why: the example app does not open if it is
    /// sent to a phone that is shutting down. How: a list of two phones, one of them offline, and
    /// an empty list are read.
    #[test]
    fn a_phone_that_is_not_ready_is_passed_over() {
        let devices = "List of devices attached\nabc\toffline\ndef\tdevice\n\n";
        assert_eq!(ready_phone(devices).as_deref(), Some("def"));
        assert_eq!(ready_phone("List of devices attached\n\n"), None);
    }

    /// Neyi: sanal telefon listesinden iPhone'un kimliğinin bulunması. Niçin: addaki parantez
    /// kimlik sanılırsa telefon açılmaz. Nasıl: iPad'in ve adı parantezli iPhone'un bulunduğu liste
    /// okutulur.
    /// What: the id of an iPhone is found in the list of virtual phones. Why: if the brackets in
    /// the name are taken for the id, the phone does not open. How: a list with an iPad and an
    /// iPhone that has brackets in its name is read.
    #[test]
    fn the_first_iphone_is_found() {
        let id = "12345678-1234-1234-1234-123456789ABC";
        let phones =
            format!("-- iOS --\n  iPad (A) (x)\n  iPhone SE (3rd generation) ({id}) (Shutdown)");
        assert_eq!(iphone(&phones), Some(id));
    }
}
