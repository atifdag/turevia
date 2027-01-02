use std::{error, fmt};

use turevia_locale::{Locale, Value, fill};
use turevia_messages::SetupWords;

use crate::Expected;

/// Değerin bulunduğu yer.\
/// The place where the value was found.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Place {
    /// Komut satırı.\
    /// The command line.
    CommandLine,
    /// Bu addaki ortam değişkeni.\
    /// The environment variable with this name.
    Environment(String),
    /// Bu yerdeki dosya.\
    /// The file at this place.
    File(String),
    /// Uygulamanın bağladığı gizli bilgi hizmeti.\
    /// The secret service the app has connected.
    Service,
}

impl Place {
    fn text(&self, locale: &Locale) -> String {
        let words = SetupWords::of(locale);
        let named = |text, name: &String| fill(text, locale, &[("name", name.as_str().into())]);
        match self {
            Self::CommandLine => words.command_line.to_owned(),
            Self::Environment(name) => named(words.environment, name),
            Self::File(name) => named(words.file, name),
            Self::Service => words.service.to_owned(),
        }
    }
}

/// Uygulamanın açılmasını engelleyen bir ayar hatası.\
/// A mistake in the settings that stops the app from starting.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// Zorunlu ayar hiçbir yerde verilmemiş.\
    /// A required setting is not given anywhere.
    Missing {
        /// Ayarın adı.\
        /// The name of the setting.
        name: String,
    },
    /// Değer türüne uymuyor.\
    /// The value does not fit its type.
    Wrong {
        /// Ayarın adı.\
        /// The name of the setting.
        name: String,
        /// Bulunan değer; gizliyse `None`.\
        /// The value found; `None` if it is secret.
        found: Option<String>,
        /// Beklenen.\
        /// What is expected.
        expected: Expected,
        /// Bulunduğu yer.\
        /// Where it was found.
        place: Place,
    },
    /// Gizli değer, bilgisayarın öteki kullanıcılarının görebildiği komut satırında verilmiş.\
    /// A secret value is given on the command line, which other users of the computer can see.
    SecretOnCommandLine {
        /// Ayarın adı.\
        /// The name of the setting.
        name: String,
    },
    /// Dosya veya gizli bilgi hizmeti okunamadı.\
    /// A file or the secret service could not be read.
    Unreadable {
        /// Okunamayan yer.\
        /// The place that could not be read.
        place: Place,
        /// Sistemin verdiği neden.\
        /// The reason the system gave.
        reason: String,
    },
    /// Ayar dosyasının yazımı bozuk. Satırın kendisi yazılmaz; gizli değer taşıyor olabilir.\
    /// The settings file is not written correctly. The line itself is not shown; it may carry a
    /// secret value.
    Broken {
        /// Dosya.\
        /// The file.
        place: Place,
        /// Bozuk satırın sırası; ilki 1'dir.\
        /// The number of the broken line; the first one is 1.
        line: usize,
        /// Okuyanın verdiği neden.\
        /// The reason given by the reader.
        reason: String,
    },
}

impl Problem {
    /// Kullanıcının dilinde cümlesi.\
    /// Its sentence in the language of the user.
    #[must_use]
    pub fn text(&self, locale: &Locale) -> String {
        let words = SetupWords::of(locale);
        let fill = |text, values: &[(&str, Value)]| fill(text, locale, values);
        match self {
            Self::Missing { name } => fill(words.missing, &[("name", name.as_str().into())]),
            Self::Wrong {
                name,
                found,
                expected,
                place,
            } => {
                let text = match found {
                    Some(_) => words.wrong,
                    None => words.wrong_secret,
                };
                let values = [
                    ("name", name.as_str().into()),
                    ("found", found.as_deref().unwrap_or_default().into()),
                    ("expected", expected.text(locale).into()),
                    ("place", place.text(locale).into()),
                ];
                fill(text, &values)
            }
            Self::SecretOnCommandLine { name } => fill(
                words.secret_on_command_line,
                &[("name", name.as_str().into())],
            ),
            Self::Unreadable { place, reason } => {
                let place = place.text(locale).into();
                let values = [("place", place), ("reason", reason.as_str().into())];
                fill(words.unreadable, &values)
            }
            Self::Broken {
                place,
                line,
                reason,
            } => {
                let values = [
                    ("place", place.text(locale).into()),
                    ("line", line.to_string().into()),
                    ("reason", reason.as_str().into()),
                ];
                fill(words.broken_file, &values)
            }
        }
    }
}

impl Expected {
    /// Cümlenin içinde geçen adı.\
    /// Its name as used inside a sentence.
    pub(crate) fn text(&self, locale: &Locale) -> String {
        let words = SetupWords::of(locale);
        match self {
            Self::Text => words.expect_text.to_owned(),
            Self::YesNo => words.expect_yes_no.to_owned(),
            Self::Duration => words.expect_duration.to_owned(),
            Self::Number(least, most) => {
                let (least, most) = (least.to_string(), most.to_string());
                let values = [("least", least.into()), ("most", most.into())];
                fill(words.expect_range, locale, &values)
            }
            Self::Choice(all) => {
                let values = [("choices", all.join(", ").into())];
                fill(words.expect_choice, locale, &values)
            }
        }
    }
}

/// Ayarlardaki hataların hepsi. Kuran kişi tek açılışta hepsini görür.\
/// All the mistakes in the settings. The person installing the app sees all of them at one start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problems(pub(crate) Vec<Problem>);

impl Problems {
    /// Hatalar, ayarların tanımlandığı sırayla.\
    /// The mistakes, in the order the settings are defined.
    #[must_use]
    pub fn all(&self) -> &[Problem] {
        &self.0
    }

    /// Ekrana yazılacak metin: başlık ve satır başına bir hata.\
    /// The text to write on the screen: a heading and one mistake on each line.
    #[must_use]
    pub fn text(&self, locale: &Locale) -> String {
        let mut text = SetupWords::of(locale).failed.to_owned();
        for problem in &self.0 {
            text.push_str("\n  ");
            text.push_str(&problem.text(locale));
        }
        text
    }
}

/// Günlük için kısa yazım; kullanıcıya [`Problems::text`] gösterilir.\
/// A short form for a log; the user is shown [`Problems::text`].
impl fmt::Display for Problems {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("wrong_settings")?;
        for problem in &self.0 {
            let (kind, name) = match problem {
                Problem::Missing { name } => ("missing", name.as_str()),
                Problem::Wrong { name, .. } => ("wrong", name.as_str()),
                Problem::SecretOnCommandLine { name } => ("secret_on_command_line", name.as_str()),
                Problem::Unreadable { .. } => ("unreadable", ""),
                Problem::Broken { .. } => ("broken_file", ""),
            };
            write!(f, " {kind}:{name}")?;
        }
        Ok(())
    }
}

impl error::Error for Problems {}

/// Hiçbir ayara uymayan ad. Uygulama açılır, ad yok sayılır.\
/// A name that fits no setting. The app starts and the name is ignored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unknown {
    /// Yazılan ad.\
    /// The name written.
    pub name: String,
    /// Bulunduğu yer.\
    /// Where it was found.
    pub place: Place,
}

impl Unknown {
    /// Uyarı cümlesi.\
    /// The sentence of the warning.
    #[must_use]
    pub fn text(&self, locale: &Locale) -> String {
        let place = self.place.text(locale).into();
        let values = [("name", self.name.as_str().into()), ("place", place)];
        fill(SetupWords::of(locale).unknown, locale, &values)
    }
}
