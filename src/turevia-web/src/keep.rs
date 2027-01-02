//! Tercihlerin ve düzenlerin saklanması.\
//! Keeping the preferences and the layouts.

use std::sync::Arc;

use leptos::prelude::*;
use turevia_shell::{Preferences, Store};
use turevia_theme::Theme;

/// Tarayıcının kalıcı alanı. Kayıtlar sitenin bütün sayfalarında ortaktır ve kullanıcı site
/// verilerini silene kadar kalır.\
/// The lasting storage of the browser. The records are shared by all the pages of the site and stay
/// until the user clears the site's data.
///
/// Sunucuda çalışırken hiçbir şey okumaz ve yazmaz. Yer kalmadıysa veya tarayıcı izin vermiyorsa
/// yazı saklanmaz, sayfa çalışmayı sürdürür.\
/// While running on the server it reads and writes nothing. If there is no room left or the browser
/// does not allow it, the text is not kept and the page goes on working.
#[derive(Debug, Clone, Copy, Default)]
pub struct BrowserStore;

fn storage() -> Option<web_sys::Storage> {
    if cfg!(target_arch = "wasm32") {
        window().local_storage().ok().flatten()
    } else {
        None
    }
}

impl Store for BrowserStore {
    fn read(&self, name: &str) -> Option<String> {
        storage()?.get_item(name).ok().flatten()
    }

    fn write(&self, name: &str, text: Option<&str>) {
        if let Some(storage) = storage() {
            let _ = match text {
                Some(text) => storage.set_item(name, text),
                None => storage.remove_item(name),
            };
        }
    }

    fn names(&self) -> Vec<String> {
        let Some(storage) = storage() else {
            return Vec::new();
        };
        let count = storage.length().unwrap_or_default();
        let names = (0..count).filter_map(|at| storage.key(at).ok().flatten());
        names.collect()
    }
}

#[derive(Clone)]
struct Current(Arc<dyn Store>);

/// Saklama yerini değiştirir. Uygulamanın en dıştaki bileşeninde bir kez çağrılır; içindeki bütün
/// parçalar yeni yeri kullanır.\
/// Changes the store. It is called once in the outermost component of the app; all the parts inside
/// use the new place.
pub fn provide_store(store: impl Store + 'static) {
    provide_context(Current(Arc::new(store)));
}

/// Kullanılan saklama yeri; verilmediyse [`BrowserStore`].\
/// The store in use; [`BrowserStore`] if none was given.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_theme::Icon;
/// use turevia_web::{Button, use_store};
///
/// // Oturum kapanınca yarım kalan formlar bu cihazdan silinir.
/// // When the user signs out, the unfinished forms are deleted from this device.
/// #[component]
/// fn SignOut() -> impl IntoView {
///     let store = use_store();
///     view! { <Button label="Sign out" icon=Icon::Close on_press=move || store.remove_drafts() /> }
/// }
/// ```
#[must_use]
pub fn use_store() -> Arc<dyn Store> {
    use_context::<Current>().map_or_else(|| Arc::new(BrowserStore) as Arc<dyn Store>, |now| now.0)
}

/// Kullanıcının dili, teması ve görünümü. Saklananla başlar, değişince kendiliğinden saklanır.
/// `themes`, uygulamanın sunduğu temalardır; ilki, seçim yapılmamışsa kullanılır.\
/// The user's language, theme and look. It starts with what was kept and is kept by itself when it
/// changes. `themes` are the themes the app offers; the first one is used when no choice was made.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_theme::Theme;
/// use turevia_web::{LookMenu, ThemeRoot, browser_locale, use_preferences};
///
/// #[component]
/// fn App() -> impl IntoView {
///     let chosen = use_preferences([Theme::PLAIN, Theme::SPRING]);
///     view! {
///         <ThemeRoot
///             theme=Signal::derive(move || chosen.get().theme)
///             look=Signal::derive(move || chosen.get().look)
///             locale=Signal::derive(move || chosen.get().locale_or(browser_locale()))
///         >
///             <LookMenu
///                 look=Signal::derive(move || chosen.get().look)
///                 on_look=move |look| chosen.update(|now| now.look = look)
///                 themes=vec![
///                     (Theme::PLAIN, "Plain".to_owned()),
///                     (Theme::SPRING, "Spring".to_owned()),
///                 ]
///                 theme=Signal::derive(move || chosen.get().theme)
///                 on_theme=move |theme| chosen.update(|now| now.theme = theme)
///             />
///         </ThemeRoot>
///     }
/// }
/// ```
///
/// # Panics
///
/// `themes` boşsa durur.\
/// Stops if `themes` is empty.
#[must_use]
pub fn use_preferences(themes: impl Into<Vec<Theme>>) -> RwSignal<Preferences> {
    let (store, themes) = (use_store(), themes.into());
    let first = *themes.first().expect("en az bir tema verilmeli");
    let chosen = RwSignal::new(Preferences::new(first));
    // Sunucunun çizdiği sayfayla aynı başlar; saklanan seçim sayfa hazır olunca okunur.
    // It starts the same as the page the server drew; the kept choice is read once the page is
    // ready.
    Effect::new(move |before: Option<Preferences>| {
        let now = chosen.get();
        match before {
            None => {
                let kept = Preferences::read(&*store, &themes);
                if kept != now {
                    chosen.set(kept);
                }
                kept
            }
            Some(before) => {
                if before != now {
                    now.write(&*store);
                }
                now
            }
        }
    });
    chosen
}

/// Kullanıcının düzenini saklar ve sayfa açılınca geri okur.\
/// Keeps a layout of the user and reads it back when the page opens.
pub(crate) fn keep<T: Send + Sync + 'static>(
    name: String,
    state: RwSignal<T>,
    write: fn(&T) -> String,
    read: fn(&mut T, &str),
) {
    let store = use_store();
    let layout = Memo::new(move |_| state.with(write));
    Effect::new(move |before: Option<()>| {
        let now = layout.get();
        if before.is_some() {
            store.write(&name, Some(&now));
        } else if let Some(kept) = store.read(&name) {
            state.update(|state| read(state, &kept));
        }
    });
}
