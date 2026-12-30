//! Her bölümün gerektirdiği araçlar ve bu bilgisayarda eksik olanlar.
//! The tools each section needs, and the ones missing from this computer.

use std::env;
use std::path::PathBuf;

use crate::process::{command, read, tool, tool_in};

/// Bölümleri ve eksiklerini yazar.
/// Writes the sections and what they miss.
pub fn show() {
    for (section, missing) in [
        ("web", web()),
        ("desktop", desktop()),
        ("android", android()),
        ("ios", ios()),
        ("book", programs(&["mdbook"])),
        ("fonts", programs(&["curl"])),
    ] {
        println!("{}", line(section, &missing));
    }
}

fn line(section: &str, missing: &[String]) -> String {
    if missing.is_empty() {
        return format!("{section:<8} hazır");
    }
    format!("{section:<8} eksik: {}", missing.join(", "))
}

fn web() -> Vec<String> {
    let mut missing = programs(&["trunk", "node", "npm"]);
    missing.extend(targets(&["wasm32-unknown-unknown"]));
    let modules = tool("npm").and_then(|npm| read(command(npm).args(["root", "--global"])));
    if !modules.is_ok_and(|folder| PathBuf::from(folder.trim()).join("playwright").is_dir()) {
        missing.push("Playwright".to_owned());
    }
    missing
}

fn desktop() -> Vec<String> {
    if cfg!(target_os = "linux") {
        programs(&["cc", "pkg-config"])
    } else {
        Vec::new()
    }
}

fn android() -> Vec<String> {
    let mut missing = programs(&["gradle"]);
    if let Some(home) = folder("ANDROID_HOME") {
        let adb = tool("adb").or_else(|_| tool_in("adb", [home.join("platform-tools")]));
        if adb.is_err() {
            missing.push("adb".to_owned());
        }
        if folder("ANDROID_NDK_HOME").is_none() && !home.join("ndk").is_dir() {
            missing.push("Android NDK".to_owned());
        }
    } else {
        missing.push("ANDROID_HOME".to_owned());
    }
    if folder("JAVA_HOME").is_none() && tool("java").is_err() {
        missing.push("JDK".to_owned());
    }
    missing.extend(targets(&["aarch64-linux-android", "x86_64-linux-android"]));
    missing
}

fn ios() -> Vec<String> {
    if !cfg!(target_os = "macos") {
        return vec!["Mac".to_owned()];
    }
    let mut missing = programs(&["xcodebuild", "xcrun"]);
    missing.extend(targets(&["aarch64-apple-ios", "aarch64-apple-ios-sim"]));
    missing
}

/// Değişkenin gösterdiği klasör; klasör yoksa `None`.
/// The folder the variable names; `None` if there is no such folder.
fn folder(variable: &str) -> Option<PathBuf> {
    let folder = PathBuf::from(env::var_os(variable)?);
    folder.is_dir().then_some(folder)
}

fn programs(names: &[&str]) -> Vec<String> {
    let absent = names.iter().filter(|name| tool(name).is_err());
    absent.map(|&name| name.to_owned()).collect()
}

/// Rust'ta kurulu olmayan hedefler.
/// The targets not installed in Rust.
pub fn targets(names: &[&str]) -> Vec<String> {
    let root = read(command("rustc").args(["--print", "sysroot"])).unwrap_or_default();
    let all = PathBuf::from(root.trim()).join("lib/rustlib");
    let absent = names
        .iter()
        .filter(|name| !all.join(name).join("lib").is_dir());
    absent.map(|name| format!("Rust hedefi {name}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: eksik programın ve Rust hedefinin adının yazılması. Niçin: yalnız “eksik” denirse
    /// geliştirici neyi kuracağını bilmez. Nasıl: olmayan bir program ve hedef sorulur, yazılan
    /// satıra bakılır.
    /// What: a missing program and a missing Rust target are named. Why: if only “missing” is said,
    /// the developer does not know what to install. How: a program and a target that do not exist
    /// are asked for and the written line is read.
    #[test]
    fn a_missing_program_and_target_are_named() {
        assert!(programs(&["cargo"]).is_empty());
        let missing = [programs(&["no-such-tool"]), targets(&["no-such-target"])].concat();
        assert_eq!(
            line("web", &missing),
            "web      eksik: no-such-tool, Rust hedefi no-such-target"
        );
        assert_eq!(line("web", &[]), "web      hazır");
    }
}
