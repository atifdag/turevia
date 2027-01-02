use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use etcetera::base_strategy::{BaseStrategy, choose_native_strategy};
use turevia_shell::Store;

const END: &str = ".txt";

/// Kullanıcının ayar klasöründe duran kayıtlar; her kayıt ayrı bir dosyadır.\
/// Records in the settings folder of the user; each record is a file of its own.
///
/// Klasör, sistemin uygulamalara ayırdığı yerdedir ve ilk yazmada açılır: Windows'ta kullanıcının
/// dolaşan uygulama verileri, macOS'ta kullanıcının kitaplığındaki uygulama desteği, Linux'ta
/// `$XDG_CONFIG_HOME` veya `~/.config`. Dosya yazılamazsa kayıt program kapanana kadar geçerli
/// kalır.\
/// The folder is in the place the system gives to apps and is made at the first write: the roaming
/// app data of the user on Windows, the app support folder in the user's library on macOS,
/// `$XDG_CONFIG_HOME` or `~/.config` on Linux. If the file cannot be written, the record lasts until
/// the program closes.
///
/// ```no_run
/// use turevia_data::Table;
/// use turevia_desktop::FileStore;
/// use turevia_shell::{Preferences, Store};
/// use turevia_theme::Theme;
///
/// // Program açılırken okunur.
/// // Read when the program starts.
/// fn open(table: &mut Table) -> (FileStore, Preferences) {
///     let store = FileStore::new("my-app");
///     if let Some(layout) = store.read("customers") {
///         table.set_layout(&layout);
///     }
///     let chosen = Preferences::read(&store, &Theme::ALL);
///     (store, chosen)
/// }
///
/// // Tablo değişince yazılır; düzen aynıysa dosyaya dokunulmaz.
/// // Written when the table changes; the file is not touched if the layout is the same.
/// fn changed(store: &FileStore, table: &Table) {
///     store.write("customers", Some(&table.layout()));
/// }
/// ```
#[derive(Debug)]
pub struct FileStore {
    folder: Option<PathBuf>,
    /// Okunan ve yazılan kayıtlar; aynı yazı ikinci kez yazılmaz.\
    /// The records read and written; the same text is not written a second time.
    known: Mutex<HashMap<String, Option<String>>>,
}

impl FileStore {
    /// Uygulamanın ayar klasöründeki yer. `app`, klasörün adıdır ve sonradan değişmemelidir.\
    /// The place in the settings folder of the app. `app` is the name of the folder and must not
    /// change later.
    #[must_use]
    pub fn new(app: &str) -> Self {
        Self::with(settings_folder().map(|folder| folder.join(app)))
    }

    /// Uygulamanın seçtiği klasör.\
    /// A folder the app chooses.
    #[must_use]
    pub fn at(folder: impl Into<PathBuf>) -> Self {
        Self::with(Some(folder.into()))
    }

    fn with(folder: Option<PathBuf>) -> Self {
        Self {
            folder,
            known: Mutex::default(),
        }
    }
}

impl Store for FileStore {
    fn read(&self, name: &str) -> Option<String> {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(text) = known.get(name) {
            return text.clone();
        }
        let file = self.folder.as_ref()?.join(file_name(name));
        let text = fs::read_to_string(file).ok();
        known.insert(name.to_owned(), text.clone());
        text
    }

    fn write(&self, name: &str, text: Option<&str>) {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let text = text.map(str::to_owned);
        if known.get(name) == Some(&text) {
            return;
        }
        if let Some(folder) = &self.folder {
            let _ = match &text {
                Some(text) => replace(folder, &file_name(name), text),
                None => fs::remove_file(folder.join(file_name(name))),
            };
        }
        known.insert(name.to_owned(), text);
    }

    fn names(&self) -> Vec<String> {
        let known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let files = self
            .folder
            .iter()
            .filter_map(|folder| folder.read_dir().ok());
        let files = files.flatten().filter_map(|file| {
            let name = file.ok()?.file_name().into_string().ok()?;
            record_name(name.strip_suffix(END)?)
        });
        let mut names: Vec<_> = files
            .filter(|name| known.get(name) != Some(&None))
            .collect();
        let held = known.iter().filter(|(_, text)| text.is_some());
        names.extend(held.map(|(name, _)| name.clone()));
        names.sort_unstable();
        names.dedup();
        names
    }
}

/// Kullanıcının ayar klasörü.\
/// The settings folder of the user.
fn settings_folder() -> Option<PathBuf> {
    let places = choose_native_strategy().ok()?;
    Some(if cfg!(target_os = "macos") {
        places.data_dir()
    } else {
        places.config_dir()
    })
}

/// Kaydın dosya adı. Küçük harf, rakam, `-` ve `_` olduğu gibi kalır, ötekiler `%2F` biçiminde
/// yazılır; böylece ad başka bir klasöre çıkamaz ve büyük harfle küçük harf karışmaz.\
/// The file name of the record. Lowercase letters, digits, `-` and `_` stay as they are and the
/// others are written as `%2F`; so the name cannot leave the folder, and capital and small letters
/// do not mix.
fn file_name(name: &str) -> String {
    let mut file = String::new();
    for byte in name.bytes() {
        if matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_') {
            file.push(char::from(byte));
        } else {
            file.push_str(&format!("%{byte:02X}"));
        }
    }
    file + END
}

fn record_name(file: &str) -> Option<String> {
    let mut pieces = file.split('%');
    let mut name = pieces.next()?.as_bytes().to_vec();
    for piece in pieces {
        name.push(u8::from_str_radix(piece.get(..2)?, 16).ok()?);
        name.extend_from_slice(&piece.as_bytes()[2..]);
    }
    String::from_utf8(name).ok()
}

/// Önce yanına yazar, sonra yerine koyar; yarıda kesilen yazma eski kaydı bozmaz.\
/// Writes next to it first and then puts it in place; a write cut halfway does not break the old
/// record.
fn replace(folder: &Path, file: &str, text: &str) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    let mut maker = fs::DirBuilder::new();
    maker.recursive(true);
    // Klasörü ve kaydı bilgisayarın öteki kullanıcıları okuyamaz.
    // Other users of the computer cannot read the folder and the record.
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        options.mode(0o600);
        maker.mode(0o700);
    }
    maker.create(folder)?;
    let new = folder.join(format!("{file}.{}", std::process::id()));
    let written = options
        .open(&new)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .and_then(|()| fs::rename(&new, folder.join(file)));
    if written.is_err() {
        let _ = fs::remove_file(new);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ayarlar kullanıcının kendi klasörüne yazılmalı; yanlış yer, güncellemede silinebilir.
    /// The settings must be written into the user's own folder; a wrong place could be deleted by an
    /// update.
    #[test]
    fn the_settings_are_in_the_folder_of_the_user() {
        let home = etcetera::home_dir().expect("kullanıcının klasörü");
        let folder = settings_folder().expect("ayar klasörü");
        assert!(folder.starts_with(home) || std::env::var_os("XDG_CONFIG_HOME").is_some());
    }

    /// Kayıtlar program yeniden açılınca gelmeli, silinen gelmemeli, ad klasörün dışına çıkmamalı.
    /// Boş bir klasöre yazılır ve aynı klasör ikinci bir yerle okunur.
    /// The records must come back when the program is opened again, a deleted one must not, and a
    /// name must not leave the folder. They are written into an empty folder and the same folder is
    /// read by a second store.
    #[test]
    fn records_outlive_the_program() {
        let root = std::env::temp_dir().join(format!("turevia-store-{}", std::process::id()));
        let folder = root.join("app");
        let store = FileStore::at(&folder);
        assert!(store.names().is_empty());
        for name in ["customers", "Müşteri/../..", "customerS"] {
            store.write(name, Some(name));
        }
        store.write_draft("job", Some("a\nb"));

        let again = FileStore::at(&folder);
        assert_eq!(again.names().len(), 4);
        assert_eq!(
            again.read("Müşteri/../..").as_deref(),
            Some("Müşteri/../..")
        );
        assert_eq!(again.read("customers").as_deref(), Some("customers"));
        again.remove_drafts();
        assert_eq!((again.read_draft("job"), again.names().len()), (None, 3));
        assert_eq!(FileStore::at(&folder).read_draft("job"), None);
        assert_eq!(fs::read_dir(&root).expect("klasör").count(), 1);
        fs::remove_dir_all(root).expect("deneme klasörü silinir");
    }

    /// Klasör yazılamıyorsa uygulama durmamalı, kayıt program açıkken geçerli kalmalı. Klasörün
    /// yerinde bir dosya durur.
    /// If the folder cannot be written the app must not stop and the record must last while the
    /// program is open. A file stands in the place of the folder.
    #[test]
    fn a_record_that_cannot_be_written_lasts_until_the_program_closes() {
        let file = std::env::temp_dir().join(format!("turevia-file-{}", std::process::id()));
        fs::write(&file, "").expect("deneme dosyası");
        let store = FileStore::at(&file);
        store.write("customers", Some("10"));
        assert_eq!(store.read("customers").as_deref(), Some("10"));
        assert_eq!(store.names(), ["customers"]);
        assert_eq!(FileStore::at(&file).read("customers"), None);
        fs::remove_file(file).expect("deneme dosyası silinir");
    }
}
