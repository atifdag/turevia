//! Rust kitaplığını Android için derleme.
//! Building the Rust library for Android.

use std::path::{Path, PathBuf};

use crate::{Result, run, write};

/// İşlemcinin Android'deki ve Rust'taki adı.
/// The name of the processor on Android and in Rust.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Abi {
    name: &'static str,
    target: &'static str,
}

/// Gerçek telefon ve sanal telefon.
/// A real phone and an emulator.
const ABIS: [Abi; 2] = [
    Abi {
        name: "arm64-v8a",
        target: "aarch64-linux-android",
    },
    Abi {
        name: "x86_64",
        target: "x86_64-linux-android",
    },
];

/// İstenen işlemciler; verilmemişse hepsi.
/// The processors asked for; all of them if none is given.
pub(crate) fn abis(asked: &[String]) -> Result<Vec<Abi>> {
    if asked.is_empty() {
        return Ok(ABIS.to_vec());
    }
    let find = |name: &String| {
        let found = ABIS.into_iter().find(|abi| abi.name == name);
        found.ok_or_else(|| format!("{name} bilinmiyor; arm64-v8a veya x86_64 yazın"))
    };
    asked.iter().map(find).collect()
}

/// Kitaplığı derler ve Gradle'ın beklediği yere koyar.
/// Builds the library and puts it where Gradle expects it.
pub(crate) fn library(package: &str, abi: Abi, target: &Path, out: &Path) -> Result {
    let variable = abi.target.to_uppercase().replace('-', "_");
    let mut command = crate::library(package, "cdylib", target);
    command
        .args(["--release", "--target", abi.target])
        .env("CARGO_PROFILE_RELEASE_LTO", "true")
        .env("CARGO_PROFILE_RELEASE_STRIP", "true")
        .env(format!("CARGO_TARGET_{variable}_LINKER"), linker()?)
        .env(
            format!("CARGO_TARGET_{variable}_RUSTFLAGS"),
            format!("-Clink-arg=--target={}{}", abi.target, lowest_android()?),
        );
    run(command)?;

    let file = format!("lib{}.so", package.replace('-', "_"));
    let built = target.join(abi.target).join("release").join(&file);
    let content =
        std::fs::read(&built).map_err(|error| format!("{} okunamadı: {error}", built.display()))?;
    write(&out.join(abi.name).join(file), &content)
}

/// Parçaların çalıştığı en düşük Android sürümü.
/// The lowest Android version the parts run on.
fn lowest_android() -> Result<u32> {
    let settings = include_str!("../../../src/android/build.gradle.kts");
    let after = settings.split("minSdk = ").nth(1).unwrap_or_default();
    let number: String = after.chars().take_while(char::is_ascii_digit).collect();
    let missing = |_| "en düşük Android sürümü Gradle dosyasında yok".to_owned();
    number.parse().map_err(missing)
}

/// NDK'nın bağlayıcısı. Sürüm adını taşıyan `aarch64-linux-android30-clang` Windows'ta bir
/// betiktir; `clang` üç sistemde de programdır ve hedefi seçenekle alır.
/// The linker of the NDK. On Windows `aarch64-linux-android30-clang`, which carries the version in
/// its name, is a script; `clang` is a program on all three systems and takes the target as an
/// option.
fn linker() -> Result<PathBuf> {
    let missing = || {
        "Android NDK bulunamadı. ANDROID_NDK_HOME değişkenine NDK klasörünü veya ANDROID_HOME değişkenine NDK'nın kurulu olduğu SDK klasörünü yazın.".to_owned()
    };
    let folder = |name| std::env::var_os(name).map(PathBuf::from);
    let ndk = folder("ANDROID_NDK_HOME")
        .filter(|ndk| ndk.is_dir())
        .or_else(|| newest(&folder("ANDROID_HOME")?.join("ndk")))
        .ok_or_else(missing)?;
    // Klasör bilgisayarın sisteminin adını taşır; NDK'da yalnız bir tane bulunur.
    // The folder carries the name of the computer's system; the NDK has only one of them.
    let tools = newest(&ndk.join("toolchains/llvm/prebuilt")).ok_or_else(missing)?;
    let clang = format!("clang{}", std::env::consts::EXE_SUFFIX);
    Ok(tools.join("bin").join(clang))
}

/// Klasördeki en yeni sürüm.
/// The newest version in the folder.
fn newest(folder: &Path) -> Option<PathBuf> {
    let version = |path: &PathBuf| -> Vec<u32> {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        name.split('.')
            .filter_map(|part| part.parse().ok())
            .collect()
    };
    let entries = std::fs::read_dir(folder).ok()?.filter_map(|one| one.ok());
    entries
        .map(|one| one.path())
        .filter(|path| path.is_dir())
        .max_by_key(version)
}
