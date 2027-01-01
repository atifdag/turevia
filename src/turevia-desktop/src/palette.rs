//! Uygulamanın bütün sayfalarını ve işlerini arayan pencere.\
//! The window that searches all pages and actions of the app.

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::{Column, container};
use iced::{Border, Element, Length};
use turevia_messages::Words;
use turevia_shell::{Command, MenuKey, Palette};
use turevia_theme::{Icon, size};
use turevia_validation::Input;

use crate::choice::Line;
use crate::dialog::Opened;
use crate::local::Wish;
use crate::part::Part;
use crate::short::Short;
use crate::ui::{Ui, paint};
use crate::{Naming, TextBox};

/// Bir kerede gösterilen en çok iş.\
/// The most actions shown at once.
const MOST: usize = 50;

/// Listenin en çok yüksekliği.\
/// The largest height of the list.
const HEIGHT: f32 = 384.0;

const EDGE: f32 = size::GAP / 2.0;

/// Pencerede olan.\
/// What happens in the window.
#[derive(Debug, Clone)]
pub(crate) enum Seek {
    Typed(Input),
    Key(MenuKey),
    Hover(usize),
    Pick(Option<usize>),
}

/// Aramanın durumu; son kullanılanları pencere kapanınca da tutar.\
/// The state of the search; it keeps the recent ones after the window closes too.
pub(crate) struct Finder {
    palette: Palette,
    input: Input,
    list: Id,
}

impl Finder {
    pub(crate) fn new() -> Self {
        Self {
            palette: Palette::default(),
            input: Input::default(),
            list: Id::unique(),
        }
    }

    /// Boş aramayla başlar.\
    /// Begins with an empty search.
    pub(crate) fn clear(&mut self) {
        self.palette.search("");
        self.input = Input::default();
    }

    fn found<'a>(&self, commands: &'a [Command]) -> Vec<&'a Command> {
        let found = self.palette.found(commands);
        found.into_iter().take(MOST).collect()
    }

    /// Olanı işler; iş seçildiyse kısa adını verir.\
    /// Works in what happened; gives the short name of the action if one was chosen.
    pub(crate) fn step(&mut self, seek: Seek, commands: &[Command]) -> (Option<String>, Wish) {
        match seek {
            Seek::Typed(input) => {
                self.palette.search(input.text.clone());
                self.input = input;
                return (None, Wish::show(self.list.clone(), 0.0, size::BUTTON));
            }
            Seek::Key(key) => {
                let count = self.found(commands).len();
                self.palette.press(key, count);
                #[expect(clippy::cast_precision_loss, reason = "en çok 50 satır vardır")]
                let top = EDGE + self.palette.at() as f32 * size::BUTTON;
                return (None, Wish::show(self.list.clone(), top, size::BUTTON));
            }
            Seek::Hover(at) => self.palette.point(at),
            Seek::Pick(at) => {
                let found = self.found(commands);
                let id = found.get(at.unwrap_or(self.palette.at()));
                if let Some(id) = id.map(|command| command.id.clone()) {
                    self.palette.choose(&id);
                    return (Some(id), Wish::NONE);
                }
            }
        }
        (None, Wish::NONE)
    }

    pub(crate) fn view<'a, Message: Clone + 'a>(
        &self,
        ui: &Ui,
        commands: &[Command],
        on_seek: impl Fn(Seek) -> Message + 'a,
        on_close: Message,
    ) -> Opened<'a, Message> {
        let (words, colors) = (Words::of(&ui.locale), *ui.colors());
        let label = words.search_commands;
        let search = TextBox::new(
            ui,
            &Naming::new(label).bare(),
            self.input.clone(),
            Seek::Typed,
        );
        let search = search.placeholder(label).icon(Icon::Search).list(true);
        let search = search.on_key(|key| {
            Some(match key {
                Named::ArrowUp => Seek::Key(MenuKey::Up),
                Named::ArrowDown => Seek::Key(MenuKey::Down),
                Named::Enter => Seek::Pick(None),
                _ => return None,
            })
        });
        let found = self.found(commands);
        let list: Element<'a, Seek> = if found.is_empty() {
            let told = Part::new(Role::Status, words.no_results, ui.muted(words.no_results));
            container(told.live()).padding(size::GAP * 1.5).into()
        } else {
            let rows = found.iter().enumerate();
            let rows = rows.map(|(at, command)| self.row(ui, at, command));
            let rows = container(Column::with_children(rows)).padding([EDGE, size::GAP]);
            let area = ui.bare_scroll(rows).width(Length::Fill);
            let area = area.id(self.list.clone());
            let area = container(area).max_height(HEIGHT);
            Part::new(Role::ListBox, label, area).into()
        };
        let search = container(search).padding(size::GAP);
        let content = ui
            .column(vec![search.into(), ui.separator(), list])
            .spacing(0);
        let content = container(content).padding(1).style(move |_| {
            container::background(paint(colors.surface)).border(Border {
                color: paint(colors.line),
                width: 1.0,
                radius: size::PANEL_RADIUS.into(),
            })
        });
        let mut part = Part::new(Role::Dialog, label, content);
        part.facts.modal = true;
        Opened {
            width: 480.0,
            high: true,
            on_away: Some(on_close.clone()),
            on_close: Some(on_close),
            content: Element::from(part).map(on_seek),
        }
    }

    fn row<'a>(&self, ui: &Ui, at: usize, command: &Command) -> Element<'a, Seek> {
        let current = self.palette.at() == at;
        let mut items = vec![ui.filling(Short::new(ui, command.label.clone()))];
        if !command.group.is_empty() {
            let group = ui.muted(command.group.clone()).size(size::SMALL_TEXT);
            items.push(group.into());
        }
        if let Some(shortcut) = &command.shortcut {
            let words = shortcut.label(cfg!(target_os = "macos"));
            items.push(ui.muted(words).size(size::SMALL_TEXT).into());
        }
        let line = Line {
            content: ui.row(items).into(),
            chosen: false,
            current,
            message: Some(Seek::Pick(Some(at))),
        };
        let mut told = command.label.clone();
        if !command.group.is_empty() {
            told = format!("{told}, {}", command.group);
        }
        let mut part = Part::new(Role::ListBoxOption, told, line.draw(ui));
        part.facts.selected = Some(current);
        part.facts.current = current;
        if !current {
            part = part.on_hover(Seek::Hover(at));
        }
        part.on_press(Seek::Pick(Some(at))).into()
    }
}
