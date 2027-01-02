use std::fmt;

use tracing::level_filters::LevelFilter;
use tracing::{Level, Metadata};
use turevia_config::{Expected, Read};

/// Günlüğün ayrıntı düzeyi: genel düzey ve istenen modüllerin kendi düzeyi.\
/// How detailed the log is: the general level and the own level of the modules asked for.
///
/// Yazımı `info, shop::orders=debug, hyper=warn` biçimindedir. Modül, kodun yoludur ve altındaki
/// yolları da kapsar; en uzun uyan yol geçerlidir. Düzeyler `off`, `error`, `warn`, `info`, `debug`
/// ve `trace` olur.\
/// It is written like `info, shop::orders=debug, hyper=warn`. A module is a path in the code and
/// covers the paths below it; the longest matching path is used. The levels are `off`, `error`,
/// `warn`, `info`, `debug` and `trace`.
///
/// ```
/// use turevia_config::Read;
/// use turevia_log::Levels;
///
/// let levels = Levels::read("info, shop::orders=debug").unwrap();
/// assert_eq!(levels.to_string(), "info, shop::orders=debug");
/// assert!(Levels::read("loud").is_none());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Levels {
    general: LevelFilter,
    modules: Vec<(String, LevelFilter)>,
}

/// `info`: çalışmayı ve hataları anlatır, ayrıntıyı yazmaz.\
/// `info`: tells how the app runs and its errors, without the details.
impl Default for Levels {
    fn default() -> Self {
        Self::new(LevelFilter::INFO)
    }
}

impl Levels {
    /// Bütün kod için tek düzey.\
    /// One level for all the code.
    #[must_use]
    pub const fn new(general: LevelFilter) -> Self {
        Self {
            general,
            modules: Vec::new(),
        }
    }

    /// Bir modülün düzeyini değiştirir.\
    /// Changes the level of a module.
    #[must_use]
    pub fn module(mut self, path: impl Into<String>, level: LevelFilter) -> Self {
        let path = path.into();
        self.modules.retain(|(own, _)| *own != path);
        self.modules.push((path, level));
        self
    }

    pub(crate) fn allows(&self, metadata: &Metadata<'_>) -> bool {
        self.of(metadata.target()) >= *metadata.level()
    }

    fn of(&self, path: &str) -> LevelFilter {
        let inside = |own: &str| {
            let rest = path.strip_prefix(own);
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
        };
        let fitting = self.modules.iter().filter(|(own, _)| inside(own));
        fitting
            .max_by_key(|(own, _)| own.len())
            .map_or(self.general, |(_, level)| *level)
    }

    /// Herhangi bir modülün istediği en ayrıntılı düzey.\
    /// The most detailed level that any module asks for.
    pub(crate) fn most(&self) -> LevelFilter {
        let modules = self.modules.iter().map(|(_, level)| *level);
        modules.fold(self.general, LevelFilter::max)
    }
}

impl fmt::Display for Levels {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.general)?;
        for (path, level) in &self.modules {
            write!(f, ", {path}={level}")?;
        }
        Ok(())
    }
}

impl Read for Levels {
    fn expected() -> Expected {
        let names = ["off", "error", "warn", "info", "debug", "trace"];
        let mut names: Vec<_> = names.iter().map(|name| (*name).to_owned()).collect();
        names.push("info, shop::orders=debug".to_owned());
        Expected::Choice(names)
    }

    fn read(text: &str) -> Option<Self> {
        let mut levels = None;
        let mut modules = Vec::new();
        for part in text.split(',').map(str::trim) {
            match part.split_once('=') {
                Some((path, level)) if !path.trim().is_empty() => {
                    modules.push((path.trim().to_owned(), filter(level.trim())?));
                }
                Some(_) => return None,
                None if levels.is_none() => levels = Some(filter(part)?),
                None => return None,
            }
        }
        let start = Self::new(levels.unwrap_or(LevelFilter::INFO));
        let add = |levels: Self, (path, level)| levels.module(path, level);
        Some(modules.into_iter().fold(start, add))
    }
}

fn filter(name: &str) -> Option<LevelFilter> {
    Some(match name {
        "off" => LevelFilter::OFF,
        "error" => LevelFilter::ERROR,
        "warn" => LevelFilter::WARN,
        "info" => LevelFilter::INFO,
        "debug" => LevelFilter::DEBUG,
        "trace" => LevelFilter::TRACE,
        _ => return None,
    })
}

/// Düzeyin günlükteki adı.\
/// The name of the level in the log.
pub(crate) const fn name(level: Level) -> &'static str {
    match level {
        Level::ERROR => "ERROR",
        Level::WARN => "WARN",
        Level::INFO => "INFO",
        Level::DEBUG => "DEBUG",
        Level::TRACE => "TRACE",
    }
}
