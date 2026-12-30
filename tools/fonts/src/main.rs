//! Temaların yazı tiplerini açık lisanslı kaynaklardan üretir.
//! Builds the fonts of the themes from openly licensed sources.
//!
//! Her aile bir Latin ve bir Arapça kaynaktan birleşir. Rakamlar eşit genişliğe getirilir; alt alta
//! yazılan tutarlar hizalı durur. Gereken bir harf eksikse dosya yazılmaz. Aynı kaynaklardan hep
//! aynı dosyalar çıkar.
//! Each family joins one Latin and one Arabic source. Digits get equal width, so amounts written
//! under each other line up. If a needed letter is missing the file is not written. The same
//! sources always give the same files.

mod font;
mod letters;
mod license;
mod source;

use std::collections::BTreeSet;
use std::error::Error;
use std::path::Path;
use std::process::ExitCode;
use std::{fs, thread};

use fontoxide::merge::Merger;
use fontoxide::ttlib::{Flavor, WriteOptions};

use crate::source::{FAMILIES, Family};

type Result<T = ()> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

/// Ailenin iki kalınlığı.
/// The two weights of a family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Style {
    Regular,
    SemiBold,
}

impl Style {
    const ALL: [Self; 2] = [Self::Regular, Self::SemiBold];

    fn name(self) -> &'static str {
        match self {
            Self::Regular => "Regular",
            Self::SemiBold => "SemiBold",
        }
    }

    fn weight(self) -> u16 {
        match self {
            Self::Regular => 400,
            Self::SemiBold => 600,
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = root
        .ancestors()
        .nth(2)
        .expect("araç deponun iki klasör altındadır");
    let sources = root.join("src/target/fonts");
    let out = root.join("src/turevia-fonts/fonts");
    fs::create_dir_all(&sources)?;

    let mut jobs = Vec::new();
    for family in &FAMILIES {
        let notice = license::write(family, root, &sources, &out)?;
        for source in [&family.latin, &family.arabic] {
            for style in Style::ALL {
                source::download(&sources, source.url(style))?;
            }
        }
        jobs.extend(Style::ALL.map(|style| (family, style, notice.clone())));
    }

    let (sources, out) = (&sources, &out);
    let results: Vec<Result> = thread::scope(|scope| {
        let running: Vec<_> = jobs
            .into_iter()
            .map(|(family, style, notice)| {
                scope.spawn(move || {
                    build(family, style, &notice, sources, out).map_err(|error| {
                        format!("{} {}: {error}", family.name, style.name()).into()
                    })
                })
            })
            .collect();
        let finished = running.into_iter().map(|job| job.join());
        finished
            .map(|job| job.unwrap_or_else(|_| Err("Üretim yarıda kaldı".into())))
            .collect()
    });
    let problems: Vec<String> = results
        .into_iter()
        .filter_map(|result| result.err().map(|error| error.to_string()))
        .collect();
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n").into())
    }
}

/// Bir ailenin tek kalınlığını yazar; eksiği varsa yazmadan söyler.
/// Writes one weight of a family; if something is missing it says so and writes nothing.
fn build(family: &Family, style: Style, notice: &str, sources: &Path, out: &Path) -> Result {
    let mut parts = Vec::new();
    let mut have = BTreeSet::new();
    let wanted = [
        (&family.latin, letters::latin(), letters::LATIN_RULES),
        (&family.arabic, letters::arabic(), letters::ARABIC_RULES),
    ];
    for (source, codes, rules) in wanted {
        let file = source::download(sources, source.url(style))?;
        let codes: Vec<u32> = codes.filter(|code| !have.contains(code)).collect();
        let mut part = font::load(fs::read(file)?, style.weight(), &codes, rules)?;
        if family.draws_lira && parts.is_empty() {
            font::add_lira(&mut part, style)?;
        }
        have.extend(font::characters(&mut part)?.into_keys());
        parts.push(part.write(&WriteOptions::default())?);
    }

    let mut merged = Merger::default().merge(&parts)?;
    font::level_digits(&mut merged)?;
    font::describe(&mut merged, family, style, notice)?;
    let problems = font::problems(&mut merged)?;
    if !problems.is_empty() {
        return Err(problems.join("; ").into());
    }
    for (ending, flavor) in [("ttf", None), ("woff2", Some(Flavor::Woff2))] {
        merged.flavor = flavor;
        let file = out.join(format!("{}-{}.{ending}", family.file_name(), style.name()));
        fs::write(file, merged.write(&WriteOptions::default())?)?;
    }
    Ok(())
}
