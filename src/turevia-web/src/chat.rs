//! Yazışma ve e-posta kutusu.
//! Chat and the mailbox.

use leptos::ev::KeyboardEvent;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::prelude::Closure;
use turevia_locale::Date;
use turevia_messages::Words;
use turevia_screens::{
    Chat, ChatGroup, ChatList, ChatMessage, DayName, Delivery, Folder, Mail, MailAct, MailShow,
    Mailbox,
};
use turevia_theme::{ButtonKind, Icon};

use crate::people::{SearchBox, day_text, short_moment};
use crate::popup::focus_soon;
use crate::tasks::use_today;
use crate::{
    Avatar, Button, ConfirmDelete, EmptyState, IconButton, IconView, Segments, text, use_locale,
};

/// Başta liste, sonda açık olan. Dar yerde ikisi aynı yerde açılır.
/// The list at the start and the open one at the end. In a narrow place both open in one spot.
fn sides(is_open: Signal<bool>, node: NodeRef<Div>, list: AnyView, open: AnyView) -> AnyView {
    view! {
        <div class="tv-inbox" class:tv-inbox-open=move || is_open.get() node_ref=node>
            <div class="tv-inbox-list">{list}</div>
            <div class="tv-inbox-page">{open}</div>
        </div>
    }
    .into_any()
}

/// Metni panoya kopyalar; kopyalanınca simgesi onay işaretine döner.
/// Copies the text to the clipboard; its icon turns into a check mark when it is copied.
#[component]
fn CopyButton(#[prop(into)] value: String) -> impl IntoView {
    let done = RwSignal::new(false);
    let value = StoredValue::new(value);
    let copy = move || {
        // Tarayıcı panoyu yalnız güvenli adreste açar.
        // The browser opens the clipboard only at a secure address.
        if !window().is_secure_context() {
            return;
        }
        let work = window()
            .navigator()
            .clipboard()
            .write_text(&value.get_value());
        let copied = Closure::once(move |_| {
            done.try_set(true);
        });
        let _ = work.then(&copied);
        // Yanıt gelene kadar yaşamalıdır.
        // It has to live until the answer comes.
        copied.forget();
    };
    view! {
        <IconButton
            icon=Signal::derive(move || if done.get() { Icon::Check } else { Icon::Copy })
            label=text(|w: &Words| w.copy)
            on_press=copy
        />
    }
}

/// Sohbetlerin listesi ve açık sohbet. İletileri uygulama saklar ve gönderir; parça kullanıcının
/// ne istediğini bildirir.
/// The list of the chats and the open chat. The app keeps and sends the messages; the part tells
/// what the user wants.
#[component]
pub fn ChatView(
    /// Parçanın sayfada tek olan kimliği.
    /// The identity of the part, unique on the page.
    #[prop(into)]
    id: String,
    /// Sohbetler.
    /// The chats.
    #[prop(into)]
    chats: Signal<Vec<Chat>>,
    /// Sohbet açılınca kısa adını alır; okunmamış sayısını uygulama sıfırlar.
    /// Takes the short name of a chat when it is opened; the app clears its unread count.
    #[prop(into)]
    on_open: Callback<String>,
    /// Sohbetin kısa adını ve yazılan iletiyi alır.
    /// Takes the short name of the chat and the message written.
    #[prop(into)]
    on_send: Callback<(String, String)>,
    /// Gönderilemeyen iletiyi yeniden gönderir: sohbetin ve iletinin kısa adı.
    /// Sends a message that failed again: the short names of the chat and the message.
    #[prop(into)]
    on_retry: Callback<(String, String)>,
    /// Bugün; verilmezse tarayıcının günüdür.
    /// Today; the day of the browser if not given.
    #[prop(optional, into)]
    today: Option<Date>,
) -> impl IntoView {
    let locale = use_locale();
    let node = NodeRef::<Div>::new();
    let today = use_today(today);
    let state = RwSignal::new(ChatList::default());
    let opened = Memo::new(move |_| state.with(|state| state.open.clone()));
    let is_open = Signal::derive(move || opened.with(Option::is_some));
    let show = move |id: String| {
        state.update(|state| state.open = Some(id.clone()));
        on_open.run(id);
        focus_soon(node, ".tv-write textarea");
    };
    let row = move |chat: &Chat| {
        let id = StoredValue::new(chat.id.clone());
        let last = chat.messages.last();
        let time = last.map(|last| short_moment(last.at, today.get(), &locale.get()));
        let said = last.map(|last| last.text.clone());
        let unread = chat.unread;
        let is_unread = unread > 0;
        view! {
            <li>
                <button
                    type="button"
                    class="tv-inbox-row"
                    class:tv-unread=is_unread
                    aria-current=move || (opened.get() == Some(id.get_value())).then_some("true")
                    on:click=move |_| show(id.get_value())
                >
                    <Avatar name=chat.name.clone() />
                    <span class="tv-inbox-name" dir="auto">
                        {chat.name.clone()}
                    </span>
                    <small>{time}</small>
                    <span class="tv-inbox-text" dir="auto">
                        {said}
                    </span>
                    {(unread > 0)
                        .then(|| {
                            view! { <span class="tv-inbox-count">{unread}</span> }
                        })}
                </button>
            </li>
        }
    };
    let rows = move || {
        chats.with(|chats| {
            let state = state.get();
            let found = state.found(chats);
            if found.is_empty() {
                let title = text(|w: &Words| w.no_results);
                return view! { <EmptyState title icon=Icon::Search /> }.into_any();
            }
            let rows = found.into_iter().map(row).collect_view();
            view! { <ul>{rows}</ul> }.into_any()
        })
    };
    let shows = Signal::derive(move || {
        let words = Words::of(&locale.get());
        vec![
            (false, words.all.to_owned()),
            (true, words.unread.to_owned()),
        ]
    });
    let list = view! {
        <div class="tv-inbox-head">
            <SearchBox
                value=Signal::derive(move || state.with(|state| state.query.clone()))
                on_search=move |typed| state.update(|state| state.query = typed)
            />
            <Segments
                name=format!("{id}-show")
                label=text(|w: &Words| w.filter)
                options=shows
                selected=Signal::derive(move || state.with(|state| state.unread))
                on_select=move |unread| state.update(|state| state.unread = unread)
            />
        </div>
        {rows}
    };
    let current = Memo::new(move |_| {
        let id = opened.get()?;
        chats.with(|chats| chats.iter().find(|chat| chat.id == id).cloned())
    });
    let is_there = Memo::new(move |_| current.with(Option::is_some));
    let page = move || {
        if !is_there.get() {
            let title = text(|w: &Words| w.choose_chat);
            return view! { <EmptyState title /> }.into_any();
        }
        let name = Signal::derive(move || {
            current.with(|chat| {
                chat.as_ref()
                    .map(|chat| chat.name.clone())
                    .unwrap_or_default()
            })
        });
        let send = move |text: String| {
            if let Some(id) = opened.get_untracked() {
                on_send.run((id, text));
            }
        };
        let retry = move |message: String| {
            if let Some(id) = opened.get_untracked() {
                on_retry.run((id, message));
            }
        };
        view! {
            <header class="tv-inbox-top">
                <span class="tv-inbox-back">
                    <IconButton
                        icon=Icon::ChevronStart
                        label=text(|w: &Words| w.back)
                        on_press=move || {
                            state.update(|state| state.open = None);
                            focus_soon(node, ".tv-inbox-row");
                        }
                    />
                </span>
                {move || view! { <Avatar name=name.get() /> }}
                <h2 dir="auto">{move || name.get()}</h2>
            </header>
            <Talk chat=current today retry=Callback::new(retry) />
            <WriteBox chat=opened send=Callback::new(send) />
        }
        .into_any()
    };
    sides(is_open, node, list.into_any(), page.into_any())
}

/// Açık sohbetin iletileri. En sondayken yeni ileti kendiliğinden görünür; kullanıcı yukarı
/// kaydırdıysa okuduğu yer değişmez.
/// The messages of the open chat. At the very end a new message is seen by itself; if the user
/// scrolled up the place being read does not change.
#[component]
fn Talk(
    chat: Memo<Option<Chat>>,
    today: Signal<Option<Date>>,
    retry: Callback<String>,
) -> impl IntoView {
    let locale = use_locale();
    let node = NodeRef::<Div>::new();
    let at_end = StoredValue::new(true);
    let own = StoredValue::new(None::<String>);
    Effect::new(move |_| {
        let id = chat.with(|chat| chat.as_ref().map(|chat| chat.id.clone()));
        // Başka bir sohbet açılınca hep sondan başlanır.
        // Another chat always starts from its end.
        let is_other = own.get_value() != id;
        own.set_value(id);
        request_animation_frame(move || {
            // Kullanıcı bu arada yukarı kaydırmış olabilir.
            // The user may have scrolled up in the meantime.
            let follows = is_other || at_end.try_get_value().unwrap_or(false);
            if let (true, Some(node)) = (follows, node.try_get_untracked().flatten()) {
                node.set_scroll_top(node.scroll_height());
            }
        });
    });
    let message = move |message: &ChatMessage| {
        let id = StoredValue::new(message.id.clone());
        let time = locale.get().times.format(message.at.time);
        let state = message.from.is_none().then(|| {
            let words = Words::of(&locale.get());
            match message.delivery {
                Delivery::Sending => words.sending,
                Delivery::Sent => words.sent,
                Delivery::Read => words.read,
                Delivery::Failed => words.not_sent,
            }
        });
        let failed = message.from.is_none() && message.delivery == Delivery::Failed;
        view! {
            <li class:tv-failed=failed>
                <p class="tv-bubble" dir="auto">
                    {message.text.clone()}
                </p>
                <CopyButton value=message.text.clone() />
                <small>{time} " " {state}</small>
                {failed
                    .then(|| {
                        view! {
                            <Button
                                label=text(|w: &Words| w.retry)
                                kind=ButtonKind::Quiet
                                icon=Icon::Refresh
                                on_press=move || retry.run(id.get_value())
                            />
                        }
                    })}
            </li>
        }
    };
    let group = move |group: ChatGroup<'_>| {
        let locale = locale.get();
        let day = group.day.map(|day| {
            let day = today
                .get()
                .map_or(DayName::On(day), |today| DayName::of(day, today));
            view! { <h3 class="tv-talk-day">{day_text(day, &locale)}</h3> }
        });
        let class = if group.from.is_some() {
            "tv-talk-group"
        } else {
            "tv-talk-group tv-own"
        };
        view! {
            {day}
            <div class=class>
                {group.from.map(|from| view! { <strong dir="auto">{from.to_owned()}</strong> })}
                <ol>{group.messages.into_iter().map(message).collect_view()}</ol>
            </div>
        }
    };
    let groups = move || {
        chat.with(|chat| {
            let groups = chat.as_ref().map(Chat::groups).unwrap_or_default();
            groups.into_iter().map(group).collect_view()
        })
    };
    view! {
        <div
            class="tv-talk"
            role="log"
            tabindex="0"
            aria-label=text(|w: &Words| w.messages)
            node_ref=node
            on:scroll=move |_| {
                if let Some(node) = node.get_untracked() {
                    let left = node.scroll_height() - node.scroll_top() - node.client_height();
                    at_end.set_value(left < 40);
                }
            }
        >
            {groups}
        </div>
    }
}

/// İleti yazma kutusu. Enter gönderir, Shift ile Enter alt satıra geçer. Yarım kalan yazı sohbet
/// değişince saklanır.
/// The box for writing a message. Enter sends it and Shift with Enter goes to the next line. What
/// is half written is kept when the chat changes.
#[component]
fn WriteBox(chat: Memo<Option<String>>, send: Callback<String>) -> impl IntoView {
    let drafts = RwSignal::new(std::collections::BTreeMap::<String, String>::new());
    let draft = Memo::new(move |_| {
        let id = chat.get().unwrap_or_default();
        drafts.with(|drafts| drafts.get(&id).cloned().unwrap_or_default())
    });
    let write = move |text: String| {
        let id = chat.get_untracked().unwrap_or_default();
        drafts.update(|drafts| {
            drafts.insert(id, text);
        });
    };
    let go = move || {
        let text = draft.get_untracked().trim().to_owned();
        if !text.is_empty() {
            write(String::new());
            send.run(text);
        }
    };
    let press = move |event: KeyboardEvent| {
        // Harf birleştiren klavyede Enter seçimi bitirir, göndermez.
        // On a keyboard that composes letters Enter ends the choice and does not send.
        if event.key() == "Enter" && !event.shift_key() && !event.is_composing() {
            event.prevent_default();
            go();
        }
    };
    let label = text(|w: &Words| w.write_message);
    view! {
        <div class="tv-write">
            <div class="tv-box">
                <textarea
                    rows="1"
                    dir="auto"
                    placeholder=move || label.get()
                    aria-label=move || label.get()
                    prop:value=move || draft.get()
                    on:input=move |event| write(event_target_value(&event))
                    on:keydown=press
                ></textarea>
            </div>
            <IconButton
                icon=Icon::Send
                label=text(|w: &Words| w.send)
                kind=ButtonKind::Primary
                disabled=Signal::derive(move || draft.with(|draft| draft.trim().is_empty()))
                on_press=go
            />
        </div>
    }
}

/// E-posta kutusu: klasörler, arama, liste ve açık e-posta. E-postaları uygulama saklar; parça
/// kullanıcının ne istediğini bildirir.
/// The mailbox: folders, search, the list and the open email. The app keeps the emails; the part
/// tells what the user wants.
#[component]
pub fn MailView(
    /// Parçanın sayfada tek olan kimliği.
    /// The identity of the part, unique on the page.
    #[prop(into)]
    id: String,
    /// E-postalar.
    /// The emails.
    #[prop(into)]
    mails: Signal<Vec<Mail>>,
    /// Kullanıcının yaptığını alır.
    /// Takes what the user did.
    #[prop(into)]
    on_act: Callback<MailAct>,
    /// Bugün; verilmezse tarayıcının günüdür.
    /// Today; the day of the browser if not given.
    #[prop(optional, into)]
    today: Option<Date>,
) -> impl IntoView {
    let locale = use_locale();
    let node = NodeRef::<Div>::new();
    let today = use_today(today);
    let state = RwSignal::new(Mailbox::default());
    let deleting = RwSignal::new(None::<(String, String)>);
    let opened = Memo::new(move |_| state.with(|state| state.open.clone()));
    let show = move |id: String| {
        state.update(|state| state.open = Some(id.clone()));
        on_act.run(MailAct::Open(id));
        focus_soon(node, ".tv-inbox-page h2");
    };
    let row = move |mail: &Mail| {
        let id = StoredValue::new(mail.id.clone());
        let time = short_moment(mail.at, today.get(), &locale.get());
        let words = Words::of(&locale.get());
        view! {
                   <li>
                       <button
                           type="button"
                           class="tv-inbox-row"
                           class:tv-unread=mail.unread
                           aria-current=move || (opened.get() == Some(id.get_value())).then_some("true")
                           on:click=move |_| show(id.get_value())
                       >
                           <Avatar name=mail.person.clone() />
                           <span class="tv-inbox-name" dir="auto">
                               {mail.person.clone()}
                           </span>
                           <small>{time}</small>
                           <span class="tv-inbox-subject" dir="auto">
                               {mail.subject.clone()}
                           </span>
                           <span class="tv-inbox-text" dir="auto">
                               {mail.text.clone()}
                           </span>
                           <span class="tv-inbox-marks">
                               {(!mail.files.is_empty()).then(|| view! { <IconView icon=Icon::Attach /> })}
                               {mail.starred.then(|| {
        view! { <span class="tv-inbox-star"><IconView icon=Icon::Star /></span> }
        })}
                               {mail
                                   .unread
                                   .then(|| {
                                       view! {
                                           <span class="tv-inbox-dot" role="img" aria-label=words.unread></span>
                                       }
                                   })}
                           </span>
                       </button>
                   </li>
               }
    };
    let rows = move || {
        mails.with(|mails| {
            let state = state.get();
            let found = state.found(mails);
            if found.is_empty() {
                let title = text(|w: &Words| w.no_messages);
                return view! { <EmptyState title icon=Icon::Mail /> }.into_any();
            }
            let rows = found.into_iter().map(row).collect_view();
            view! { <ul>{rows}</ul> }.into_any()
        })
    };
    let folders = Signal::derive(move || {
        let words = Words::of(&locale.get());
        let is_new = |mail: &&Mail| mail.unread && mail.folder == Folder::Inbox;
        let inbox = match mails.with(|mails| mails.iter().filter(is_new).count()) {
            0 => words.inbox.to_owned(),
            count => format!("{} ({count})", words.inbox),
        };
        vec![
            (Folder::Inbox, inbox),
            (Folder::Sent, words.sent_mail.to_owned()),
            (Folder::Trash, words.trash.to_owned()),
        ]
    });
    let shows = Signal::derive(move || {
        let words = Words::of(&locale.get());
        vec![
            (MailShow::All, words.all.to_owned()),
            (MailShow::Unread, words.unread.to_owned()),
            (MailShow::Starred, words.starred.to_owned()),
        ]
    });
    let list = view! {
        <div class="tv-inbox-head">
            <SearchBox
                value=Signal::derive(move || state.with(|state| state.query.clone()))
                on_search=move |typed| state.update(|state| state.query = typed)
            />
            <Segments
                name=format!("{id}-show")
                label=text(|w: &Words| w.filter)
                options=shows
                selected=Signal::derive(move || state.with(|state| state.show))
                on_select=move |show| state.update(|state| state.show = show)
            />
        </div>
        {rows}
    };
    let current = Memo::new(move |_| {
        let (id, folder) = (opened.get()?, state.with(|state| state.folder));
        let holds = |mail: &&Mail| mail.id == id && mail.folder == folder;
        mails.with(|mails| mails.iter().find(holds).cloned())
    });
    let is_open = Signal::derive(move || current.with(Option::is_some));
    let page = move || {
        let Some(mail) = current.get() else {
            let title = text(|w: &Words| w.choose_mail);
            return view! { <EmptyState title /> }.into_any();
        };
        let id = StoredValue::new(mail.id.clone());
        let act = move |make: fn(String) -> MailAct| move || on_act.run(make(id.get_value()));
        let files = mail.files.into_iter().map(|file| {
            view! {
                <li>
                    <IconView icon=Icon::Attach />
                    <span dir="auto">{file}</span>
                </li>
            }
        });
        let files = files.collect::<Vec<_>>();
        let files = (!files.is_empty()).then(|| view! { <ul class="tv-mail-files">{files}</ul> });
        let lines = mail
            .text
            .split('\n')
            .map(|line| view! { <p dir="auto">{line.to_owned()}</p> });
        let lines = lines.collect_view();
        // Silinenlerden silinen geri gelmez.
        // What is deleted from the deleted ones does not come back.
        let forever = (mail.folder == Folder::Trash).then(|| {
            let subject = mail.subject.trim();
            let name = if subject.is_empty() {
                &mail.person
            } else {
                subject
            };
            (mail.id.clone(), name.to_owned())
        });
        let remove = move || match forever.clone() {
            Some(forever) => deleting.set(Some(forever)),
            None => on_act.run(MailAct::Delete(id.get_value())),
        };
        let star = if mail.starred { "true" } else { "false" };
        view! {
            <header class="tv-inbox-top">
                <span class="tv-inbox-back">
                    <IconButton
                        icon=Icon::ChevronStart
                        label=text(|w: &Words| w.back)
                        on_press=move || {
                            state.update(|state| state.open = None);
                            focus_soon(node, ".tv-inbox-row");
                        }
                    />
                </span>
                <h2 dir="auto" tabindex="-1">
                    {mail.subject}
                </h2>
                <IconButton
                    icon=Icon::Star
                    label=text(|w: &Words| w.star)
                    on_press=act(MailAct::Star)
                    attr:aria-pressed=star
                />
                <CopyButton value=mail.text.clone() />
                <IconButton
                    icon=Icon::Reply
                    label=text(|w: &Words| w.reply)
                    on_press=act(MailAct::Reply)
                />
                <IconButton
                    icon=Icon::Forward
                    label=text(|w: &Words| w.forward)
                    on_press=act(MailAct::Forward)
                />
                <IconButton
                    icon=Icon::Delete
                    label=text(|w: &Words| w.delete)
                    on_press=remove
                />
            </header>
            <div class="tv-mail">
                <div class="tv-mail-person">
                    <Avatar name=mail.person.clone() />
                    <strong dir="auto">{mail.person}</strong>
                    <small>{move || locale.get().format_date_time(mail.at)}</small>
                </div>
                {lines}
                {files}
            </div>
        }
        .into_any()
    };
    view! {
        <div class="tv-card tv-mail-tools">
            <Segments
                    name=format!("{id}-folder")
                    label=text(|w: &Words| w.folders)
                    options=folders
                    selected=Signal::derive(move || state.with(|state| state.folder))
                    on_select=move |folder| state.update(|state| state.go(folder))
                    icon=|folder| match folder {
                        Folder::Inbox => Icon::Mail,
                        Folder::Sent => Icon::Send,
                        Folder::Trash => Icon::Delete,
                    }
                />
            <Button
                label=text(|w: &Words| w.write_mail)
                kind=ButtonKind::Primary
                icon=Icon::Edit
                on_press=move || on_act.run(MailAct::Write)
            />
        </div>
        {sides(is_open, node, list.into_any(), page.into_any())}
        <ConfirmDelete asked=deleting on_delete=move |id| on_act.run(MailAct::Delete(id)) />
    }
    .into_any()
}
