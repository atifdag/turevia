use std::fmt::Write;

use turevia_locale::{Locale, fill};
use turevia_messages::SetupWords;

use crate::reader::{FILE, variable};
use crate::setting::About;
use crate::{Define, Expected};

/// Bütün ayarları açıklamalarıyla taşıyan örnek ayar dosyası. Varsayılanı olan satırlar kapalı,
/// zorunlu olanlar boş ve açık yazılır. `prefix`, ortam değişkenlerinin başıdır.\
/// A sample settings file with all the settings and their explanations. The lines with a default are
/// turned off; the required ones are empty and on. `prefix` is the start of the environment
/// variables.
///
/// ```
/// use turevia_config::{Secret, Setting, sample};
/// use turevia_locale::Locale;
///
/// const PORT: Setting<u16> =
///     Setting::new("server.port", "The port the server listens on.").default("8080");
/// const ADDRESS: Setting<Secret> =
///     Setting::new("database.address", "The address of the database.");
///
/// let text = sample(&[&PORT, &ADDRESS], "SHOP", &Locale::ENGLISH);
/// assert!(text.contains("# port = 8080"));
/// assert!(text.contains("address_file = \"\""));
/// ```
#[must_use]
pub fn sample(settings: &[&dyn Define], prefix: &str, locale: &Locale) -> String {
    let words = SetupWords::of(locale);
    let mut out = format!("# {}\n", words.sample_heading);
    let mut abouts: Vec<_> = settings.iter().map(|setting| setting.about()).collect();
    // Bölümsüz ayarlar başta durur; yoksa önceki bölümün içinde sayılırlardı.
    // The settings without a section come first; otherwise they would count as part of the section
    // before.
    abouts.sort_by_key(|about| about.name.contains('.'));
    let mut sections: Vec<(&str, Vec<&About>)> = Vec::new();
    for about in &abouts {
        let section = about
            .name
            .rsplit_once('.')
            .map_or("", |(section, _)| section);
        match sections.iter_mut().find(|(name, _)| *name == section) {
            Some((_, all)) => all.push(about),
            None => sections.push((section, vec![about])),
        }
    }
    for (section, abouts) in sections {
        if !section.is_empty() {
            let _ = write!(out, "\n[{section}]\n");
        }
        for about in abouts {
            write_setting(&mut out, about, prefix, locale);
        }
    }
    out
}

fn write_setting(out: &mut String, about: &About, prefix: &str, locale: &Locale) {
    let words = SetupWords::of(locale);
    let name = about.name.rsplit('.').next().unwrap_or(about.name);
    out.push('\n');
    for line in about.text.lines() {
        let _ = writeln!(out, "# {line}");
    }
    let expected = about.expected.text(locale).into();
    let mut note = fill(words.sample_expected, locale, &[("expected", expected)]);
    if about.required {
        note = format!("{} {note}", words.sample_required);
    }
    let _ = writeln!(out, "# {note}");
    let mark = if about.required { "" } else { "# " };
    if about.secret {
        let file = format!("{name}{FILE}");
        let values = [
            ("name", variable(prefix, about.name).into()),
            ("file", file.as_str().into()),
        ];
        let _ = writeln!(out, "# {}", fill(words.sample_secret, locale, &values));
        let _ = writeln!(out, "{mark}{file} = \"\"");
        return;
    }
    let default = about.default.unwrap_or_default();
    let plain = matches!(about.expected, Expected::Number(..) | Expected::YesNo);
    let value = if plain && !default.is_empty() && !default.contains(',') {
        default.to_owned()
    } else {
        quoted(default)
    };
    let _ = writeln!(out, "{mark}{name} = {value}");
}

/// Yazıyı ayar dosyasının tırnaklı yazımına çevirir.\
/// Turns text into the quoted form of the settings file.
fn quoted(text: &str) -> String {
    let text = text.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{}\"", text.replace('\n', "\\n").replace('\t', "\\t"))
}
