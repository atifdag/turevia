use leptos::context::Provider;
use leptos::prelude::*;
use turevia_locale::{Locale, Texts};
use turevia_theme::{Icon, Look, Theme};

/// Bütün parçaların içine konduğu kök. Temayı, görünümü, dili ve yazı yönünü belirler.
#[component]
pub fn ThemeRoot(
    /// Seçili tema; stilde de bulunmalıdır.
    #[prop(into)]
    theme: Signal<Theme>,
    /// Açık, koyu veya sistemin seçimi.
    #[prop(optional, into)]
    look: Signal<Look>,
    /// Arayüzün dili; verilmezse tarayıcınınki kullanılır.
    #[prop(optional, into)]
    locale: Option<Signal<Locale>>,
    /// Sayfanın içeriği.
    children: Children,
) -> impl IntoView {
    let locale = locale.unwrap_or_else(|| Signal::stored(browser_locale()));
    view! {
        <div
            class="tv-root"
            data-theme=move || theme.get().id
            data-look=move || look.get().id()
            lang=move || locale.get().id
            dir=move || locale.get().direction.id()
        >
            <Provider value=Current(locale)>{children()}</Provider>
        </div>
    }
}

/// `ThemeRoot` içindeki dil.
#[derive(Clone, Copy)]
struct Current(Signal<Locale>);

/// Arayüzün dili. `ThemeRoot` dışında tarayıcının dilidir.
#[must_use]
pub fn use_locale() -> Signal<Locale> {
    use_context::<Current>().map_or_else(|| Signal::stored(browser_locale()), |current| current.0)
}

/// Çeviri dosyasından, arayüzün dilinde bir yazı. Dil değişince yazı da değişir.
#[must_use]
pub fn text<T: Texts>(pick: fn(&T) -> &'static str) -> Signal<String> {
    let locale = use_locale();
    Signal::derive(move || pick(T::of(&locale.get())).to_owned())
}

/// Tarayıcının dil listesindeki ilk hazır dil; hiçbiri hazır değilse İngilizce.
///
/// Sunucu sayfayı çizdiyse onun seçtiği dili verir. Sunucuda çalışırken tarayıcıyı bilmez ve
/// İngilizce verir; orada dil `Accept-Language` başlığından [`Locale::choose`] ile seçilir.
#[must_use]
pub fn browser_locale() -> Locale {
    if !cfg!(target_arch = "wasm32") {
        return Locale::ENGLISH;
    }
    let drawn = document().query_selector(".tv-root[lang]").ok().flatten();
    drawn
        .and_then(|root| root.get_attribute("lang"))
        .and_then(|id| Locale::from_id(&id))
        .unwrap_or_else(|| {
            let languages = window().navigator().languages();
            Locale::choose(&String::from(languages.join(",")))
        })
}

/// Simge. Yanındaki yazı anlamını söylediği için ekran okuyucuda okunmaz.
#[component]
pub fn IconView(
    /// Çizilecek simge.
    icon: Icon,
) -> impl IntoView {
    view! {
        <svg
            class="tv-icon"
            class:tv-turns=icon.turns()
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width=Icon::STROKE.to_string()
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            <path d=icon.path() />
        </svg>
    }
}

/// İlgili içeriği bir arada gösteren opak zemin.
#[component]
pub fn Card(
    /// Kartın içeriği.
    children: Children,
) -> impl IntoView {
    view! { <div class="tv-card">{children()}</div> }
}

/// Sayfanın üstünde sabit duran çubuğun cam zemini. Üstündeki bütün yazılar ana yazı rengindedir.
#[component]
pub fn Glass(
    /// Çubuğun içeriği.
    children: Children,
) -> impl IntoView {
    view! { <div class="tv-glass">{children()}</div> }
}

/// Bölümleri ayıran çizgi.
#[component]
pub fn Separator() -> impl IntoView {
    view! { <hr class="tv-separator" /> }
}

/// Sığmayan içeriğin kendi içinde kaydığı alan.
#[component]
pub fn ScrollArea(
    /// Ekran okuyucuda okunan adı.
    #[prop(into)]
    label: Signal<String>,
    /// Kayan içerik.
    children: Children,
) -> impl IntoView {
    view! {
        <div class="tv-scroll" role="region" tabindex="0" aria-label=move || label.get()>
            {children()}
        </div>
    }
}
