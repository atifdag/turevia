//! Parçaların sunucuda çizilen hâli. Betik kapalıyken sayfada yalnız bu bulunur.
//! The parts as drawn on the server. With scripts turned off this is all there is on the page.

use leptos::prelude::*;
use turevia_locale::Locale;
use turevia_theme::{Icon, Look, Theme};
use turevia_web::{Button, IconButton, Segments, ThemeRoot, style};

fn html<V: IntoView + 'static>(view: impl FnOnce() -> V) -> String {
    Owner::new().with(|| view().into_view().to_html())
}

/// Sayfadaki ilk `name` öğesinin açılış etiketi.
/// The opening tag of the first `name` item on the page.
fn tag(html: &str, name: &str) -> String {
    let from = html.find(&format!("<{name} ")).expect("öğe sayfada yok");
    let length = html[from..].find('>').expect("etiket kapanmıyor");
    html[from..=from + length].to_owned()
}

#[test]
fn the_first_drawing_has_the_chosen_theme_look_and_direction() {
    let page = html(|| {
        view! {
            <ThemeRoot theme=Theme::SUMMER look=Look::Dark locale=Locale::ARABIC>
                "نص"
            </ThemeRoot>
        }
    });
    let root = tag(&page, "div");
    for part in [
        "data-theme=\"summer\"",
        "data-look=\"dark\"",
        "lang=\"ar\"",
        "dir=\"rtl\"",
    ] {
        assert!(root.contains(part), "{part}: {root}");
    }
    assert!(style(&Theme::ALL).contains("[data-theme=\"summer\"]"));
}

#[test]
fn a_waiting_button_is_announced_and_keeps_the_focus() {
    let page = html(|| view! { <Button label="Kaydet" busy=true disabled=true /> });
    let button = tag(&page, "button");
    assert!(button.contains("aria-busy=\"true\"") && button.contains("aria-disabled=\"true\""));
    assert!(!button.contains(" disabled"), "{button}");

    let page = html(|| view! { <Button label="Kaydet" disabled=true /> });
    assert!(tag(&page, "button").contains(" disabled"));
}

#[test]
fn an_icon_button_has_a_name() {
    let page = html(|| view! { <IconButton icon=Icon::Delete label="Sil" on_press=|| () /> });
    assert!(tag(&page, "button").contains("aria-label=\"Sil\""));
    assert!(tag(&page, "svg").contains("aria-hidden=\"true\""));
}

#[test]
fn the_selected_segment_is_known_without_a_script() {
    let options = vec![(1, "Bir".to_owned()), (2, "İki".to_owned())];
    let page = html(|| {
        view! { <Segments name="n" label="Sayı" options selected=2 on_select=|_| () /> }
    });
    let checked: Vec<bool> = page
        .split("<input ")
        .skip(1)
        .map(|input| input[..input.find('>').unwrap()].contains(" checked"))
        .collect();
    assert_eq!(checked, [false, true]);
}
