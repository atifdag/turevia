use leptos::ev::Event;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_form::Keyboard;
use turevia_messages::Words;
use turevia_theme::Icon;
use turevia_validation::Input;
use web_sys::{HtmlInputElement, HtmlTextAreaElement, InputEvent};

use crate::frame::Naming;
use crate::{IconButton, use_locale};

/// Yazı kutusu. Yazılanı düzelten uygulamada imleç yerinde kalır.\
/// Text box. The caret stays in place in an app that corrects what is typed.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_messages::Words;
/// use turevia_validation::Input;
/// use turevia_web::{FieldFrame, TextBox, text};
///
/// #[component]
/// fn Name() -> impl IntoView {
///     let name = RwSignal::new(String::new());
///     view! {
///         <FieldFrame id="name" label=text(|w: &Words| w.full_name)>
///             <TextBox
///                 value=name
///                 on_edit=move |typed: Input| {
///                     name.set(typed.text.clone());
///                     typed
///                 }
///             />
///         </FieldFrame>
///     }
/// }
/// ```
#[component]
pub fn TextBox(
    /// Kutudaki yazı.\
    /// The text in the box.
    #[prop(into)]
    value: Signal<String>,
    /// Kullanıcı yazınca kutunun yeni halini alır, gösterilecek halini verir.\
    /// Takes the new state of the box when the user types and gives the state to show.
    #[prop(into)]
    on_edit: Callback<Input, Input>,
    /// Çerçeve dışında kullanılınca ekran okuyucuda okunan adı.\
    /// The name read by the screen reader when used outside a frame.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// Ekran klavyesi.\
    /// The on-screen keyboard.
    #[prop(default = Keyboard::Text)]
    keyboard: Keyboard,
    /// Yazı her dilde soldan sağa mı durur?\
    /// Does the text run left to right in every language?
    #[prop(optional)]
    left_to_right: bool,
    /// Parola mı? Göster ve gizle düğmesi eklenir.\
    /// Is it a password? A show and hide button is added.
    #[prop(optional)]
    secret: bool,
    /// Çok satırlı mı?\
    /// Does it have several lines?
    #[prop(optional)]
    long: bool,
    /// Tarayıcının kendiliğinden dolduracağı bilgi: `email`, `given-name`, `new-password`.\
    /// What the browser fills in by itself: `email`, `given-name`, `new-password`.
    #[prop(optional, into)]
    autocomplete: MaybeProp<String>,
    /// Yazının sonunda duran birim, örneğin `%`.\
    /// The unit at the end of the text, for example `%`.
    #[prop(optional, into)]
    unit: MaybeProp<String>,
    /// Yazının başında duran işaret, örneğin `₺`.\
    /// The sign at the start of the text, for example `₺`.
    #[prop(optional, into)]
    sign: MaybeProp<String>,
    /// Okunur ama değiştirilemez mi?\
    /// Can it be read but not changed?
    #[prop(optional, into)]
    locked: Signal<bool>,
    /// Kutunun sonunda duran düğme.\
    /// The button at the end of the box.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let naming = Naming::new(label);
    let shown = RwSignal::new(false);
    let words = use_locale();
    let direction = move || {
        if left_to_right {
            return Some("ltr");
        }
        value.with(|value| (!value.is_empty()).then_some("auto"))
    };
    let typed = move |event: Event| {
        // Birkaç tuşla yazılan harf bitmeden kutuya dokunulmaz.
        // The box is not touched before a letter written with several keys is complete.
        let writing = event
            .dyn_ref::<InputEvent>()
            .is_some_and(InputEvent::is_composing);
        if !writing && let Some(field) = Typed::of(&event) {
            let input = field.read();
            let now = on_edit.run(input.clone());
            if now != input {
                field.write(&now);
            }
        }
    };
    let field = if long {
        view! {
            <textarea
                rows="4"
                id=naming.id()
                dir=direction
                placeholder=move || naming.placeholder()
                prop:value=move || value.get()
                readonly=move || locked.get()
                autocomplete=move || autocomplete.get()
                aria-label=move || naming.label()
                aria-describedby=move || naming.described_by()
                aria-invalid=move || naming.invalid()
                aria-required=move || naming.required()
                on:input=typed
                on:compositionend=move |event| typed(event.into())
            >
                {value.get_untracked()}
            </textarea>
        }
        .into_any()
    } else {
        view! {
            <input
                type=move || if secret && !shown.get() { "password" } else { "text" }
                inputmode=match keyboard {
                    Keyboard::Email => Some("email"),
                    Keyboard::Phone => Some("tel"),
                    Keyboard::Digits | Keyboard::Code => Some("numeric"),
                    Keyboard::Decimal => Some("decimal"),
                    _ => None,
                }
                id=naming.id()
                dir=direction
                placeholder=move || naming.placeholder()
                value=value.get_untracked()
                prop:value=move || value.get()
                readonly=move || locked.get()
                autocomplete=move || autocomplete.get()
                autocapitalize=match keyboard {
                    Keyboard::Capitals => Some("characters"),
                    _ => left_to_right.then_some("off"),
                }
                spellcheck=left_to_right.then_some("false")
                aria-label=move || naming.label()
                aria-describedby=move || naming.described_by()
                aria-invalid=move || naming.invalid()
                aria-required=move || naming.required()
                on:input=typed
                on:compositionend=move |event| typed(event.into())
            />
        }
        .into_any()
    };
    let reveal = secret.then(|| {
        let icon = move || if shown.get() { Icon::Hide } else { Icon::Show };
        let label = Signal::derive(move || {
            let words = Words::of(&words.get());
            let word = if shown.get() {
                words.hide_password
            } else {
                words.show_password
            };
            word.to_owned()
        });
        view! { <IconButton icon=Signal::derive(icon) label on_press=move || shown.update(|on| *on = !*on) /> }
    });
    view! {
        <div class="tv-box">
            {move || sign.get().map(|sign| view! { <span class="tv-unit">{sign}</span> })}
            {field}
            {move || unit.get().map(|unit| view! { <span class="tv-unit">{unit}</span> })}
            {reveal}
            {children.map(|children| children())}
        </div>
    }
}

/// Olayın geldiği yazı öğesi.\
/// The text element the event came from.
enum Typed {
    Line(HtmlInputElement),
    Lines(HtmlTextAreaElement),
}

impl Typed {
    fn of(event: &Event) -> Option<Self> {
        let target = event.target()?;
        match target.dyn_into::<HtmlInputElement>() {
            Ok(line) => Some(Self::Line(line)),
            Err(target) => target.dyn_into().ok().map(Self::Lines),
        }
    }

    fn read(&self) -> Input {
        let (text, caret) = match self {
            Self::Line(one) => (one.value(), one.selection_start()),
            Self::Lines(one) => (one.value(), one.selection_start()),
        };
        let caret = caret.ok().flatten();
        let caret = caret.map_or(usize::MAX, |units| letters(&text, units as usize));
        Input::new(text, caret)
    }

    fn write(&self, input: &Input) {
        let caret = units(&input.text, input.caret);
        let caret = u32::try_from(caret).unwrap_or(u32::MAX);
        let _ = match self {
            Self::Line(one) => {
                one.set_value(&input.text);
                one.set_selection_range(caret, caret)
            }
            Self::Lines(one) => {
                one.set_value(&input.text);
                one.set_selection_range(caret, caret)
            }
        };
    }
}

/// Tarayıcı imleci UTF-16 birimiyle sayar; kurallar karakterle.\
/// The browser counts the caret in UTF-16 units; the rules count characters.
fn letters(text: &str, units: usize) -> usize {
    let mut seen = 0;
    let before = text.chars().take_while(|letter| {
        seen += letter.len_utf16();
        seen <= units
    });
    before.count()
}

fn units(text: &str, letters: usize) -> usize {
    text.chars().take(letters).map(char::len_utf16).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: imlecin yerinin tarayıcı ile Rust arasında çevrilmesi. Niçin: tarayıcı bazı işaretleri
    /// iki sayar; çevrilmezse imleç yanlış harfe gider. Nasıl: böyle bir işareti olan yazıda yerler
    /// iki yönde çevrilir.
    /// What: the place of the caret is turned between the browser and Rust. Why: the browser counts
    /// some signs as two, and without turning the caret goes to a wrong letter. How: places are
    /// turned both ways in a text that has such a sign.
    #[test]
    fn the_caret_is_counted_in_characters() {
        let text = "a\u{1D11E}b";
        assert_eq!([0, 1, 3, 4].map(|at| letters(text, at)), [0, 1, 2, 3]);
        assert_eq!([0, 1, 2, 3].map(|at| units(text, at)), [0, 1, 3, 4]);
    }
}
