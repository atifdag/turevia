//! Üst çubuğa konan hazır menüler: dil ile görünüm ve tema.
//! Ready menus for the top bar: the language, and the look with the theme.

use turevia_locale::Locale;
use turevia_messages::Words;
use turevia_theme::{Icon, Look, Theme};

use crate::ui::Ui;
use crate::{MenuButton, MenuItem};

impl Ui {
    /// Dil seçilen menü. `languages` diller ve kendi dillerindeki adlarıdır; düğmede seçili dilin
    /// adı yazar.
    /// A menu for choosing the language. `languages` are the languages and their names in their own
    /// language; the name of the chosen one is written on the button.
    ///
    /// ```
    /// use turevia_desktop::{MenuButton, Ui};
    /// use turevia_locale::Locale;
    ///
    /// fn language(ui: &Ui) -> MenuButton<Locale> {
    ///     let all = [(Locale::TURKISH, "Türkçe"), (Locale::ENGLISH, "English")];
    ///     ui.language_menu(all, |language| language)
    /// }
    /// ```
    pub fn language_menu<Message: Clone>(
        &self,
        languages: impl IntoIterator<Item = (Locale, &'static str)>,
        on_language: impl Fn(Locale) -> Message,
    ) -> MenuButton<Message> {
        let mut name = "";
        let mut items = Vec::new();
        for (one, own) in languages {
            let chosen = one == self.locale;
            if chosen {
                name = own;
            }
            let item = MenuItem::new(own).checked(chosen);
            items.push(item.on_press(on_language(one)));
        }
        let told = format!("{}: {name}", Words::of(&self.locale).language);
        let menu = MenuButton::new(self, name, items).icon(Icon::Language);
        menu.kind(turevia_theme::ButtonKind::Quiet).told(told)
    }

    /// Görünüm ile temanın birlikte seçildiği menü: üstte sistemin seçimi, açık ve koyu, çizginin
    /// altında renk noktalarıyla temalar. `themes` boşsa yalnız görünüm bulunur.
    /// A menu for choosing the look and the theme together: the system's choice, light and dark at
    /// the top, the themes with their color dots below the line. If `themes` is empty there is only
    /// the look.
    pub fn look_menu<Message: Clone>(
        &self,
        look: Look,
        on_look: impl Fn(Look) -> Message,
        themes: impl IntoIterator<Item = (Theme, String)>,
        on_theme: impl Fn(Theme) -> Message,
    ) -> MenuButton<Message> {
        let words = Words::of(&self.locale);
        let names = [words.system, words.light, words.dark];
        let looks = Look::ALL.into_iter().zip(names).map(|(one, name)| {
            let item = MenuItem::new(name).icon(look_icon(one));
            item.checked(one == look).on_press(on_look(one))
        });
        let mut items: Vec<_> = looks.collect();
        for (at, (one, name)) in themes.into_iter().enumerate() {
            let item = MenuItem::new(name).swatch(self, &one);
            let item = item.checked(one.id == self.theme.id);
            let item = item.on_press(on_theme(one));
            items.push(if at == 0 { item.separated() } else { item });
        }
        MenuButton::only_icon(self, look_icon(look), words.theme, items)
    }
}

/// Görünümün düğmede ve satırda duran simgesi.
/// The icon of the look, on the button and in the row.
const fn look_icon(look: Look) -> Icon {
    match look {
        Look::System => Icon::Computer,
        Look::Light => Icon::Sun,
        Look::Dark => Icon::Moon,
    }
}
