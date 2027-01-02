//! Bildirimler, pencereler, rozetler ve bekleme parçaları. Silme taklittir.
//! Notices, windows, badges and the waiting parts. Deleting is imitated.

use gallery_common::{GalleryTexts, notice_looks, notice_places};
use iced::{Element, Task};
use turevia::desktop::{
    Button, Checkbox, Dialog, Naming, Notice, NoticeEvent, NoticeLook, NoticePlace, NoticeStyle,
    Notices, Segments, TextBox, Ui,
};
use turevia::locale::{Locale, fill};
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Tone, size};
use turevia::validation::{Fault, Input, Kind};

use crate::sample::wait;

pub struct Feedback {
    notices: Notices<Event>,
    place: NoticePlace,
    look: NoticeLook,
    closable: bool,
    open: Option<Open>,
    deleting: bool,
    unread: u32,
    name: Input,
}

/// Açık pencere.
/// The open window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Open {
    Delete,
    Edit,
}

#[derive(Debug, Clone)]
pub enum Event {
    Show(Tone),
    Place(NoticePlace),
    Look(NoticeLook),
    Closable(bool),
    Say(String),
    Notice(NoticeEvent),
    Open(Open),
    Close,
    Delete,
    Deleted,
    Restore,
    Name(Input),
    Save,
    Unread(u32),
    Crash,
    Fault,
}

impl Default for Feedback {
    fn default() -> Self {
        Self {
            notices: Notices::default(),
            place: NoticePlace::default(),
            look: NoticeLook::default(),
            closable: true,
            open: None,
            deleting: false,
            unread: 3,
            name: Input::at_end("Ada Brook"),
        }
    }
}

impl Feedback {
    /// Bildirimleri seçilen yere ve görünüşe getirir, sonucu bir örnekle gösterir.
    /// Brings the notices to the chosen place and look and shows the result with an example.
    fn restyle(&mut self, texts: &GalleryTexts) {
        let style = NoticeStyle::new(self.place, self.look);
        self.notices.set_style(if self.closable {
            style
        } else {
            style.without_close()
        });
        self.notices.show(Notice::success(texts.notice_saved));
    }

    pub fn update(&mut self, event: Event, locale: &Locale) -> Task<Event> {
        let texts = GalleryTexts::of(locale);
        match event {
            Event::Show(tone) => {
                let text = match tone {
                    Tone::Plain | Tone::Info => texts.notice_later,
                    Tone::Success => texts.notice_saved,
                    Tone::Warning => texts.notice_space,
                    Tone::Danger => texts.notice_failed,
                };
                self.notices.show(Notice::new(tone, text));
            }
            Event::Place(place) => {
                self.place = place;
                self.restyle(texts);
            }
            Event::Look(look) => {
                self.look = look;
                self.restyle(texts);
            }
            Event::Closable(closable) => {
                self.closable = closable;
                self.restyle(texts);
            }
            Event::Say(text) => {
                self.notices.show(Notice::success(text));
            }
            Event::Notice(event) => {
                if let Some(event) = self.notices.update(event) {
                    return self.update(event, locale);
                }
            }
            Event::Open(open) => self.open = Some(open),
            Event::Close => self.open = None,
            Event::Delete => {
                self.deleting = true;
                return wait(Event::Deleted);
            }
            Event::Deleted => {
                (self.deleting, self.open) = (false, None);
                let undo = Words::of(locale).undo;
                let deleted = Notice::success(texts.deleted).action(undo, Event::Restore);
                self.notices.show(deleted);
            }
            Event::Restore => {
                self.notices.show(Notice::success(texts.restored));
            }
            Event::Name(name) => self.name = name,
            Event::Save => {
                self.open = None;
                self.notices.show(Notice::success(texts.notice_saved));
            }
            Event::Unread(unread) => self.unread = unread,
            Event::Crash => panic!("gallery crash"),
            Event::Fault => {
                let notice = Notice::fault(&Kind::NotFound.into(), locale);
                self.notices.show(notice);
            }
        }
        Task::none()
    }

    pub fn view(&self, ui: &Ui) -> Element<'_, Event> {
        let (texts, words) = (GalleryTexts::of(&ui.locale), Words::of(&ui.locale));
        let button = |label: &str, event| Button::new(ui, label).on_press(event);
        let kinds = [
            (words.info, Tone::Info),
            (words.success, Tone::Success),
            (words.warning, Tone::Warning),
            (words.error, Tone::Danger),
        ];
        let kinds = kinds.map(|(label, tone)| button(label, Event::Show(tone)).into());
        let (places, looks) = (notice_places(&ui.locale), notice_looks(&ui.locale));
        let closable = Naming::new(texts.notice_closable);
        let styles = vec![
            Segments::new(ui, texts.notice_place, places, &self.place, Event::Place).into(),
            Segments::new(ui, texts.notice_look, looks, &self.look, Event::Look).into(),
            Checkbox::new(ui, &closable, self.closable, Event::Closable)
                .switch()
                .into(),
        ];
        let unread = [("count", i64::from(self.unread).into())];
        let unread = fill(texts.unread, &ui.locale, &unread);
        let messages = button(words.messages, Event::Unread(0));
        let windows = vec![
            button(texts.edit_title, Event::Open(Open::Edit))
                .icon(Icon::Edit)
                .into(),
            button(words.delete, Event::Open(Open::Delete))
                .icon(Icon::Delete)
                .into(),
            ui.count_badge(self.unread, unread, messages),
        ];
        let badges = vec![
            ui.badge(texts.paid, Tone::Success),
            ui.badge(texts.pending, Tone::Warning),
            ui.badge(texts.late, Tone::Danger),
            ui.badge(texts.draft, Tone::Plain),
            ui.active_badge(texts.active),
        ];
        let retry = button(words.retry, Event::Show(Tone::Info)).into();
        let refresh = button(words.refresh, Event::Unread(120)).icon(Icon::Refresh);
        let parts = vec![
            ui.strong_text(texts.feedback).into(),
            ui.alert(Tone::Warning, texts.offline, Some(retry)),
            ui.row(styles).wrap().into(),
            ui.row(kinds.into()).wrap().into(),
            ui.row(windows).wrap().into(),
            ui.row(badges).wrap().into(),
            ui.progress(texts.exporting, Some(60)),
            ui.progress(texts.connecting, None),
            ui.loading(None),
            ui.skeleton(2),
            ui.empty(
                Some(Icon::File),
                words.no_messages,
                texts.no_messages_help,
                Some(refresh.into()),
            ),
            ui.fault(
                &Fault::new(Kind::Temporary).code("7K3M9QX2V0AB"),
                None,
                Some(Event::Fault),
            ),
            // Uygulamayı beklenmeyen bir hatayla durdurur; hata sayfası ve kodu görünür.
            // Stops the app with an unexpected error; the error page and its code are seen.
            button(texts.try_crash, Event::Crash).into(),
        ];
        ui.card(ui.column(parts).spacing(size::GAP * 2.0))
    }

    /// Bildirimleri sayfanın üstünde gösterir.
    /// Shows the notices over the page.
    pub fn over<'a, Message: Clone + 'a>(
        &self,
        ui: &Ui,
        page: Element<'a, Message>,
        send: fn(Event) -> Message,
    ) -> Element<'a, Message> {
        ui.with_notices(page, &self.notices, move |event| send(Event::Notice(event)))
    }

    /// Açık pencere.
    /// The open window.
    pub fn dialog<'a, Message: Clone + 'a>(
        &'a self,
        ui: &Ui,
        send: fn(Event) -> Message,
    ) -> Option<Dialog<'a, Message>> {
        let (texts, words) = (GalleryTexts::of(&ui.locale), Words::of(&ui.locale));
        self.open.map(|open| match open {
            Open::Delete => {
                let delete = Button::new(ui, words.delete).kind(ButtonKind::Danger);
                let delete = delete.busy(self.deleting).on_press(send(Event::Delete));
                let (title, text) = (texts.delete_title, texts.delete_text);
                Dialog::confirm(ui, title, text, delete, send(Event::Close))
            }
            Open::Edit => {
                let naming = Naming::new(words.full_name);
                let edit = move |input| send(Event::Name(input));
                let name = TextBox::new(ui, &naming, self.name.clone(), edit);
                let cancel = Button::new(ui, words.cancel).kind(ButtonKind::Quiet);
                let save = Button::new(ui, words.save).kind(ButtonKind::Primary);
                let body = ui.column(vec![
                    name.into(),
                    ui.actions(vec![
                        cancel.on_press(send(Event::Close)).into(),
                        save.icon(Icon::Save).on_press(send(Event::Save)).into(),
                    ]),
                ]);
                Dialog::new(ui, texts.edit_title, body, send(Event::Close))
            }
        })
    }
}

#[cfg(test)]
impl Feedback {
    /// Bütün bildirimleri ve istenen pencereyi gösteren hâli.
    /// Its state with all the notices and the wanted window.
    pub fn shown(locale: &Locale, open: Option<Open>) -> Self {
        let mut own = Self::default();
        for tone in [Tone::Info, Tone::Success, Tone::Warning, Tone::Danger] {
            let _ = own.update(Event::Show(tone), locale);
        }
        let _ = own.update(Event::Deleted, locale);
        own.open = open;
        own
    }
}
