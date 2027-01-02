//! Yapılamayan işin sayfadaki anlatımı.\
//! How work that could not be done is told on the page.

use accesskit::Role;
use iced::Element;
use turevia_messages::Words;
use turevia_theme::{Icon, size};
use turevia_validation::{Fault, Kind};

use crate::Button;
use crate::part::Part;
use crate::ui::Ui;

impl Ui {
    /// Yapılamayan işin sade cümlesi, hata kodu ve “Yeniden dene” düğmesi. Sayfa yüklenemediğinde
    /// içeriğin yerinde durur; beklenmeyen hatada da kullanılır. `text`, hazır cümlenin yerine geçer
    /// ve uygulamanın kendi türünde verilir.\
    /// The plain sentence of work that could not be done, the error code and a “Retry” button. It
    /// stands in place of the content when a page could not be loaded, and is used for an unexpected
    /// error too. `text` takes the place of the ready sentence and is given for the app's own kind.
    ///
    /// ```
    /// use iced::Element;
    /// use turevia_desktop::Ui;
    /// use turevia_validation::Fault;
    ///
    /// #[derive(Clone)]
    /// enum Message {
    ///     Load,
    /// }
    ///
    /// fn orders<'a>(ui: &Ui, fault: &Fault) -> Element<'a, Message> {
    ///     ui.fault(fault, None, Some(Message::Load))
    /// }
    /// ```
    pub fn fault<'a, Message: Clone + 'a>(
        &self,
        fault: &Fault,
        text: Option<&str>,
        on_retry: Option<Message>,
    ) -> Element<'a, Message> {
        let words = Words::of(&self.locale);
        let ready = words.fault(fault.kind).unwrap_or(words.fault_unexpected);
        let title = text.unwrap_or(ready);
        let code = words.fault_line(fault, &self.locale).unwrap_or_default();
        let icon = match fault.kind {
            Kind::SignInRequired | Kind::NotAllowed => Icon::Lock,
            Kind::NotFound => Icon::Search,
            _ => Icon::Warning,
        };
        let retry = on_retry.map(|message| {
            let button = Button::new(self, words.retry).icon(Icon::Refresh);
            button.on_press(message).into()
        });
        let told = format!("{title} {code}");
        let content = self.empty(Some(icon), title, &code, retry);
        iced::widget::container(Part::new(Role::Alert, told, content))
            .padding(size::GAP)
            .into()
    }
}
