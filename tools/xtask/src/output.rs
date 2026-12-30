//! Örnek uygulamanın dağıtılacak masaüstü programını üretir.
//! Makes the desktop program of the example app that is handed out.

use std::env::consts;
use std::fs;

use crate::process::{Outcome, cargo, root, run};

const PROGRAM: &str = "gallery-desktop";

/// Programı derler ve sistemin adını taşıyan klasöre koyar.
/// Builds the program and puts it in the folder named after the system.
pub fn build() -> Outcome {
    // Çıktının yeri açıkça verilir; bilgisayardaki Cargo ayarı onu değiştirmez.
    // The place of the output is given openly; the Cargo settings of the computer do not change it.
    run(cargo("build --profile dist --target-dir target --package").arg(PROGRAM))?;
    let name = format!("{PROGRAM}{}", consts::EXE_SUFFIX);
    let system = format!("{}-{}", consts::OS, consts::ARCH);
    let folder = root().join("target/gallery/desktop").join(system);
    let output = folder.join(&name);
    let size = fs::create_dir_all(&folder)
        .and_then(|()| fs::copy(root().join("target/dist").join(&name), &output))
        .map_err(|error| format!("Yazılamadı ({error}): {}", output.display()))?;
    println!("{} ({} MB)", output.display(), size.div_ceil(1 << 20));
    Ok(())
}
