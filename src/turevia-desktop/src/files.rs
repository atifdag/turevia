//! Dosya seçme alanı ve seçilen dosyaların listesi.
//! The area for choosing files and the list of the chosen ones.

use std::path::PathBuf;

use accesskit::Role;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::widget::{Column, Space, container, row};
use iced::{Border, Element, Event, Length, Rectangle, Size, Theme, Vector, mouse, window};
use turevia_form::{File, FileState};
use turevia_locale::{Locale, fill};
use turevia_messages::Words;
use turevia_theme::{Icon, size};

use crate::Button;
use crate::choice::one_line;
use crate::frame::Naming;
use crate::part::Part;
use crate::ui::{Ui, paint};

/// Dosya seçme alanında olan.
/// What happened in the area for choosing files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileEvent {
    /// Kullanıcı dosya seçmek istiyor; pencereyi uygulama açar.
    /// The user wants to choose files; the app opens the window.
    Choose,
    /// Pencereye dosya bırakıldı.
    /// Files were dropped on the window.
    Dropped(Vec<PathBuf>),
    /// Dosya listeden kaldırıldı.
    /// A file was removed from the list.
    Remove(u64),
    /// Gönderilemeyen dosya yeniden denensin.
    /// A file that could not be sent is to be tried again.
    Retry(u64),
}

/// Dosya seçme düğmesi, bırakma alanı ve seçilenlerin listesi. Dosyaları uygulama gönderir.
/// The button for choosing files, the drop area and the list of the chosen ones. The app sends the
/// files.
///
/// İşletim sistemi bırakılan dosyanın yerini söylemez; dosya, penceredeki ilk açık alana girer.
/// The operating system does not tell where a file is dropped; it goes to the first open area in
/// the window.
pub struct FilePicker<'a, Message> {
    ui: Ui,
    naming: Naming,
    files: Vec<File>,
    on_event: Box<dyn Fn(FileEvent) -> Message + 'a>,
}

impl<'a, Message: Clone + 'a> FilePicker<'a, Message> {
    /// Seçilen dosyalarla bir alan.
    /// An area with the chosen files.
    pub fn new(
        ui: &Ui,
        naming: &Naming,
        files: &[File],
        on_event: impl Fn(FileEvent) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            naming: naming.clone(),
            files: files.to_vec(),
            on_event: Box::new(on_event),
        }
    }

    fn line(&self, file: &File) -> Element<'a, Message> {
        let ui = &self.ui;
        let (words, colors) = (Words::of(&ui.locale), ui.colors());
        let (icon, tone) = match file.state {
            FileState::Done => (Icon::Success, colors.success),
            FileState::Failed => (Icon::Error, colors.danger),
            _ => (Icon::File, colors.muted),
        };
        let told = told(file.state, &ui.locale);
        let state = ui.muted(told.clone()).size(size::SMALL_TEXT);
        let state = if file.state == FileState::Failed {
            state.color(paint(colors.danger))
        } else {
            state
        };
        let bytes = ui.locale.numbers.format_bytes(file.size);
        let name = ui
            .column(vec![
                one_line(ui, ui.text(file.name.clone()), size::TEXT),
                ui.muted(bytes.clone()).size(size::SMALL_TEXT).into(),
            ])
            .spacing(0);
        let mut items = vec![ui.icon(icon, tone), name.into(), state.into()];
        let mut act = |icon, word, event| {
            let button = Button::only_icon(ui, icon, format!("{word}: {}", file.name));
            let button = if self.naming.locked {
                button
            } else {
                button.on_press((self.on_event)(event))
            };
            items.push(button.into());
        };
        if file.state == FileState::Failed {
            act(Icon::Refresh, words.retry, FileEvent::Retry(file.id));
        }
        act(Icon::Close, words.remove, FileEvent::Remove(file.id));
        let mut lines = vec![ui.row(items).into()];
        if let FileState::Sending(part) = file.state {
            lines.push(progress(ui, part));
        }
        let content = container(ui.column(lines).spacing(size::GAP / 2.0));
        let content = content
            .padding(size::GAP / 2.0)
            .width(Length::Fill)
            .center_y(Length::Shrink);
        let mut part = Part::new(
            Role::ListItem,
            format!("{}, {bytes}, {told}", file.name),
            content,
        );
        part.facts.live = file.state == FileState::Failed;
        part.into()
    }
}

/// Gönderilme çizgisi.
/// The line of how much has been sent.
fn progress<'a, Message: 'a>(ui: &Ui, percent: u8) -> Element<'a, Message> {
    const LINE: f32 = 4.0;
    let (accent, ground) = (paint(ui.colors().accent), paint(ui.colors().line));
    let percent = u16::from(percent.min(100));
    let bar = |share: u16, color| {
        let bar = container(Space::new().width(Length::Fill).height(LINE));
        let bar = bar.width(Length::FillPortion(share));
        bar.style(move |_| container::background(color).border(iced::border::rounded(LINE / 2.0)))
    };
    let (done, rest) = (bar(percent, accent), bar(100 - percent, ground));
    match percent {
        0 => rest.into(),
        100 => done.into(),
        _ if ui.rtl() => row![rest, done].into(),
        _ => row![done, rest].into(),
    }
}

fn told(state: FileState, locale: &Locale) -> String {
    let words = Words::of(locale);
    match state {
        FileState::Waiting => words.waiting.to_owned(),
        FileState::Sending(part) => {
            fill(words.percent, locale, &[("value", i64::from(part).into())])
        }
        FileState::Done => words.uploaded.to_owned(),
        FileState::Failed => words.failed.to_owned(),
    }
}

impl<'a, Message: Clone + 'a> From<FilePicker<'a, Message>> for Element<'a, Message> {
    fn from(own: FilePicker<'a, Message>) -> Self {
        let (ui, naming) = (own.ui, own.naming.clone());
        let words = Words::of(&ui.locale);
        let colors = *ui.colors();
        let lines: Vec<Element<'a, Message>> =
            own.files.iter().map(|file| own.line(file)).collect();
        let mut choose = Button::new(&ui, words.choose_files);
        if !naming.locked {
            choose = choose.on_press((own.on_event)(FileEvent::Choose));
        }
        if let Some(id) = &naming.id {
            choose = choose.id(id.clone());
        }
        let top = Column::with_children(vec![
            ui.icon(Icon::Upload, colors.muted),
            ui.text(words.drop_files).into(),
            choose.into(),
        ]);
        let edge = if naming.is_wrong() {
            colors.danger
        } else {
            colors.control
        };
        let area = move |over: bool| {
            let (ground, edge) = if over {
                (colors.selected, colors.accent)
            } else {
                (colors.field, edge)
            };
            container::background(paint(ground)).border(Border {
                color: paint(edge),
                width: 1.0,
                radius: size::CONTROL_RADIUS.into(),
            })
        };
        let top = container(top.spacing(size::GAP).align_x(iced::Alignment::Center))
            .center_x(Length::Fill)
            .padding(size::GAP * 2.0);
        let on_event = own.on_event;
        let drop = Drop {
            content: top.into(),
            area: Box::new(area),
            on_drop: (!naming.locked).then(|| -> Box<dyn Fn(Vec<PathBuf>) -> Message + 'a> {
                Box::new(move |all| on_event(FileEvent::Dropped(all)))
            }),
        };
        let mut parts = vec![Element::new(drop)];
        if !lines.is_empty() {
            let list = ui.column(lines).spacing(0);
            parts.push(Part::new(Role::List, words.chosen, list).into());
        }
        let mut group = Part::new(Role::Group, "", ui.column(parts));
        group.facts = naming.facts(Role::Group);
        naming.headed(&ui, group)
    }
}

/// Dosya bırakılan alan.
/// The area files are dropped on.
struct Drop<'a, Message> {
    content: Element<'a, Message>,
    area: Box<dyn Fn(bool) -> container::Style + 'a>,
    on_drop: Option<Box<dyn Fn(Vec<PathBuf>) -> Message + 'a>>,
}

#[derive(Default)]
struct State {
    over: bool,
    /// Dosyalar tek tek gelir; hepsi bir arada bildirilir.
    /// The files come one by one; they are told all together.
    dropped: Vec<PathBuf>,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Drop<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.children[0].diff(&self.content);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let content = self.content.as_widget_mut();
        content.update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        let Some(on_drop) = &self.on_drop else {
            return;
        };
        let state: &mut State = tree.state.downcast_mut();
        match event {
            Event::Window(window::Event::FileHovered(_)) if !shell.is_event_captured() => {
                state.over = true;
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Window(window::Event::FileDropped(path)) if !shell.is_event_captured() => {
                state.over = false;
                state.dropped.push(path.clone());
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Window(window::Event::FilesHoveredLeft) => {
                state.over = false;
                shell.request_redraw();
            }
            Event::Window(window::Event::RedrawRequested(_)) if !state.dropped.is_empty() => {
                shell.publish(on_drop(std::mem::take(&mut state.dropped)));
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let content = self.content.as_widget();
        content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let ground = (self.area)(tree.state.downcast_ref::<State>().over);
        container::draw_background(renderer, &ground, layout.bounds());
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let content = self.content.as_widget_mut();
        content.overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
