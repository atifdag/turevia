//! Uygulamanın açılırken okuduğu ayarlar: kapı, veritabanının adresi, dosyaların yeri.\
//! The settings an app reads when it starts: the port, the address of the database, the place of the
//! files.
//!
//! Her ayar kodda bir kez tanımlanır: adı, açıklaması, türü ve varsayılanı. Değer komut satırından,
//! ortamdan, gizli bilgi hizmetinden veya ayar dosyasından gelir. Eksik ve yanlış değerlerin hepsi
//! birlikte, adıyla ve nedeniyle söylenir; uygulama yarım açılmaz.\
//! Every setting is defined once in the code: its name, explanation, type and default. The value
//! comes from the command line, the environment, a secret service or the settings file. All missing
//! and wrong values are told together, by name and with the reason; the app does not start halfway.
//!
//! # Bölümler / Parts
//! * [`Setting`] ve [`Read`]: bir ayarın tanımı ve okunabilen türler.\
//!   [`Setting`] and [`Read`]: the definition of a setting and the types that can be read.
//! * [`Reader`] ve [`Config`]: kaynakları okuyan ve okunmuş ayarlar.\
//!   [`Reader`] and [`Config`]: the one that reads the sources, and the settings that were read.
//! * [`Problems`]: kuran kişinin kendi dilinde gördüğü hatalar.\
//!   [`Problems`]: the mistakes, as the person installing the app sees them in their own language.
//! * [`Secret`]: hiçbir çıktıda görünmeyen değer.\
//!   [`Secret`]: a value that is not seen in any output.
//! * [`sample`]: bütün ayarları açıklamalarıyla taşıyan örnek dosya.\
//!   [`sample`]: a sample file with all the settings and their explanations.
//!
//! # Örnek / Example
//! ```
//! use turevia_config::{Reader, Secret, Setting};
//! use turevia_locale::Locale;
//!
//! const PORT: Setting<u16> =
//!     Setting::new("server.port", "The port the server listens on.").default("8080");
//! const ADDRESS: Setting<Secret> =
//!     Setting::new("database.address", "The address of the database.");
//!
//! // Gerçek uygulamada `environment("SHOP")` ve `command_line()` çağrılır.
//! // A real app calls `environment("SHOP")` and `command_line()`.
//! let variables = [("SHOP_DATABASE_ADDRESS".to_owned(), "sqlite:shop.db".to_owned())];
//! let config = Reader::new(&[&PORT, &ADDRESS])
//!     .file("shop.toml")
//!     .environment_from("SHOP", variables)
//!     .read()
//!     .unwrap_or_else(|problems| panic!("{}", problems.text(&Locale::ENGLISH)));
//!
//! assert_eq!(*config.get(&PORT), 8080);
//! assert_eq!(config.get(&ADDRESS).reveal(), "sqlite:shop.db");
//! ```

mod problem;
mod reader;
mod sample;
mod secret;
mod setting;
mod value;

pub use problem::{Place, Problem, Problems, Unknown};
pub use reader::{Config, Reader};
pub use sample::sample;
pub use secret::Secret;
pub use setting::{Define, Setting};
pub use value::{Expected, Read};
