//! Ailelerin lisans dosyaları.
//! The license files of the families.

use std::fs;
use std::path::Path;

use crate::source::{Family, download};
use crate::{Result, Style};

const SANS_NOTICES: [&str; 2] = [
    "Copyright 2006, 2009 B. Jackowski and J.M. Nowacki (TeX Gyre Heros 2.004)",
    "Copyright 2010 Google Inc. (Noto Kufi Arabic 1.02)",
];
const SANS_LICENSE: &str = "\
Turevia Sans is a modified font made by the Turevia project from the two fonts above. It is not
the original version of either font; report problems with it to the Turevia project only.

1. Latin letters, digits and signs come from TeX Gyre Heros, released under the GUST Font License,
   which is the LaTeX Project Public License, version 1.3c or later. This part stays under it.
   The unmodified original: https://ctan.org/pkg/tex-gyre-heros
2. Arabic letters and digits come from Noto Kufi Arabic, licensed under the Apache License 2.0.
   The unmodified original:
   https://github.com/notofonts/noto-fonts/tree/v2015-06-30/unhinted

Changes: the fonts were merged, renamed, reduced to the characters used by the interface and
converted to TrueType outlines; the bold weight is offered as the semibold; the Turkish lira sign
was drawn; Arabic and Persian digits were given equal widths; the line height, the hinting and
the optional typographic features were changed or removed. The changes can be repeated with
\"cargo xtask fonts\" in https://github.com/atifdag/turevia

";
const SANS_TEXTS: [&str; 2] = [
    "https://www.gust.org.pl/projects/e-foundry/licenses/GUST-FONT-LICENSE.txt",
    "https://www.latex-project.org/lppl/lppl-1-3c.txt",
];

/// Ailenin lisans dosyasını yazar, yazı tipine konacak telif satırını döndürür.
/// Writes the license file of the family and returns the copyright line to put into the font.
pub fn write(family: &Family, root: &Path, sources: &Path, out: &Path) -> Result<String> {
    let read = |url: &str| -> Result<String> {
        Ok(fs::read_to_string(download(sources, url)?)?.replace("\r\n", "\n"))
    };
    let (notices, text) = if family.draws_lira {
        let apache = fs::read_to_string(root.join("LICENSE-APACHE"))?.replace("\r\n", "\n");
        let texts = [read(SANS_TEXTS[0])?, read(SANS_TEXTS[1])?, apache];
        let line = "=".repeat(72);
        let texts = texts.map(|text| format!("\n{line}\n\n{text}")).concat();
        let notices = SANS_NOTICES.map(str::to_owned).to_vec();
        let text = format!("{}\n\n{SANS_LICENSE}{texts}", notices.join("\n"));
        (notices, text)
    } else {
        let mut originals = Vec::new();
        for source in [&family.latin, &family.arabic] {
            let (folder, _) = source
                .url(Style::Regular)
                .rsplit_once('/')
                .unwrap_or_default();
            originals.push(read(&format!("{folder}/OFL.txt"))?);
        }
        let split = |text: &str| -> (String, String) {
            let (notice, rest) = text.split_once('\n').unwrap_or((text, ""));
            (notice.trim().to_owned(), rest.to_owned())
        };
        let notices: Vec<String> = originals.iter().map(|text| split(text).0).collect();
        let text = format!(
            "{}\nModified by the Turevia project from the fonts above.\n{}",
            notices.join("\n"),
            split(&originals[0]).1
        );
        (notices, text)
    };
    fs::write(
        out.join(format!("{}-LICENSE.txt", family.file_name())),
        text,
    )?;
    Ok(notices.join(". "))
}
