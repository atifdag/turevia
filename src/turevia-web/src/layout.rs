use leptos::prelude::*;
use turevia_locale::Locale;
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
    /// Arayüzün dili.
    #[prop(into)]
    locale: Signal<Locale>,
    /// Sayfanın içeriği.
    children: Children,
) -> impl IntoView {
    view! {
        <div
            class="tv-root"
            data-theme=move || theme.get().id
            data-look=move || look.get().id()
            lang=move || locale.get().id
            dir=move || locale.get().direction.id()
        >
            {children()}
        </div>
    }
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
