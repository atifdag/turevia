//! Örnek uygulamayı derleyip çalıştırır (`cargo xtask demo web`) ve bilgisayarda eksik olan
//! araçları gösterir (`cargo xtask tools`).
//! Builds and runs the example app (`cargo xtask demo web`) and shows the tools missing from the
//! computer (`cargo xtask tools`).

mod needs;

use std::env;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const USAGE: &str = "\
Kullanım: cargo xtask demo <web|desktop|android|ios> [ek değerler]
          cargo xtask tools

  web      sayfayı sunar ve tarayıcıda açar; kaynak değişince sayfa yenilenir
  desktop  masaüstü penceresini açar
  android  bağlı telefona kurup açar; telefon yoksa sanal telefonu başlatır
  ios      sanal iPhone'a kurup açar; Mac ve Xcode gerekir
  tools    bu bilgisayarda hangi bölümün çalışılabileceğini ve eksik araçları gösterir

Ek değerler web'de Trunk'a, masaüstünde uygulamaya verilir:
  cargo xtask demo web --port 9000";

const APP: &str = "io.github.atifdag.turevia.gallery";

/// Sanal telefonun açılması için beklenen en uzun süre.
/// The longest time to wait for the virtual phone to start.
const BOOT: Duration = Duration::from_secs(300);

type Outcome = Result<(), String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Demo {
    Web,
    Desktop,
    Android,
    Ios,
}

/// Komut satırını okur; anlaşılmıyorsa `None`.
/// Reads the command line; `None` if it is not understood.
fn parse(args: &[String]) -> Option<(Demo, &[String])> {
    let [task, name, extra @ ..] = args else {
        return None;
    };
    let demo = match (task.as_str(), name.as_str()) {
        ("demo", "web") => Demo::Web,
        ("demo", "desktop") => Demo::Desktop,
        ("demo", "android") => Demo::Android,
        ("demo", "ios") => Demo::Ios,
        _ => return None,
    };
    let takes_extra = matches!(demo, Demo::Web | Demo::Desktop);
    (takes_extra || extra.is_empty()).then_some((demo, extra))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args == ["tools"] {
        needs::show();
        return ExitCode::SUCCESS;
    }
    let Some((demo, extra)) = parse(&args) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let outcome = match demo {
        Demo::Web => web(extra),
        Demo::Desktop => run(cargo("gallery-desktop").arg("--").args(extra)),
        Demo::Android => android(),
        Demo::Ios => ios(),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn web(extra: &[String]) -> Outcome {
    let mut trunk = command(tool("trunk")?);
    trunk
        .args(["--skip-version-check", "--config"])
        .arg("examples/gallery/web/Trunk.toml")
        .args(["serve", "--features", "csr", "--open", "--dist"])
        .arg(root().join("target/gallery/demo"))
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

    run(cargo("gallery-mobile").args(["--example", "phone", "--", "android"]))?;
    run(command(gradle)
        .current_dir(root().join("examples/gallery/android"))
        .env("ANDROID_SERIAL", &phone)
        .args(["--console=plain", "--quiet", "--project-cache-dir"])
        .arg(root().join("target/android/cache"))
        .arg("installDebug"))?;
    let activity = format!("{APP}/.GalleryActivity");
    run(command(adb).args(["-s", &phone, "shell", "am", "start", "-n", &activity]))
}

/// Kullanıma hazır ilk telefonun adı.
/// The name of the first phone ready for use.
fn connected(adb: &Path) -> Result<Option<String>, String> {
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

    run(cargo("gallery-mobile").args(["--example", "phone", "--", "ios"]))?;
    run(command(xcodebuild)
        .args(["build", "-quiet", "-scheme", "Gallery"])
        .args(["-project", "examples/gallery/ios/Gallery.xcodeproj"])
        .args(["-derivedDataPath", "target/ios", "-destination"])
        .arg(format!("id={phone}")))?;
    run(command(&xcrun).args(["simctl", "bootstatus", phone, "-b"]))?;
    run(command("open").args(["-a", "Simulator"]))?;
    let app = "target/ios/Build/Products/Debug-iphonesimulator/Gallery.app";
    run(command(&xcrun).args(["simctl", "install", phone, app]))?;
    run(command(&xcrun).args(["simctl", "launch", phone, APP]))
}

/// Listedeki ilk iPhone'un kimliği.
/// The identity of the first iPhone in the list.
fn iphone(phones: &str) -> Option<&str> {
    let mut lines = phones.lines().map(str::trim);
    lines
        .find(|line| line.starts_with("iPhone"))
        .and_then(|line| {
            let mut parts = line.split(['(', ')']);
            parts.find(|part| part.len() == 36 && part.matches('-').count() == 4)
        })
}

fn root() -> &'static Path {
    let mut parents = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors();
    parents.nth(2).expect("araç deponun iki klasör altındadır")
}

fn command(program: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(program);
    command.current_dir(root());
    command
}

fn cargo(package: &str) -> Command {
    let mut cargo = command(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cargo.args(["run", "--locked", "--package", package]);
    cargo
}

fn tool(name: &str) -> Result<PathBuf, String> {
    tool_in(
        name,
        env::split_paths(&env::var_os("PATH").unwrap_or_default()),
    )
}

/// Programı klasörlerde arar. Windows'ta `.bat` dosyaları da bulunur; `Command` onları kendisi
/// aramaz.
/// Looks for the program in the folders. On Windows `.bat` files are found too; `Command` does not
/// look for them itself.
fn tool_in(name: &str, folders: impl IntoIterator<Item = PathBuf>) -> Result<PathBuf, String> {
    let endings: &[&str] = if cfg!(windows) {
        &[".exe", ".bat", ".cmd"]
    } else {
        &[""]
    };
    folders
        .into_iter()
        .flat_map(|folder| {
            endings
                .iter()
                .map(move |end| folder.join(format!("{name}{end}")))
        })
        .find(|file| file.is_file())
        .ok_or_else(|| format!("Eksik: {name}"))
}

/// Komutu ekrana yazar, çalıştırır ve bitmesini bekler.
/// Writes the command on the screen, runs it and waits for it to finish.
fn run(command: &mut Command) -> Outcome {
    let line = line(command);
    println!("> {line}");
    match command.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("Başarısız ({status}): {line}")),
        Err(error) => Err(format!("Çalışmadı ({error}): {line}")),
    }
}

/// Komutun yazdığını verir.
/// Gives what the command writes.
fn read(command: &mut Command) -> Result<String, String> {
    match command.output() {
        Ok(output) if output.status.success() => {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        }
        Ok(output) => Err(format!("Başarısız ({}): {}", output.status, line(command))),
        Err(error) => Err(format!("Çalışmadı ({error}): {}", line(command))),
    }
}

fn line(command: &Command) -> String {
    let program = Path::new(command.get_program()).file_stem();
    let words = program.into_iter().chain(command.get_args());
    let words: Vec<_> = words.map(OsStr::to_string_lossy).collect();
    words.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_line(line: &str) -> Option<(Demo, usize)> {
        let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
        parse(&args).map(|(demo, extra)| (demo, extra.len()))
    }

    #[test]
    fn only_known_demos_are_run() {
        assert_eq!(read_line("demo web --port 9000"), Some((Demo::Web, 2)));
        assert_eq!(read_line("demo ios"), Some((Demo::Ios, 0)));
        for wrong in ["", "demo", "demo phone", "web", "demo android --fast"] {
            assert_eq!(read_line(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_phone_that_is_not_ready_is_passed_over() {
        let devices = "List of devices attached\nabc\toffline\ndef\tdevice\n\n";
        assert_eq!(ready_phone(devices).as_deref(), Some("def"));
        assert_eq!(ready_phone("List of devices attached\n\n"), None);
    }

    #[test]
    fn the_first_iphone_is_found() {
        let id = "12345678-1234-1234-1234-123456789ABC";
        let phones =
            format!("-- iOS --\n  iPad (A) (x)\n  iPhone SE (3rd generation) ({id}) (Shutdown)");
        assert_eq!(iphone(&phones), Some(id));
    }
}
