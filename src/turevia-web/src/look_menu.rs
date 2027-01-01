//! Üst çubuğa konan hazır menüler: dil ile görünüm ve tema.\
//! Ready menus for the top bar: the language, and the look with the theme.

use leptos::prelude::*;
use turevia_locale::Locale;
use turevia_messages::Words;
use turevia_theme::{Icon, Look, Theme};

use crate::{MenuButton, MenuItem, text, use_locale};

/// Dil seçilen menü. Düğmesinde seçili dilin adı yazar; dar ekranda yalnız simgesi kalır.\
/// A menu for choosing the language. The name of the chosen language is written on its button; on a
/// narrow screen only its icon remains.
#[component]
pub fn LanguageMenu(
    /// Diller ve kendi dillerindeki adları.\
    /// The languages and their names in their own language.
    #[prop(into)]
    languages: Signal<Vec<(Locale, String)>>,
    /// Bir dil seçilince çalışır.\
    /// Runs when a language is chosen.
    #[prop(into)]
    on_language: Callback<Locale>,
) -> impl IntoView {
    let locale = use_locale();
    let name = Signal::derive(move || {
        let now = locale.get();
        let own = |all: &Vec<(Locale, String)>| {
            let found = all.iter().find(|(one, _)| *one == now);
            found.map(|(_, name)| name.clone()).unwrap_or_default()
        };
        languages.with(own)
    });
    let label =
        Signal::derive(move || format!("{}: {}", Words::of(&locale.get()).language, name.get()));
    let items = Signal::derive(move || {
        let now = locale.get();
        let item =
            |(one, name)| MenuItem::new(name, move || on_language.run(one)).checked(one == now);
        languages.get().into_iter().map(item).collect::<Vec<_>>()
    });
    view! { <MenuButton label shown=name icon=Icon::Language items /> }
}

/// Görünüm ile temanın birlikte seçildiği menü: üstte sistemin seçimi, açık ve koyu, çizginin
/// altında renk noktalarıyla temalar. İkisi birbirinden bağımsızdır.\
/// A menu for choosing the look and the theme together: the system's choice, light and dark at the
/// top, the themes with their color dots below the line. The two are independent of each other.
#[component]
pub fn LookMenu(
    /// Seçili görünüm.\
    /// The chosen look.
    #[prop(into)]
    look: Signal<Look>,
    /// Bir görünüm seçilince çalışır.\
    /// Runs when a look is chosen.
    #[prop(into)]
    on_look: Callback<Look>,
    /// Temalar ve adları. Boşsa menüde yalnız görünüm bulunur.\
    /// The themes and their names. If empty, the menu only has the look.
    #[prop(into)]
    themes: Signal<Vec<(Theme, String)>>,
    /// Seçili tema.\
    /// The chosen theme.
    #[prop(into)]
    theme: Signal<Theme>,
    /// Bir tema seçilince çalışır.\
    /// Runs when a theme is chosen.
    #[prop(into)]
    on_theme: Callback<Theme>,
) -> impl IntoView {
    let locale = use_locale();
    let items = Signal::derive(move || {
        let words = Words::of(&locale.get());
        let own = look.get();
        let row = |(one, name): (Look, &str)| {
            let item = MenuItem::new(name, move || on_look.run(one));
            item.icon(look_icon(one)).checked(one == own)
        };
        let names = [words.system, words.light, words.dark];
        let mut items: Vec<_> = Look::ALL.into_iter().zip(names).map(row).collect();
        let own = theme.get();
        for (at, (one, name)) in themes.get().into_iter().enumerate() {
            let item = MenuItem::new(name, move || on_theme.run(one));
            let item = item.swatch(one).checked(one.id == own.id);
            items.push(if at == 0 { item.separated() } else { item });
        }
        items
    });
    view! {
        <MenuButton
            label=text(|w: &Words| w.theme)
            icon=Signal::derive(move || Some(look_icon(look.get())))
            only_icon=true
            items
        />
    }
}

/// Görünümün düğmede ve satırda duran simgesi.\
/// The icon of the look, on the button and in the row.
const fn look_icon(look: Look) -> Icon {
    match look {
        Look::System => Icon::Computer,
        Look::Light => Icon::Sun,
        Look::Dark => Icon::Moon,
    }
}
