//! Üst çubuğa konan hazır menüler: dil ile görünüm ve tema.\
//! Ready menus for the top bar: the language, and the look with the theme.

use turevia_locale::Locale;
use turevia_messages::Words;
use turevia_theme::{Icon, Look, Theme};

use crate::ui::Ui;
use crate::{MenuButton, MenuItem};

impl Ui {
    /// Dil seçilen menü. `languages` diller ve kendi dillerindeki adlarıdır; düğmede seçili dilin
    /// adı yazar.\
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
    /// altında renk noktalarıyla temalar. Seçili temaya sistemin vurgu rengi verildiyse
    /// listedekiler de onu alır. `themes` boşsa yalnız görünüm bulunur.\
    /// A menu for choosing the look and the theme together: the system's choice, light and dark at
    /// the top, the themes with their color dots below the line. If the accent color of the system was
    /// given to the chosen theme, those in the list take it too. If `themes` is empty there is only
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
            let one = one.with_accent(self.theme.accent);
            let item = MenuItem::new(name).swatch(self, &one);
            let item = item.checked(one.id == self.theme.id);
            let item = item.on_press(on_theme(one));
            items.push(if at == 0 { item.separated() } else { item });
        }
        MenuButton::only_icon(self, look_icon(look), words.theme, items)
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

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use turevia_theme::Color;

    /// Neyi: Sade'nin menüde sistemin vurgu rengini taşıması. Niçin: noktası başka renkte duran tema,
    /// seçilince görünecek rengi yanlış gösterir. Nasıl: sarı vurgu rengi verilir; önce Sade, sonra
    /// Bahar seçiliyken menünün Sade için kullandığı tema okunur.
    /// What: Plain carries the accent color of the system in the menu. Why: a theme whose dot has
    /// another color tells the wrong one for when it is chosen. How: a yellow accent color is given;
    /// the theme the menu uses for Plain is read while Plain and then Spring is chosen.
    #[test]
    fn the_menu_shows_plain_in_the_accent_of_the_system() {
        let accent = Some(Color::hex("#FFC600"));
        let wanted = Theme::PLAIN.with_accent(accent);
        assert_ne!(wanted.light.accent, Theme::PLAIN.light.accent);
        for chosen in [Theme::PLAIN, Theme::SPRING] {
            let ui = Ui::new(chosen.with_accent(accent), false);
            let seen = RefCell::new(Vec::new());
            let themes = [Theme::PLAIN, Theme::SPRING].map(|one| (one, one.id.to_owned()));
            let _ = ui.look_menu(
                Look::Light,
                |_| (),
                themes,
                |one| seen.borrow_mut().push(one),
            );
            let seen = seen.into_inner();
            assert_eq!(seen[0], wanted, "{}", chosen.id);
            assert_eq!(seen[1].light, Theme::SPRING.light);
        }
    }
}
