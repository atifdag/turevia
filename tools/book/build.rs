//! Kitabın bütün sayfalarını bulur; yeni sayfa için kod yazmak gerekmez.
//! Finds all pages of the book; no code has to be written for a new page.

use std::fmt::Write;
use std::path::Path;
use std::{env, fs, io};

fn main() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut pages = vec![root.join("README.md")];
    for language in ["tr", "en", "ar"] {
        let folder = root.join("doc/userbook").join(language);
        println!("cargo::rerun-if-changed={}", folder.display());
        for page in fs::read_dir(folder)? {
            pages.push(page?.path());
        }
    }
    let mut code = String::new();
    for (index, page) in pages.iter().enumerate() {
        let _ = writeln!(code, "#[doc = include_str!({page:?})]\nstruct Page{index};");
    }
    let out = env::var_os("OUT_DIR").expect("OUT_DIR, cargo tarafından verilir");
    fs::write(Path::new(&out).join("pages.rs"), code)
}
