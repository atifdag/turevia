//! Yazı tipi aileleri ve kaynaklarının adresleri.
//! The font families and the addresses of their sources.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{Result, Style};

macro_rules! google {
    ($path:literal) => {
        concat!(
            "https://raw.githubusercontent.com/google/fonts/",
            "d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/",
            $path
        )
    };
}

// Noto'nun bu sürümü Apache lisanslıdır; sonrakilerin lisansı Heros ile aynı dosyada birleşemez.
// This version of Noto has the Apache license; the license of later ones cannot be combined with
// Heros in one file.
macro_rules! kufi {
    ($file:literal) => {
        concat!(
            "https://raw.githubusercontent.com/notofonts/noto-fonts/v2015-06-30/unhinted/",
            $file
        )
    };
}

/// Bir kaynağın adresleri. Tek dosyada bütün kalınlıklar varsa ikisi aynıdır.
/// The addresses of a source. Both are the same if one file has all weights.
pub struct Source {
    regular: &'static str,
    strong: &'static str,
}

impl Source {
    const fn variable(url: &'static str) -> Self {
        Self {
            regular: url,
            strong: url,
        }
    }

    pub fn url(&self, style: Style) -> &'static str {
        match style {
            Style::Regular => self.regular,
            Style::SemiBold => self.strong,
        }
    }
}

pub struct Family {
    pub name: &'static str,
    pub latin: Source,
    pub arabic: Source,
    pub license: &'static str,
    /// Latin kaynağında ₺ yoktur; işaret burada çizilir.
    /// The Latin source has no ₺; the sign is drawn here.
    pub draws_lira: bool,
}

impl Family {
    pub fn file_name(&self) -> String {
        self.name.replace(' ', "")
    }
}

pub const FAMILIES: [Family; 2] = [
    Family {
        name: "Turevia Sans",
        // Heros'un yarı kalını yoktur; vurgu, tasarımcısının çizdiği kalınla yazılır.
        // Heros has no semibold; emphasis is written with the bold its designer drew.
        latin: Source {
            regular: "https://mirrors.ctan.org/fonts/tex-gyre/opentype/texgyreheros-regular.otf",
            strong: "https://mirrors.ctan.org/fonts/tex-gyre/opentype/texgyreheros-bold.otf",
        },
        arabic: Source {
            regular: kufi!("NotoKufiArabic-Regular.ttf"),
            strong: kufi!("NotoKufiArabic-Bold.ttf"),
        },
        license: "GUST Font License (LPPL 1.3c) and Apache License 2.0",
        draws_lira: true,
    },
    Family {
        name: "Turevia Serif",
        latin: Source::variable(google!("sourceserif4/SourceSerif4[opsz,wght].ttf")),
        arabic: Source::variable(google!("notonaskharabic/NotoNaskhArabic[wght].ttf")),
        license: "SIL Open Font License 1.1",
        draws_lira: false,
    },
];

/// Dosyayı bir kez indirir; sonraki üretim inen dosyayı kullanır.
/// Downloads the file once; the next build uses the downloaded file.
pub fn download(folder: &Path, url: &str) -> Result<PathBuf> {
    let file = folder.join(file_name(url));
    if file.is_file() {
        return Ok(file);
    }
    println!("> {url}");
    // Yarım inen dosya sonraki üretimde kullanılmasın diye ad en son verilir.
    // The name is given last, so that a half downloaded file is not used by the next build.
    let partial = file.with_extension("part");
    let status = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--output",
        ])
        .arg(&partial)
        .arg(encoded(url))
        .status()
        .map_err(|error| format!("curl çalışmadı: {error}"))?;
    if !status.success() {
        return Err(format!("İndirilemedi: {url}").into());
    }
    std::fs::rename(partial, &file)?;
    Ok(file)
}

/// Adresin son klasörü ve dosya adı; aynı adlı lisans dosyaları karışmaz.
/// The last folder and the file name of the address; license files of the same name do not mix.
fn file_name(url: &str) -> String {
    let mut parts = url.rsplitn(3, '/');
    let (file, folder) = (parts.next(), parts.next());
    format!(
        "{}-{}",
        folder.unwrap_or_default(),
        file.unwrap_or_default()
    )
}

fn encoded(url: &str) -> String {
    url.replace('[', "%5B")
        .replace(']', "%5D")
        .replace(',', "%2C")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: indirme adresinden dosya adının ve geçerli isteğin çıkması. Niçin: köşeli ayraç
    /// adreste olduğu gibi giderse sunucu isteği geri çevirir. Nasıl: ayraçlı bir yazı tipi adresi
    /// verilir.
    /// What: a download address gives a file name and a valid request. Why: the server refuses a
    /// request with bare square brackets in its address. How: a font address with brackets is
    /// given.
    #[test]
    fn an_address_gives_a_file_name_and_a_valid_request() {
        let url = google!("sourceserif4/SourceSerif4[opsz,wght].ttf");
        assert_eq!(file_name(url), "sourceserif4-SourceSerif4[opsz,wght].ttf");
        assert!(encoded(url).ends_with("/SourceSerif4%5Bopsz%2Cwght%5D.ttf"));
    }
}
