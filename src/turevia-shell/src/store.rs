//! Tercihlerin, düzenlerin ve taslakların saklandığı yer.\
//! The place where preferences, layouts and drafts are kept.

use turevia_locale::Locale;
use turevia_theme::{Look, Theme};

const LANGUAGE: &str = "turevia-language";
const THEME: &str = "turevia-theme";
const LOOK: &str = "turevia-look";
const DRAFT: &str = "turevia-draft-";

/// Kısa adla yazı saklayan yer. Web ve masaüstü paketlerinde hazırı bulunur; uygulama kendininkini
/// de verebilir.\
/// A place that keeps text under a short name. The web and desktop packages have a ready one; the
/// app can also give its own.
///
/// Saklanamayan yazı uygulamayı durdurmaz: `write` sessizce vazgeçer, `read` `None` verir. İki
/// çağrı da hemen döner; sunucuya yazan bir yer, sunucudan gelen kayıtları önceden elinde tutar ve
/// değişikliği arkada gönderir.\
/// Text that cannot be kept does not stop the app: `write` gives up silently and `read` gives
/// `None`. Both calls return at once; a place that writes to a server holds the records it took
/// from the server beforehand and sends a change in the background.
///
/// Bellekte duran bir yer:\
/// A place that stays in memory:
///
/// ```
/// use std::collections::BTreeMap;
/// use std::sync::Mutex;
///
/// use turevia_shell::Store;
///
/// #[derive(Default)]
/// struct InMemory(Mutex<BTreeMap<String, String>>);
///
/// impl Store for InMemory {
///     fn read(&self, name: &str) -> Option<String> {
///         self.0.lock().ok()?.get(name).cloned()
///     }
///
///     fn write(&self, name: &str, text: Option<&str>) {
///         let Ok(mut records) = self.0.lock() else { return };
///         match text {
///             Some(text) => records.insert(name.to_owned(), text.to_owned()),
///             None => records.remove(name),
///         };
///     }
///
///     fn names(&self) -> Vec<String> {
///         self.0.lock().map_or_else(|_| Vec::new(), |records| records.keys().cloned().collect())
///     }
/// }
///
/// let store = InMemory::default();
/// store.write("customers", Some("25;name;city=180"));
/// assert_eq!(store.read("customers").as_deref(), Some("25;name;city=180"));
///
/// // Oturum kapanınca yarım kalan formlar silinir, düzenler kalır.
/// // When the user signs out the unfinished forms are deleted and the layouts stay.
/// store.write_draft("job", Some("…"));
/// store.remove_drafts();
/// assert_eq!(store.names(), ["customers"]);
/// ```
pub trait Store: Send + Sync {
    /// Bu adla saklanan yazı; yoksa veya okunamazsa `None`.\
    /// The text kept under this name; `None` if there is none or it cannot be read.
    fn read(&self, name: &str) -> Option<String>;

    /// Yazıyı bu adla saklar, eskisinin yerine geçer; `None` kaydı siler.\
    /// Keeps the text under this name in place of the old one; `None` deletes the record.
    fn write(&self, name: &str, text: Option<&str>);

    /// Saklanan bütün kayıtların adları.\
    /// The names of all the records kept.
    fn names(&self) -> Vec<String>;

    /// Yarım kalan formun saklanan taslağı; formun `offer_draft` işlevine verilir.\
    /// The kept draft of an unfinished form; it is given to the form's `offer_draft` function.
    fn read_draft(&self, form: &str) -> Option<String> {
        self.read(&format!("{DRAFT}{form}"))
    }

    /// Formun `draft` işlevinin verdiği yazıyı saklar; `None` taslağı siler.\
    /// Keeps the text the form's `draft` function gives; `None` deletes the draft.
    fn write_draft(&self, form: &str, text: Option<&str>) {
        self.write(&format!("{DRAFT}{form}"), text);
    }

    /// Bütün taslakları siler. Uygulama, kullanıcı oturumu kapatınca çağırır.\
    /// Deletes all the drafts. The app calls it when the user signs out.
    fn remove_drafts(&self) {
        let names = self.names().into_iter();
        for name in names.filter(|name| name.starts_with(DRAFT)) {
            self.write(&name, None);
        }
    }
}

/// Kullanıcının dili, teması ve görünümü; program açılırken okunur, değişince saklanır.\
/// The user's language, theme and look; read when the program starts and kept when changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preferences {
    /// Kullanıcının seçtiği dil; seçmediyse `None` ve cihazın dili kullanılır.\
    /// The language the user chose; `None` if they chose none, and the device's language is used.
    pub locale: Option<Locale>,
    /// Seçilen tema.\
    /// The chosen theme.
    pub theme: Theme,
    /// Açık, koyu veya sistemin seçimi.\
    /// Light, dark or the system's choice.
    pub look: Look,
}

impl Preferences {
    /// Kullanıcı daha hiçbir şey seçmemişken geçerli olan tercihler.\
    /// The preferences before the user has chosen anything.
    #[must_use]
    pub const fn new(theme: Theme) -> Self {
        Self {
            locale: None,
            theme,
            look: Look::System,
        }
    }

    /// Saklanan tercihleri okur. Artık sunulmayan dil ve tema yok sayılır; tema yerine `themes`
    /// listesinin ilki gelir.\
    /// Reads the kept preferences. A language or theme that is no longer offered is ignored; the
    /// first one of `themes` takes the place of the theme.
    ///
    /// # Panics
    ///
    /// `themes` boşsa durur.\
    /// Stops if `themes` is empty.
    #[must_use]
    pub fn read(store: &dyn Store, themes: &[Theme]) -> Self {
        let theme = store.read(THEME);
        let mut kept = themes.iter();
        let kept = kept.find(|one| theme.as_deref() == Some(one.id));
        Self {
            locale: store.read(LANGUAGE).and_then(|id| Locale::from_id(&id)),
            theme: *kept
                .or_else(|| themes.first())
                .expect("en az bir tema verilmeli"),
            look: store
                .read(LOOK)
                .and_then(|id| Look::from_id(&id))
                .unwrap_or_default(),
        }
    }

    /// Tercihleri saklar.\
    /// Keeps the preferences.
    pub fn write(&self, store: &dyn Store) {
        store.write(LANGUAGE, self.locale.map(|locale| locale.id));
        store.write(THEME, Some(self.theme.id));
        store.write(LOOK, Some(self.look.id()));
    }

    /// Ekranda kullanılacak dil: kullanıcının seçtiği, yoksa cihazın dili.\
    /// The language to use on the screen: the one the user chose, otherwise the device's.
    #[must_use]
    pub fn locale_or(&self, device: Locale) -> Locale {
        self.locale.unwrap_or(device)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct InMemory(Mutex<BTreeMap<String, String>>);

    impl Store for InMemory {
        fn read(&self, name: &str) -> Option<String> {
            self.0.lock().expect("kilit").get(name).cloned()
        }

        fn write(&self, name: &str, text: Option<&str>) {
            let mut records = self.0.lock().expect("kilit");
            match text {
                Some(text) => records.insert(name.to_owned(), text.to_owned()),
                None => records.remove(name),
            };
        }

        fn names(&self) -> Vec<String> {
            self.0.lock().expect("kilit").keys().cloned().collect()
        }
    }

    /// Seçilen dil sonraki açılışta gelmeli, seçilmeyen dil cihazınkini izlemeli. Tercihler
    /// saklanıp okunur; sonra kayıtlara artık sunulmayan bir dil, tema ve görünüm yazılır.
    /// A chosen language must come back at the next start and an unchosen one must follow the
    /// device. The preferences are kept and read; then a language, theme and look that are no
    /// longer offered are written into the records.
    #[test]
    fn preferences_come_back_and_unknown_ones_are_ignored() {
        let (store, themes) = (InMemory::default(), [Theme::PLAIN, Theme::SPRING]);
        let first = Preferences::read(&store, &themes);
        assert_eq!(first, Preferences::new(Theme::PLAIN));
        assert_eq!(first.locale_or(Locale::ARABIC), Locale::ARABIC);

        let chosen = Preferences {
            locale: Some(Locale::TURKISH),
            theme: Theme::SPRING,
            look: Look::Dark,
        };
        chosen.write(&store);
        assert_eq!(Preferences::read(&store, &themes), chosen);

        for name in [LANGUAGE, THEME, LOOK] {
            store.write(name, Some("gone"));
        }
        assert_eq!(Preferences::read(&store, &themes), first);
    }

    /// Çıkışta yalnız taslaklar silinmeli. Bir düzen ve iki taslak yazılıp taslaklar silinir.
    /// Only the drafts must be deleted at sign-out. A layout and two drafts are written and the
    /// drafts are deleted.
    #[test]
    fn removing_the_drafts_leaves_the_rest() {
        let store = InMemory::default();
        store.write("customers", Some("10"));
        store.write_draft("job", Some("a"));
        store.write_draft("customer-42", Some("b"));
        assert_eq!(store.read_draft("job").as_deref(), Some("a"));
        store.remove_drafts();
        assert_eq!(store.names(), ["customers"]);
    }
}
