//! Öğeye, yalnız o öğenin bildiği ölçüyü ve rengi yazma.\
//! Writing a size or a color known only to one element onto that element.

use leptos::tachys::html::style::IntoStyle;
use leptos::tachys::renderer::Rndr;
use leptos::tachys::renderer::types::{CssStyleDeclaration, Element};

/// Tek öğenin stili. `style` özniteliğine yazılan metni tarayıcı, `style-src 'self'` diyen bir
/// güvenlik politikasında uygulamaz. Bu tür metni tarayıcının stil nesnesine verir; politika onu
/// engellemez.\
/// The style of one element. Under a security policy that says `style-src 'self'` the browser does
/// not apply text written to the `style` attribute. This type gives the text to the style object of
/// the browser, which the policy does not block.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Css(String);

/// Bildirimleri noktalı virgülle ayrılmış metinden stil kurar.\
/// Makes a style from text whose declarations are separated by semicolons.
pub(crate) fn css(text: impl Into<String>) -> Css {
    Css(text.into())
}

impl IntoStyle for Css {
    type AsyncOutput = Self;
    type State = (CssStyleDeclaration, Self);
    type Cloneable = Self;
    type CloneableOwned = Self;

    fn to_html(self, style: &mut String) {
        style.push_str(&self.0);
        style.push(';');
    }

    // Politika, sunucunun yazdığı özniteliği de uygulatmaz; stil burada yeniden verilir.
    // The policy does not let the attribute written by the server apply either; the style is given
    // again here.
    fn hydrate<const FROM_SERVER: bool>(self, element: &Element) -> Self::State {
        self.build(element)
    }

    fn build(self, element: &Element) -> Self::State {
        let style = Rndr::style(element);
        style.set_css_text(&self.0);
        (style, self)
    }

    fn rebuild(self, (style, now): &mut Self::State) {
        if self != *now {
            style.set_css_text(&self.0);
            *now = self;
        }
    }

    fn into_cloneable(self) -> Self::Cloneable {
        self
    }

    fn into_cloneable_owned(self) -> Self::CloneableOwned {
        self
    }

    fn dry_resolve(&mut self) {}

    async fn resolve(self) -> Self::AsyncOutput {
        self
    }

    fn reset((style, now): &mut Self::State) {
        style.set_css_text("");
        *now = Self::default();
    }
}
