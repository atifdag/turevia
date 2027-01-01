//! Tablonun Excel ve PDF seçeneklerini açan menü.\
//! The menu that opens the Excel and PDF options of a table.

use turevia_messages::Words;
use turevia_theme::Icon;

use crate::system::Export;
use crate::{MenuButton, MenuItem, Ui};

impl<Message: Clone> MenuButton<Message> {
    /// Excel ve PDF seçeneklerini açan “Dışa aktar” düğmesi. Seçileni ileti getirir, uygulama
    /// raporu kurup [`Export::give`] ile verir.\
    /// The “Export” button that opens the Excel and PDF options. The message brings the chosen one;
    /// the app builds the report and gives it with [`Export::give`].
    ///
    /// ```
    /// use turevia_desktop::{Export, MenuButton, Ui};
    /// use turevia_theme::Theme;
    ///
    /// let ui = Ui::new(Theme::TUREVIA, false);
    /// let menu: MenuButton<Export> = MenuButton::export(&ui, |export| export);
    /// ```
    pub fn export(ui: &Ui, on_choose: impl Fn(Export) -> Message) -> Self {
        let row = |name: &str, export| MenuItem::new(name).on_press(on_choose(export));
        let items = vec![
            row("Excel (.xlsx)", Export::Excel),
            row("PDF (.pdf)", Export::Pdf),
        ];
        Self::only_icon(ui, Icon::Download, Words::of(&ui.locale).export, items)
    }
}
