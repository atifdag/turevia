use std::any::type_name;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::{fmt, fs};

use crate::setting::{About, Found, Held};
use crate::{Define, Expected, Place, Problem, Problems, Read, Setting, Unknown};

/// Ayar dosyasının yerini değiştiren seçenek; ayar adı olarak kullanılamaz.\
/// The option that changes the place of the settings file; it cannot be used as a setting name.
pub(crate) const CONFIG: &str = "config";

/// Gizli değeri taşıyan dosyanın yeri, ayarın adına bu ekle yazılır.\
/// The place of the file that holds a secret value is written with this ending on the name of the
/// setting.
pub(crate) const FILE: &str = "_file";

type Values = BTreeMap<String, (Found, Place)>;
type Vault<'a> = Box<dyn Fn(&str) -> Result<Option<String>, String> + 'a>;

/// Ayarları okuyan. Değer sırasıyla komut satırında, ortamda, gizli bilgi hizmetinde, ayar
/// dosyasında ve varsayılanda aranır; ilk bulunan geçerlidir.\
/// The one that reads the settings. A value is looked for on the command line, in the environment,
/// in the secret service, in the settings file and in the default, in this order; the first one
/// found is used.
pub struct Reader<'a> {
    settings: &'a [&'a dyn Define],
    prefix: Option<String>,
    environment: Vec<(String, String)>,
    arguments: Vec<String>,
    vault: Option<Vault<'a>>,
    file: Option<PathBuf>,
}

impl fmt::Debug for Reader<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reader")
            .field("file", &self.file)
            .finish_non_exhaustive()
    }
}

impl<'a> Reader<'a> {
    /// Uygulamanın bütün ayarlarıyla kurulur; hiçbir kaynak kendiliğinden okunmaz.\
    /// It is set up with all the settings of the app; no source is read by itself.
    ///
    /// # Panics
    ///
    /// İki ayarın adı karışabiliyorsa veya bir varsayılan kendi türüne uymuyorsa durur. Bu, kodun
    /// hatasıdır; uygulamanın ilk çalıştırılışında görülür.\
    /// Stops if the names of two settings can be mixed up or a default does not fit its own type.
    /// This is a mistake in the code and is seen the first time the app runs.
    #[must_use]
    pub fn new(settings: &'a [&'a dyn Define]) -> Self {
        let mut names: Vec<String> = vec![CONFIG.to_owned()];
        for setting in settings {
            let about = setting.about();
            names.push(about.name.to_owned());
            if about.secret {
                names.push(format!("{}{FILE}", about.name));
            }
            assert!(
                about.default.is_none() || setting.without().is_some(),
                "`{}` ayarının varsayılanı türüne uymuyor",
                about.name
            );
        }
        for (at, name) in names.iter().enumerate() {
            let same = |other: &String| {
                variable("", name) == variable("", other) || is_section(name, other)
            };
            let mut others = names.iter().enumerate();
            let clash = others.find(|(other, one)| *other != at && same(one));
            if let Some((_, other)) = clash {
                panic!("`{name}` ve `{other}` ayarlarının adları karışıyor");
            }
        }
        Self {
            settings,
            prefix: None,
            environment: Vec::new(),
            arguments: Vec::new(),
            vault: None,
            file: None,
        }
    }

    /// Ayar dosyası. Bu yerde dosya yoksa sorun sayılmaz; komut satırında `--config` veya ortamda
    /// `SHOP_CONFIG` ile başka bir yer verilirse o dosya bulunmalıdır.\
    /// The settings file. It is not a problem if there is no file at this place; if another place is
    /// given with `--config` on the command line or `SHOP_CONFIG` in the environment, that file must
    /// be there.
    #[must_use]
    pub fn file(mut self, place: impl Into<PathBuf>) -> Self {
        self.file = Some(place.into());
        self
    }

    /// Adı `SHOP_` ile başlayan ortam değişkenlerini okutur; `prefix`, alt çizgisiz baştır.\
    /// Has the environment variables whose names start with `SHOP_` read; `prefix` is the start
    /// without the underscore.
    #[must_use]
    pub fn environment(self, prefix: &str) -> Self {
        let text = |text: std::ffi::OsString| text.to_string_lossy().into_owned();
        let all = std::env::vars_os().map(|(name, value)| (text(name), text(value)));
        self.environment_from(prefix, all)
    }

    /// Ortam yerine verilen değişkenleri okutur; sınamada kullanılır.\
    /// Has the given variables read in place of the environment; it is used in tests.
    #[must_use]
    pub fn environment_from(
        mut self,
        prefix: &str,
        variables: impl IntoIterator<Item = (String, String)>,
    ) -> Self {
        let start = format!("{prefix}_");
        let own = variables.into_iter();
        self.environment = own.filter(|(name, _)| name.starts_with(&start)).collect();
        self.prefix = Some(prefix.to_owned());
        self
    }

    /// Komut satırını okutur: `--server.port 8080` veya `--server.port=8080`.\
    /// Has the command line read: `--server.port 8080` or `--server.port=8080`.
    #[must_use]
    pub fn command_line(self) -> Self {
        let all = std::env::args_os().skip(1);
        self.command_line_from(all.map(|text| text.to_string_lossy().into_owned()))
    }

    /// Komut satırı yerine verilen sözleri okutur; sınamada kullanılır.\
    /// Has the given words read in place of the command line; it is used in tests.
    #[must_use]
    pub fn command_line_from(mut self, words: impl IntoIterator<Item = String>) -> Self {
        self.arguments = words.into_iter().collect();
        self
    }

    /// Gizli bilgi hizmetini bağlar. Komut satırında ve ortamda bulunmayan her gizli ayar için adı
    /// sorulur; hizmette yoksa `None`, hizmete ulaşılamıyorsa nedeni döner.\
    /// Connects a secret service. It is asked by name for every secret setting that is not in the
    /// environment; it returns `None` if the service does not have it and the reason if the service
    /// cannot be reached.
    #[must_use]
    pub fn vault(mut self, ask: impl Fn(&str) -> Result<Option<String>, String> + 'a) -> Self {
        self.vault = Some(Box::new(ask));
        self
    }

    /// Kaynakları okur ve bütün ayarları denetler.\
    /// Reads the sources and checks all the settings.
    ///
    /// # Errors
    ///
    /// Eksik, yanlış veya okunamayan her şeyi birlikte verir.\
    /// Gives everything that is missing, wrong or cannot be read together.
    pub fn read(self) -> Result<Config, Problems> {
        let abouts: Vec<About> = self.settings.iter().map(|one| one.about()).collect();
        let mut unknown = Vec::new();
        let mut problems = Vec::new();

        let (arguments, rest) = self.on_command_line(&abouts, &mut unknown);
        let environment = self.in_environment(&abouts, &mut unknown);
        let file = self.in_file(
            &arguments,
            &environment,
            &abouts,
            &mut unknown,
            &mut problems,
        );

        let mut values: HashMap<&'static str, Held> = HashMap::new();
        for (setting, about) in self.settings.iter().zip(&abouts) {
            let found = match self.find(about, [&arguments, &environment, &file]) {
                Ok(found) => found,
                Err(problem) => {
                    problems.push(*problem);
                    continue;
                }
            };
            // Örnek dosyada boş duran zorunlu satır doldurulmamışsa değer verilmemiş sayılır.
            // A required line that is empty in the sample file counts as not given until it is
            // filled in.
            let empty = |found: &Found| matches!(found, Found::One(text) if text.is_empty());
            let found = found.filter(|(found, _)| !(about.required && empty(found)));
            let Some((found, place)) = found else {
                match setting.without() {
                    Some(value) => {
                        values.insert(about.name, value);
                    }
                    None => problems.push(Problem::Missing {
                        name: about.name.to_owned(),
                    }),
                }
                continue;
            };
            if let Some(value) = setting.take(&found) {
                values.insert(about.name, value);
            } else {
                problems.push(Problem::Wrong {
                    name: about.name.to_owned(),
                    found: (!about.secret).then(|| match found {
                        Found::One(text) => text,
                        Found::Many(items) => items.join(", "),
                    }),
                    expected: about.expected.clone(),
                    place,
                });
            }
        }
        if problems.is_empty() {
            Ok(Config {
                values,
                unknown,
                rest,
            })
        } else {
            Err(Problems(problems))
        }
    }

    /// Ayarın ilk bulunduğu yer: komut satırı, ortam, gizli bilgi hizmeti, dosya.\
    /// The first place where the setting is found: command line, environment, secret service, file.
    fn find(
        &self,
        about: &About,
        [arguments, environment, file]: [&Values; 3],
    ) -> Result<Option<(Found, Place)>, Box<Problem>> {
        let name = about.name;
        if about.secret && arguments.contains_key(name) {
            return Err(Box::new(Problem::SecretOnCommandLine {
                name: name.to_owned(),
            }));
        }
        for source in [arguments, environment] {
            if let Some(found) = held(about, source)? {
                return Ok(Some(found));
            }
        }
        if let Some(vault) = self.vault.as_ref().filter(|_| about.secret) {
            let place = Place::Service;
            match vault(name) {
                Ok(Some(text)) => return Ok(Some((Found::One(text), place))),
                Ok(None) => {}
                Err(reason) => return Err(Box::new(Problem::Unreadable { place, reason })),
            }
        }
        held(about, file)
    }

    fn on_command_line(
        &self,
        abouts: &[About],
        unknown: &mut Vec<Unknown>,
    ) -> (Values, Vec<String>) {
        let (mut values, mut rest) = (Values::new(), Vec::new());
        let mut words = self.arguments.iter().cloned().peekable();
        while let Some(word) = words.next() {
            let Some(option) = word.strip_prefix("--") else {
                rest.push(word);
                continue;
            };
            if option.is_empty() {
                // Tek başına `--`, seçeneklerin bittiğini söyler.
                // A lone `--` says that the options are over.
                rest.extend(words);
                break;
            }
            let (name, value) = match option.split_once('=') {
                Some((name, value)) => (name, Some(value.to_owned())),
                None => (option, None),
            };
            if !is_known(abouts, name) {
                unknown.push(Unknown {
                    name: name.to_owned(),
                    place: Place::CommandLine,
                });
                continue;
            }
            let flag = abouts
                .iter()
                .any(|about| about.name == name && about.expected == Expected::YesNo);
            let value = value.or_else(|| {
                // `--debug` tek başına “doğru” demektir.
                // `--debug` on its own means “true”.
                let next = |next: &String| !next.starts_with("--");
                let yes_no = |next: &String| matches!(next.as_str(), "true" | "false");
                if flag {
                    Some(words.next_if(yes_no).unwrap_or_else(|| "true".to_owned()))
                } else {
                    words.next_if(next)
                }
            });
            let found = Found::One(value.unwrap_or_default());
            values.insert(name.to_owned(), (found, Place::CommandLine));
        }
        (values, rest)
    }

    fn in_environment(&self, abouts: &[About], unknown: &mut Vec<Unknown>) -> Values {
        let Some(prefix) = &self.prefix else {
            return Values::new();
        };
        let mut names = HashMap::new();
        names.insert(variable(prefix, CONFIG), CONFIG.to_owned());
        for about in abouts {
            names.insert(variable(prefix, about.name), about.name.to_owned());
            if about.secret {
                let name = format!("{}{FILE}", about.name);
                names.insert(variable(prefix, &name), name);
            }
        }
        let mut values = Values::new();
        for (name, value) in &self.environment {
            let place = Place::Environment(name.clone());
            if let Some(setting) = names.get(name) {
                values.insert(setting.clone(), (Found::One(value.clone()), place));
            } else {
                unknown.push(Unknown {
                    name: name.clone(),
                    place,
                });
            }
        }
        values
    }

    fn in_file(
        &self,
        arguments: &Values,
        environment: &Values,
        abouts: &[About],
        unknown: &mut Vec<Unknown>,
        problems: &mut Vec<Problem>,
    ) -> Values {
        let asked = arguments.get(CONFIG).or_else(|| environment.get(CONFIG));
        let (path, must) = match (asked, &self.file) {
            (Some((Found::One(path), _)), _) => (PathBuf::from(path), true),
            (_, Some(path)) => (path.clone(), false),
            _ => return Values::new(),
        };
        let place = Place::File(path.display().to_string());
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if !must && error.kind() == std::io::ErrorKind::NotFound => {
                return Values::new();
            }
            Err(error) => {
                let reason = error.to_string();
                problems.push(Problem::Unreadable { place, reason });
                return Values::new();
            }
        };
        let table = match text.parse::<toml::Table>() {
            Ok(table) => table,
            Err(error) => {
                let at = error.span().map_or(0, |span| span.start.min(text.len()));
                let line = text.as_bytes()[..at].iter().filter(|sign| **sign == b'\n');
                problems.push(Problem::Broken {
                    place,
                    line: line.count() + 1,
                    reason: error.message().to_owned(),
                });
                return Values::new();
            }
        };
        let mut values = Values::new();
        let folder = path.parent().unwrap_or_else(|| Path::new(""));
        for (name, found) in flat(table) {
            if !is_known(abouts, &name) || name == CONFIG {
                unknown.push(Unknown {
                    name,
                    place: place.clone(),
                });
                continue;
            }
            // Gizli dosyanın yeri, ayar dosyasının bulunduğu klasöre göre okunur.
            // The place of the secret file is read relative to the folder of the settings file.
            let found = match found {
                Found::One(text) if !text.is_empty() && is_secret_file(abouts, &name) => {
                    Found::One(folder.join(text).display().to_string())
                }
                found => found,
            };
            values.insert(name, (found, place.clone()));
        }
        values
    }
}

/// Kaynaktaki değer; gizli ayarda, yoksa yeri verilen dosyanın içi.\
/// The value in the source; for a secret setting without one, the content of the file whose place
/// is given.
fn held(about: &About, source: &Values) -> Result<Option<(Found, Place)>, Box<Problem>> {
    if let Some(found) = source.get(about.name) {
        return Ok(Some(found.clone()));
    }
    let Some((Found::One(path), _)) = source.get(&format!("{}{FILE}", about.name)) else {
        return Ok(None);
    };
    if path.is_empty() {
        return Ok(None);
    }
    let place = Place::File(path.clone());
    match fs::read_to_string(path) {
        // Dosyanın sonundaki satır sonu değere girmez.
        // The line end at the end of the file is not part of the value.
        Ok(text) => {
            let text = text.strip_suffix('\n').unwrap_or(&text);
            let text = text.strip_suffix('\r').unwrap_or(text);
            Ok(Some((Found::One(text.to_owned()), place)))
        }
        Err(error) => Err(Box::new(Problem::Unreadable {
            place,
            reason: error.to_string(),
        })),
    }
}

fn is_secret_file(abouts: &[About], name: &str) -> bool {
    let own = name.strip_suffix(FILE);
    let mut secrets = abouts.iter().filter(|about| about.secret);
    own.is_some_and(|own| secrets.any(|about| about.name == own))
}

fn is_known(abouts: &[About], name: &str) -> bool {
    name == CONFIG || abouts.iter().any(|about| about.name == name) || is_secret_file(abouts, name)
}

/// Ayarın ortamdaki adı.\
/// The name of the setting in the environment.
pub(crate) fn variable(prefix: &str, name: &str) -> String {
    let name = name.to_ascii_uppercase().replace('.', "_");
    format!("{prefix}_{name}")
}

/// `database`, `database.address` ayarının bölümüyse iki ad ayar dosyasında birlikte bulunamaz.\
/// If `database` is the section of `database.address`, the two names cannot be in a settings file
/// together.
fn is_section(name: &str, other: &str) -> bool {
    let rest = other.strip_prefix(name);
    rest.is_some_and(|rest| rest.starts_with('.'))
}

/// Ayar dosyasının bölümlerini noktalı adlara açar.\
/// Opens the sections of the settings file into names with dots.
fn flat(table: toml::Table) -> Vec<(String, Found)> {
    let mut all = Vec::new();
    for (name, value) in table {
        match value {
            toml::Value::Table(inside) => {
                let inside = flat(inside).into_iter();
                all.extend(inside.map(|(rest, found)| (format!("{name}.{rest}"), found)));
            }
            toml::Value::Array(items) => {
                all.push((name, Found::Many(items.into_iter().map(text).collect())));
            }
            value => all.push((name, Found::One(text(value)))),
        }
    }
    all
}

fn text(value: toml::Value) -> String {
    match value {
        toml::Value::String(text) => text,
        toml::Value::Integer(number) => number.to_string(),
        toml::Value::Float(number) => number.to_string(),
        toml::Value::Boolean(on) => on.to_string(),
        toml::Value::Datetime(moment) => moment.to_string(),
        // Listenin içindeki liste ve bölüm hiçbir türe uymaz.
        // A list or a section inside a list fits no type.
        toml::Value::Array(_) | toml::Value::Table(_) => String::new(),
    }
}

/// Okunmuş ayarlar.\
/// The settings that were read.
pub struct Config {
    values: HashMap<&'static str, Held>,
    unknown: Vec<Unknown>,
    rest: Vec<String>,
}

/// Değerler yazılmaz, yalnız ayar sayısı görünür.\
/// The values are not written; only the number of settings is seen.
impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("settings", &self.values.len())
            .finish_non_exhaustive()
    }
}

impl Config {
    /// Ayarın değeri.\
    /// The value of the setting.
    ///
    /// # Panics
    ///
    /// Ayar [`Reader::new`] listesinde yoksa durur.\
    /// Stops if the setting is not in the list of [`Reader::new`].
    #[must_use]
    pub fn get<T: Read>(&self, setting: &Setting<T>) -> &T {
        let value = self.values.get(setting.name());
        value
            .and_then(|value| value.downcast_ref())
            .unwrap_or_else(|| {
                let (name, kind) = (setting.name(), type_name::<T>());
                panic!("`{name}` ayarı okunanlar arasında {kind} türüyle yok")
            })
    }

    /// Hiçbir ayara uymayan adlar. Uygulama bunları uyarı olarak yazar; çoğu kez yazım hatasıdır.\
    /// The names that fit no setting. The app writes them as warnings; most of them are typing
    /// mistakes.
    #[must_use]
    pub fn unknown(&self) -> &[Unknown] {
        &self.unknown
    }

    /// Komut satırında ayar olmayan sözler: uygulamanın kendi komutları.\
    /// The words on the command line that are not settings: the app's own commands.
    #[must_use]
    pub fn rest(&self) -> &[String] {
        &self.rest
    }
}
