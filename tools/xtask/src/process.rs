//! Komutları bulan ve çalıştıran ortak işler.
//! The shared work of finding and running commands.

use std::env;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

pub type Outcome = Result<(), String>;

pub fn root() -> &'static Path {
    let mut parents = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors();
    parents.nth(2).expect("araç deponun iki klasör altındadır")
}

pub fn command(program: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(program);
    command.current_dir(root());
    command
}

/// Verilen değerlerle, çalışma alanının klasöründe `cargo`; paket sürümleri değişmez.
/// `cargo` with the given values, in the folder of the workspace; the package versions do not
/// change.
pub fn cargo(line: &str) -> Command {
    let mut cargo = command(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    let (task, values) = line.split_once(' ').unwrap_or((line, ""));
    cargo
        .current_dir(root().join("src"))
        .args([task, "--locked"])
        .args(values.split_whitespace());
    cargo
}

/// Depodaki bir paketi çalıştırır.
/// Runs a package of the repository.
pub fn package(name: &str) -> Command {
    let mut cargo = cargo("run");
    cargo.args(["--package", name]);
    cargo
}

pub fn tool(name: &str) -> Result<PathBuf, String> {
    tool_in(
        name,
        env::split_paths(&env::var_os("PATH").unwrap_or_default()),
    )
}

/// Programı klasörlerde arar. Windows'ta `.bat` dosyaları da bulunur; `Command` onları kendisi
/// aramaz.
/// Looks for the program in the folders. On Windows `.bat` files are found too; `Command` does not
/// look for them itself.
pub fn tool_in(name: &str, folders: impl IntoIterator<Item = PathBuf>) -> Result<PathBuf, String> {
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
pub fn run(command: &mut Command) -> Outcome {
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
pub fn read(command: &mut Command) -> Result<String, String> {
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
