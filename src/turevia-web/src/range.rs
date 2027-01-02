use leptos::prelude::*;
use turevia_form::Slider;
use turevia_messages::Words;
use turevia_theme::{Icon, SERIES};
use turevia_validation::Input;

use crate::css::css;
use crate::frame::Naming;
use crate::{IconView, TextBox, text, use_locale};

/// Sürgü; değeri yanında yazar.\
/// Slider; its value is written next to it.
#[component]
pub fn Range(
    /// Çerçeve dışında kullanılınca ekran okuyucuda okunan adı.\
    /// The name read by the screen reader when used outside a frame.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// Uçları ve adımı.\
    /// Its ends and step.
    slider: Slider,
    /// Değeri.\
    /// Its value.
    #[prop(into)]
    value: Signal<i64>,
    /// Değeri değişince yapılacak iş.\
    /// What to do when its value changes.
    #[prop(into)]
    on_change: Callback<i64>,
    /// Değerin yanında duran birim, örneğin `%`.\
    /// The unit next to the value, for example `%`.
    #[prop(optional, into)]
    unit: MaybeProp<String>,
) -> impl IntoView {
    let naming = Naming::new(label);
    let locale = use_locale();
    let written = Signal::derive(move || {
        let number = locale.get().numbers.format(value.get(), 0);
        match unit.get() {
            Some(unit) => format!("{number} {unit}"),
            None => number,
        }
    });
    view! {
        <div class="tv-range">
            <input
                type="range"
                min=slider.min.to_string()
                max=slider.max.to_string()
                step=slider.step.to_string()
                id=naming.id()
                value=value.get_untracked().to_string()
                prop:value=move || value.get().to_string()
                aria-label=move || naming.label()
                aria-valuetext=move || written.get()
                aria-describedby=move || naming.described_by()
                on:input=move |event| {
                    if let Ok(now) = event_target_value(&event).parse() {
                        on_change.run(now);
                    }
                    event_target::<web_sys::HtmlInputElement>(&event)
                        .set_value(&value.get_untracked().to_string());
                }
            />
            <span class="tv-value" aria-hidden="true">
                {move || written.get()}
            </span>
        </div>
    }
}

/// Hazır renkler listesinin kimliği. Bütün renk kutuları aynı listeyi taşır.\
/// The identity of the list of ready colors. All color boxes carry the same list.
const READY: &str = "tv-ready-colors";

/// Renk kutusu: rengin yazısı ve hazır renkleri de gösteren tarayıcının renk seçicisi.\
/// Color box: the text of the color and the browser's color picker, which shows the ready colors
/// too.
#[component]
pub fn ColorBox(
    /// Kutudaki yazı.\
    /// The text in the box.
    #[prop(into)]
    value: Signal<String>,
    /// Okunan renk, `#1A2B3C` biçiminde.\
    /// The color read, in the form `#1A2B3C`.
    #[prop(into)]
    color: Signal<Option<String>>,
    /// Kullanıcı yazınca veya renk seçince kutunun yeni halini alır, gösterilecek halini verir.\
    /// Takes the new state of the box when the user types or picks and gives the state to show.
    #[prop(into)]
    on_edit: Callback<Input, Input>,
    /// Çerçeve dışında kullanılınca ekran okuyucuda okunan adı.\
    /// The name read by the screen reader when used outside a frame.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// Okunur ama değiştirilemez mi?\
    /// Can it be read but not changed?
    #[prop(optional, into)]
    locked: Signal<bool>,
) -> impl IntoView {
    let choose = text(|w: &Words| w.choose_color);
    let sample = move || color.get();
    let color = move || {
        color
            .get()
            .unwrap_or_else(|| "#000000".to_owned())
            .to_lowercase()
    };
    view! {
        <TextBox value on_edit label locked left_to_right=true>
            {move || {
                sample()
                    .map(|color| {
                        let style = format!("background:{color}");
                        view! { <span class="tv-swatch" style=css(style) aria-hidden="true"></span> }
                    })
            }}
            <span class="tv-button tv-quiet tv-only-icon tv-pick-color">
                <input
                    type="color"
                    list=READY
                    value=untrack(color)
                    prop:value=color
                    aria-label=move || choose.get()
                    disabled=move || locked.get()
                    on:input=move |event| {
                        on_edit.run(Input::at_end(event_target_value(&event).to_uppercase()));
                    }
                />
                <datalist id=READY>
                    {SERIES
                        .iter()
                        .map(|one| view! { <option value=one.light.to_string()></option> })
                        .collect_view()}
                </datalist>
                <IconView icon=Icon::Palette />
            </span>
        </TextBox>
    }
}
