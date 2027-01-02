//! Parçaların sunucuda çizilen hâli. Betik kapalıyken sayfada yalnız bu bulunur.
//! The parts as drawn on the server. With scripts turned off this is all there is on the page.

use leptos::prelude::*;
use turevia_data::{Column, Remote, Table};
use turevia_form::{Field, Form};
use turevia_locale::Locale;
use turevia_theme::{Icon, Look, Theme};
use turevia_validation::{Fault, Kind};
use turevia_web::{
    Button, FormField, FormView, IconButton, Records, Segments, TableView, ThemeRoot, style,
};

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

/// Neyi: sunucunun çizdiği ilk sayfada temanın, görünümün ve yönün bulunması. Niçin: bunlar betikle
/// sonradan gelseydi sayfa bir an başka renkte ve ters yönde görünürdü. Nasıl: koyu ve Arapça sayfa
/// sunucuda çizilir, kökündeki değerler okunur.
/// What: the first page drawn by the server has the theme, the look and the direction. Why: if a
/// script added them later, the page would flash in other colors and the wrong direction. How: a
/// dark Arabic page is drawn on the server and the values on its root are read.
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

/// Neyi: bekleyen düğmenin odağı bırakmaması. Niçin: tarayıcı `disabled` olan düğmeden odağı alır;
/// klavye kullanan yerini kaybeder. Nasıl: bekleyen ve yalnız kapalı olan düğmenin yazılan
/// nitelikleri karşılaştırılır.
/// What: a waiting button keeps the focus. Why: the browser takes the focus away from a button that
/// is `disabled`, and a keyboard user loses the place. How: the attributes written for a waiting
/// button and for a merely disabled one are compared.
#[test]
fn a_waiting_button_is_announced_and_keeps_the_focus() {
    let page = html(|| view! { <Button label="Kaydet" busy=true disabled=true /> });
    let button = tag(&page, "button");
    assert!(button.contains("aria-busy=\"true\"") && button.contains("aria-disabled=\"true\""));
    assert!(!button.contains(" disabled"), "{button}");

    let page = html(|| view! { <Button label="Kaydet" disabled=true /> });
    assert!(tag(&page, "button").contains(" disabled"));
}

/// Neyi: yalnız simgesi olan düğmenin adı. Niçin: ekran okuyucu simgeyi okuyamaz, düğme adsız
/// kalır. Nasıl: çizilen düğmede ad, simgede gizleme niteliği aranır.
/// What: the name of a button that has only an icon. Why: a screen reader cannot read an icon and
/// the button would have no name. How: the name is looked for on the drawn button and the hiding
/// attribute on the icon.
#[test]
fn an_icon_button_has_a_name() {
    let page = html(|| view! { <IconButton icon=Icon::Delete label="Sil" on_press=|| () /> });
    assert!(tag(&page, "button").contains("aria-label=\"Sil\""));
    assert!(tag(&page, "svg").contains("aria-hidden=\"true\""));
}

/// Neyi: seçili olanın sunucunun çizdiği sayfada işaretli gelmesi. Niçin: betik yüklenene kadar
/// hiçbiri seçili görünmezdi. Nasıl: sayfadaki kutuların hangisinin işaretli olduğuna bakılır.
/// What: the selected one is already marked on the page drawn by the server. Why: until the script
/// loads, none would look selected. How: the boxes on the page are checked for the mark.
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

/// Neyi: kutunun etiketine ve hata yazısına bağlanması. Niçin: bağ yoksa ekran okuyucu kutuda neyin
/// yanlış olduğunu söylemez. Nasıl: hatalı bir e-posta kutusu çizilir ve kimliklerin birbirini
/// gösterdiğine bakılır.
/// What: a box is tied to its label and to its error. Why: without the tie a screen reader does not
/// say what is wrong in the box. How: a wrong email box is drawn and its ids must point at each
/// other.
#[test]
fn a_wrong_field_is_tied_to_its_label_and_its_error() {
    let page = html(|| {
        let mut form = Form::new(Locale::ENGLISH, [Field::email("email").required()]);
        form.write("email", "ada@");
        form.leave("email");
        let form = RwSignal::new(form);
        view! {
            <ThemeRoot theme=Theme::TUREVIA look=Look::Light locale=Locale::ENGLISH>
                <FormView id="join" form on_submit=|_| ()>
                    <FormField name="email" label="Email" />
                </FormView>
            </ThemeRoot>
        }
    });
    assert!(tag(&page, "label").contains("for=\"join-email\""), "{page}");
    let input = tag(&page, "input");
    for part in [
        "id=\"join-email\"",
        "value=\"ada@\"",
        "aria-invalid=\"true\"",
        "aria-required=\"true\"",
        "aria-describedby=\"join-email-note\"",
    ] {
        assert!(input.contains(part), "{part}: {input}");
    }
    let note = page
        .split("id=\"join-email-note\"")
        .nth(1)
        .expect("açıklama satırı yok");
    assert!(note.contains("example.com"), "{note}");
}

/// Neyi: açılır listede seçili şehrin sunucunun sayfasında seçili gelmesi. Niçin: yoksa betik
/// yüklenene kadar ilk şehir seçilmiş görünür. Nasıl: ikinci şehir seçiliyken sayfa çizilir ve o
/// satıra bakılır.
/// What: the chosen city of a list is already chosen on the page of the server. Why: otherwise the
/// first city looks chosen until the script loads. How: the page is drawn with the second city
/// chosen and that line is looked at.
#[test]
fn the_chosen_option_is_already_chosen_on_the_page() {
    let page = html(|| {
        let mut form = Form::new(Locale::TURKISH, [Field::choice("city")]);
        form.choose("city", Some("izmir"));
        let form = RwSignal::new(form);
        let cities = [("ankara", "Ankara"), ("izmir", "İzmir")];
        let options = cities
            .map(|(id, label)| (id.to_owned(), label.to_owned()))
            .to_vec();
        view! {
            <ThemeRoot theme=Theme::TUREVIA look=Look::Light locale=Locale::TURKISH>
                <FormView id="move" form on_submit=|_| ()>
                    <FormField name="city" label="Şehir" options=options />
                </FormView>
            </ThemeRoot>
        }
    });
    let chosen = page.split("<option").find(|one| one.contains("İzmir"));
    assert!(
        chosen.is_some_and(|one| one.contains(" selected")),
        "{page}"
    );
}

/// Neyi: boş satırın kapatılması ve metninin değişmesi. Niçin: biri hep seçili olan listede “Seçin”
/// satırı yanlış bir seçenek gibi durur; satır bütünüyle kalksaydı da seçim yokken ilk şehir seçilmiş
/// görünürdü. Nasıl: liste boş satırlı ve boş satırsız çizilir, ilk satırın yazısı ve nitelikleri
/// okunur.
/// What: the empty row can be turned off and its text changed. Why: in a list where one is always
/// chosen, a “Choose” row looks like a wrong option; and if the row were gone altogether, the first
/// city would look chosen while nothing is. How: the list is drawn with and without the empty row,
/// and the text and attributes of the first row are read.
#[test]
fn the_empty_row_is_optional_and_its_text_is_given() {
    let first = |empty_row: bool| {
        let page = html(move || {
            let form = Form::new(Locale::TURKISH, [Field::choice("branch")]);
            let options = vec![("06".to_owned(), "Ankara".to_owned())];
            view! {
                <ThemeRoot theme=Theme::TUREVIA look=Look::Light locale=Locale::TURKISH>
                    <FormView id="move" form=RwSignal::new(form) on_submit=|_| ()>
                        <FormField
                            name="branch"
                            label="Şube"
                            options=options
                            empty_row=empty_row
                            empty_text="Bütün şubeler"
                        />
                    </FormView>
                </ThemeRoot>
            }
        });
        let row = page.split("<option").nth(1).expect("satır yok").to_owned();
        assert!(
            row.contains("Bütün şubeler") && row.contains(" selected"),
            "{row}"
        );
        row
    };
    let (shown, hidden) = (first(true), first(false));
    assert!(
        !shown.contains(" hidden") && !shown.contains(" disabled"),
        "{shown}"
    );
    assert!(
        hidden.contains(" hidden") && hidden.contains(" disabled"),
        "{hidden}"
    );
}

/// Neyi: kayıtları sunucuda duran tablonun ilk çizimde bekler görünmesi. Niçin: soru sayfa tarayıcıda
/// açılınca gider; o ana kadar “kayıt yok” yazarsa kullanıcı listeyi boş sanır. Nasıl: tablo sunucuda
/// çizilir, yazılarına bakılır.
/// What: a table whose records are on a server looks like it is waiting in the first drawing. Why: the
/// query goes when the page opens in the browser; if it said “no records” until then, the user would
/// think the list is empty. How: the table is drawn on the server and its texts are checked.
#[test]
fn a_table_waits_for_the_server_in_the_first_drawing() {
    let page = html(|| {
        let table = RwSignal::new(Table::new([Column::text("name")]));
        view! {
            <ThemeRoot theme=Theme::TUREVIA look=Look::Light locale=Locale::TURKISH>
                {move || {
                    let records = Records::new(
                        table,
                        Remote::new(),
                        async |_| Err(Fault::new(Kind::Temporary)),
                    );
                    view! { <TableView label="Liste" table records heading=|_| "Ad".to_owned() /> }
                }}
            </ThemeRoot>
        }
    });
    assert!(page.contains("aria-busy=\"true\""), "{page}");
    assert!(!page.contains("Kayıt yok"));
}
