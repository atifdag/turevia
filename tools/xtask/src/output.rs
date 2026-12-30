//! Örnek uygulamanın dağıtılacak çıktılarını üretir.
//! Makes the outputs of the example app that are handed out.

use std::env::{self, consts};
use std::fs;
use std::process::Command;

use crate::process::{Outcome, cargo, command, root, run, tool};

const PROGRAM: &str = "gallery-desktop";

/// Dağıtılacak çıktı.
/// The output that is handed out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output {
    Web,
    Desktop,
}

impl Output {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "web" => Some(Self::Web),
            "desktop" => Some(Self::Desktop),
            _ => None,
        }
    }

    pub fn build(self) -> Outcome {
        match self {
            Self::Web => web(),
            Self::Desktop => desktop(),
        }
    }
}

/// Derleyici, hata iletileri için kaynak dosyaların yolunu programa yazar. Dağıtılan programda
/// derleyenin kullanıcı adı ve klasörleri görünmesin diye bu yollar kısaltılır.
/// The compiler writes the paths of the source files into the program for its error messages. They
/// are shortened so that the handed out program does not show the user name and the folders of the
/// one who built it.
fn without_own_paths(build: &mut Command) -> &mut Command {
    let home = env::home_dir().map(|home| format!("--remap-path-prefix={}=~", home.display()));
    let own = format!("--remap-path-prefix={}=.", root().display());
    let flags: Vec<_> = home.into_iter().chain([own]).collect();
    build.env("CARGO_ENCODED_RUSTFLAGS", flags.join("\u{1f}"))
}

/// Yalnız tarayıcıda çizilen sayfayı derler. Çıktı dosyadan ibarettir; sunucu programı istemez.
/// Builds the page that is drawn only in the browser. The output is just files; it needs no server
/// program.
fn web() -> Outcome {
    let folder = root().join("src/target/gallery/site");
    run(without_own_paths(&mut command(tool("trunk")?))
        .args(["--skip-version-check", "--config"])
        .args(["src/examples/gallery/web/Trunk.toml", "build"])
        .args(["--cargo-profile", "dist", "--features", "csr", "--dist"])
        .arg(&folder))?;
    println!("{}", folder.display());
    Ok(())
}

/// Programı derler ve sistemin adını taşıyan klasöre koyar.
/// Builds the program and puts it in the folder named after the system.
fn desktop() -> Outcome {
    // Çıktının yeri açıkça verilir; bilgisayardaki Cargo ayarı onu değiştirmez.
    // The place of the output is given openly; the Cargo settings of the computer do not change it.
    let mut build = cargo("build --profile dist --target-dir target --package");
    run(without_own_paths(&mut build).arg(PROGRAM))?;
    let name = format!("{PROGRAM}{}", consts::EXE_SUFFIX);
    let system = format!("{}-{}", consts::OS, consts::ARCH);
    let folder = root().join("src/target/gallery/desktop").join(system);
    let output = folder.join(&name);
    let size = fs::create_dir_all(&folder)
        .and_then(|()| fs::copy(root().join("src/target/dist").join(&name), &output))
        .map_err(|error| format!("Yazılamadı ({error}): {}", output.display()))?;
    println!("{} ({} MB)", output.display(), size.div_ceil(1 << 20));
    Ok(())
}
