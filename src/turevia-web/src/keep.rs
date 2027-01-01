use leptos::prelude::*;

/// Kullanıcının ayarını tarayıcıda saklar ve sayfa açılınca geri okur.\
/// Keeps a setting of the user in the browser and reads it back when the page opens.
pub(crate) fn keep<T: Send + Sync + 'static>(
    name: String,
    state: RwSignal<T>,
    write: fn(&T) -> String,
    read: fn(&mut T, &str),
) {
    let storage = || window().local_storage().ok().flatten();
    let layout = Memo::new(move |_| state.with(write));
    Effect::new(move |before: Option<()>| {
        let now = layout.get();
        let Some(storage) = storage() else { return };
        if before.is_some() {
            // Yer kalmadıysa ayar yalnız bu açılışta geçerlidir.
            // If there is no room left, the setting lasts only until the page is closed.
            let _ = storage.set_item(&name, &now);
        } else if let Ok(Some(kept)) = storage.get_item(&name) {
            state.update(|state| read(state, &kept));
        }
    });
}
