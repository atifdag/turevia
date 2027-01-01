use leptos::context::Provider;
use leptos::prelude::*;
use turevia_locale::{Locale, Texts};
use turevia_theme::{Icon, Look, Theme};

use crate::notice::{NoticeCorner, Notices};

/// Bütün parçaların içine konduğu kök. Temayı, görünümü, dili ve yazı yönünü belirler.\
/// The root that all parts are put into. It decides the theme, look, language and writing
/// direction.
#[component]
pub fn ThemeRoot(
    /// Seçili tema; stilde de bulunmalıdır.\
    /// The chosen theme; it must also be in the style.
    #[prop(into)]
    theme: Signal<Theme>,
    /// Açık, koyu veya sistemin seçimi.\
    /// Light, dark or the system's choice.
    #[prop(optional, into)]
    look: Signal<Look>,
    /// Arayüzün dili; verilmezse tarayıcınınki kullanılır.\
    /// The language of the interface; the browser's is used if it is not given.
    #[prop(optional, into)]
    locale: Option<Signal<Locale>>,
    /// Sayfanın içeriği.\
    /// The content of the page.
    children: Children,
) -> impl IntoView {
    let locale = locale.unwrap_or_else(|| Signal::stored(browser_locale()));
    let notices = Notices::new();
    view! {
        <div
            class="tv-root"
            data-theme=move || theme.get().id
            data-look=move || look.get().id()
            lang=move || locale.get().id
            dir=move || locale.get().direction.id()
        >
            <Provider value=Current(locale)>
                <Provider value=notices>{children()}</Provider>
                <NoticeCorner notices />
            </Provider>
        </div>
    }
}

/// `ThemeRoot` içindeki dil.\
/// The language inside `ThemeRoot`.
#[derive(Clone, Copy)]
struct Current(Signal<Locale>);

/// Arayüzün dili. `ThemeRoot` dışında tarayıcının dilidir.\
/// The language of the interface. Outside `ThemeRoot` it is the browser's language.
#[must_use]
pub fn use_locale() -> Signal<Locale> {
    use_context::<Current>().map_or_else(|| Signal::stored(browser_locale()), |current| current.0)
}

/// Çeviri dosyasından, arayüzün dilinde bir yazı. Dil değişince yazı da değişir.\
/// A text from the translation file, in the language of the interface. When the language changes,
/// so does the text.
#[must_use]
pub fn text<T: Texts>(pick: fn(&T) -> &'static str) -> Signal<String> {
    let locale = use_locale();
    Signal::derive(move || pick(T::of(&locale.get())).to_owned())
}

/// Tarayıcının dil listesindeki ilk hazır dil; hiçbiri hazır değilse İngilizce.\
/// The first ready language in the browser's language list; English if none is ready.
///
/// Sunucu sayfayı çizdiyse onun seçtiği dili verir. Sunucuda çalışırken tarayıcıyı bilmez ve
/// İngilizce verir; orada dil `Accept-Language` başlığından [`Locale::choose`] ile seçilir.\
/// If the server drew the page, gives the language it chose. While running on the server it does
/// not know the browser and gives English; there the language is chosen from the `Accept-Language`
/// header with [`Locale::choose`].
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

/// Simge. Yanındaki yazı anlamını söylediği için ekran okuyucuda okunmaz.\
/// Icon. It is not read by the screen reader because the text next to it tells its meaning.
#[component]
pub fn IconView(
    /// Çizilecek simge.\
    /// The icon to draw.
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

/// İlgili içeriği bir arada gösteren, arkası görünmeyen zemin.\
/// A solid ground that shows related content together.
#[component]
pub fn Card(
    /// Kartın içeriği.\
    /// The content of the card.
    children: Children,
) -> impl IntoView {
    view! { <div class="tv-card">{children()}</div> }
}

/// Sayfanın üstünde sabit duran çubuğun cam zemini. Üstündeki bütün yazılar ana yazı rengindedir.\
/// The glass ground of a bar fixed at the top of the page. All texts on it have the main text
/// color.
#[component]
pub fn Glass(
    /// Çubuğun içeriği.\
    /// The content of the bar.
    children: Children,
) -> impl IntoView {
    view! { <div class="tv-glass">{children()}</div> }
}

/// Formun ve pencerenin sonundaki düğmeler; asıl işin düğmesi en sona yazılır.\
/// The buttons at the end of a form or a window; the button of the main action is written last.
#[component]
pub fn Actions(
    /// Düğmeler.\
    /// The buttons.
    children: Children,
) -> impl IntoView {
    view! { <div class="tv-actions">{children()}</div> }
}

/// Bölümleri ayıran çizgi.\
/// A line that separates sections.
#[component]
pub fn Separator() -> impl IntoView {
    view! { <hr class="tv-separator" /> }
}

/// Sığmayan içeriğin kendi içinde kaydığı alan.\
/// An area in which content that does not fit scrolls by itself.
#[component]
pub fn ScrollArea(
    /// Ekran okuyucuda okunan adı.\
    /// The name read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Kayan içerik.\
    /// The content that scrolls.
    children: Children,
) -> impl IntoView {
    view! {
        <div class="tv-scroll" role="region" tabindex="0" aria-label=move || label.get()>
            {children()}
        </div>
    }
}
