//! Çerçevenin tek başına da kullanılan parçaları: menüler, açılan bölüm ve paneller.
//! The parts of the frame that are used alone too: menus, the folding section and panels.

use gallery_common::GalleryTexts;
use iced::widget::container;
use iced::{Element, Length};
use turevia::desktop::{Button, Collapse, ContextMenu, MenuButton, MenuItem, PanelView};
use turevia::desktop::{SplitButton, Ui};
use turevia::messages::Words;
use turevia::shell::{Panel, Shortcut};
use turevia::theme::{Icon, size};

pub struct Frame {
    side: Panel,
    below: Panel,
    chosen: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Side(Panel),
    Below(Panel),
    Chosen(&'static str),
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            side: Panel::new(300, 220, 480),
            below: Panel::new(180, 120, 360).closed(),
            chosen: None,
        }
    }
}

/// Örnek menünün satırları.
/// The rows of the example menu.
fn items(words: &Words) -> Vec<MenuItem<Event>> {
    let item = |label| MenuItem::new(label).on_press(Event::Chosen(label));
    vec![
        item(words.open).icon(Icon::Folder),
        item(words.edit)
            .icon(Icon::Edit)
            .shortcut(Shortcut::new("F2")),
        item(words.copy)
            .icon(Icon::Copy)
            .shortcut(Shortcut::command("C")),
        MenuItem::new(words.upload).icon(Icon::Upload),
        item(words.delete)
            .icon(Icon::Delete)
            .shortcut(Shortcut::new("Delete"))
            .danger()
            .separated(),
    ]
}

/// Sayfanın yerini tutan yazılı kutu.
/// A box with a text that stands in for the page.
fn target<'a>(ui: &Ui, text: &'static str) -> Element<'a, Event> {
    let text = container(ui.muted(text)).center_x(Length::Fill);
    ui.card(text.center_y(size::GAP * 16.0))
}

impl Frame {
    pub fn update(&mut self, event: Event) {
        match event {
            Event::Side(side) => self.side = side,
            Event::Below(below) => self.below = below,
            Event::Chosen(label) => self.chosen = Some(label.to_owned()),
        }
    }

    /// Menüler, ikili düğme, sağ tık menüsü ve açılan bölüm.
    /// The menus, the split button, the right-click menu and the folding section.
    pub fn menus(&self, ui: &Ui) -> Element<'_, Event> {
        let (texts, words) = (GalleryTexts::of(&ui.locale), Words::of(&ui.locale));
        let save = Button::new(ui, words.save).icon(Icon::Save);
        let save = save.on_press(Event::Chosen(words.save));
        let buttons = vec![
            MenuButton::new(ui, words.options, items(words))
                .icon(Icon::More)
                .into(),
            SplitButton::new(ui, save, items(words)).into(),
            ui.muted(self.chosen.clone().unwrap_or_default()).into(),
        ];
        let click = target(ui, texts.right_click);
        ui.column(vec![
            ui.row(buttons).wrap().into(),
            ContextMenu::new(ui, words.options, items(words), click).into(),
            Collapse::new(ui, texts.more_about, ui.text(texts.about)).into(),
        ])
        .spacing(size::GAP * 2.0)
        .into()
    }

    /// Yan ve alt panel.
    /// The side panel and the bottom panel.
    pub fn panels(&self, ui: &Ui) -> Element<'_, Event> {
        let (texts, words) = (GalleryTexts::of(&ui.locale), Words::of(&ui.locale));
        let turned = |mut panel: Panel| {
            panel.toggle();
            panel
        };
        let details = Button::new(ui, words.details).on_press(Event::Side(turned(self.side)));
        let result = Button::new(ui, texts.work_result);
        let result = result.on_press(Event::Below(turned(self.below)));
        let page = target(ui, texts.panel_page);
        let help = ui.text(texts.panel_help);
        let page = PanelView::new(ui, words.details, self.side, Event::Side, page, help);
        let done = ui.text(texts.exported);
        let page = PanelView::new(ui, texts.work_result, self.below, Event::Below, page, done);
        ui.column(vec![
            ui.row(vec![details.into(), result.into()]).into(),
            page.below().into(),
        ])
        .spacing(size::GAP * 2.0)
        .into()
    }
}
