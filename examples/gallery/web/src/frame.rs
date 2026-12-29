//! Çerçevenin tek başına da kullanılan parçaları: menüler, açılan bölüm ve paneller.
//! The parts of the frame that are used alone too: menus, the folding section and panels.

use gallery_common::GalleryTexts;
use leptos::prelude::*;
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::shell::{Panel, Shortcut};
use turevia::theme::Icon;
use turevia::web::{
    Button, Card, Collapse, ContextMenu, MenuButton, MenuItem, Notice, Notices, PanelView,
    SplitButton, text, use_locale, use_notices, use_shortcuts,
};

/// Örnek menünün satırları.
/// The rows of the example menu.
fn menu(locale: Signal<Locale>, notices: Notices) -> Signal<Vec<MenuItem>> {
    let say = move |text: String| {
        notices.show(Notice::success(text));
    };
    Signal::derive(move || {
        let words = Words::of(&locale.get());
        let item = |label: &'static str| MenuItem::new(label, move || say(label.to_owned()));
        vec![
            item(words.open).icon(Icon::Folder),
            item(words.edit)
                .icon(Icon::Edit)
                .shortcut(Shortcut::new("F2")),
            item(words.copy)
                .icon(Icon::Copy)
                .shortcut(Shortcut::command("C")),
            item(words.upload).icon(Icon::Upload).disabled(true),
            item(words.delete)
                .icon(Icon::Delete)
                .shortcut(Shortcut::new("Delete"))
                .danger()
                .separated(),
        ]
    })
}

/// Menüler, ikili düğme, sağ tık menüsü ve açılan bölüm.
/// The menus, the split button, the right-click menu and the folding section.
#[component]
pub fn Menus() -> impl IntoView {
    let locale = use_locale();
    let notices = use_notices();
    let say = move |text: String| {
        notices.show(Notice::success(text));
    };
    let items = menu(locale, notices);
    view! {
        <Card>
            <div class="stack">
                <h2 class="tv-hidden">{text(|t: &GalleryTexts| t.menus)}</h2>
                <div class="row">
                    <MenuButton label=text(|w: &Words| w.options) items icon=Icon::More />
                    <SplitButton
                        label=text(|w: &Words| w.save)
                        icon=Icon::Save
                        items
                        on_press=move || say(Words::of(&locale.get_untracked()).save.to_owned())
                    />
                </div>
            </div>
        </Card>
            <ContextMenu label=text(|w: &Words| w.options) items>
                <div class="target" tabindex="0" role="group" aria-label=text(|t: &GalleryTexts| t.right_click)>
                    <p class="muted">{text(|t: &GalleryTexts| t.right_click)}</p>
                </div>
            </ContextMenu>
        <Collapse label=text(|t: &GalleryTexts| t.more_about)>
            <p class="plain">{text(|t: &GalleryTexts| t.about)}</p>
        </Collapse>
    }
}

/// Yan ve alt panel.
/// The side panel and the bottom panel.
#[component]
pub fn Panels() -> impl IntoView {
    let panel = RwSignal::new(Panel::new(300, 220, 480));
    let below = RwSignal::new(Panel::new(180, 120, 360).closed());
    use_shortcuts([
        (
            Shortcut::command("b").alt(),
            Callback::new(move |()| panel.update(Panel::toggle)),
        ),
        (
            Shortcut::command("j"),
            Callback::new(move |()| below.update(Panel::toggle)),
        ),
    ]);
    let page = move || {
        view! {
            <div class="target">
                <p class="muted">{text(|t: &GalleryTexts| t.panel_page)}</p>
            </div>
        }
    };
    view! {
        <div class="stack" id="panels">
            <h2 class="tv-hidden">{text(|t: &GalleryTexts| t.panels)}</h2>
            <div class="row">
                <Button
                    label=text(|w: &Words| w.details)
                    on_press=move || panel.update(Panel::toggle)
                />
                <Button
                    label=text(|t: &GalleryTexts| t.work_result)
                    on_press=move || below.update(Panel::toggle)
                />
            </div>
            <PanelView
                label=text(|t: &GalleryTexts| t.work_result)
                panel=below
                below=true
                page=move || {
                    view! {
                        <PanelView
                            label=text(|w: &Words| w.details)
                            panel
                            remember="turevia-gallery-details"
                            page
                        >
                            <p class="plain">{text(|t: &GalleryTexts| t.panel_help)}</p>
                        </PanelView>
                    }
                }
            >
                <p class="plain">{text(|t: &GalleryTexts| t.exported)}</p>
            </PanelView>
        </div>
    }
}
