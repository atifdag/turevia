//! Yardım ve bize yazın sayfaları. Göndermek taklittir.
//! The help page and the page for writing to us. Sending is imitated.

use std::time::Duration;

use gallery_common::{
    GalleryTexts, HelpTopic, contact_form, contact_label, contact_topics, help_topics,
};
use leptos::prelude::*;
use turevia::form::{Form, Values};
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon};
use turevia::web::{
    Actions, Button, Card, Collapse, EmptyState, FormField, FormView, IconView, Notice, SearchBox,
    text, use_locale, use_notices,
};

use crate::app::Page;

type Say = fn(&GalleryTexts) -> &'static str;

/// İlk adımlar: simgesi, başlığı, açıklaması ve sayfası.
/// The first steps: the icon, the title, the explanation and the page.
const STEPS: [(Icon, Say, Say, Page); 3] = [
    (
        Icon::User,
        |t| t.first_steps_customer,
        |t| t.first_steps_customer_text,
        Page::Clients,
    ),
    (
        Icon::Table,
        |t| t.first_steps_prices,
        |t| t.first_steps_prices_text,
        Page::Data,
    ),
    (
        Icon::File,
        |t| t.first_steps_quote,
        |t| t.first_steps_quote_text,
        Page::Quote,
    ),
];

/// Yardım: arama, ilk adımlar, konularına ayrılmış sorular ve bize yazın kartı.
/// Help: the search, the first steps, the questions by topic and the card for writing to us.
#[component]
pub fn Help(go: Callback<Page>) -> impl IntoView {
    let locale = use_locale();
    let search = RwSignal::new(String::new());
    let searching = Memo::new(move |_| search.with(|search| !search.trim().is_empty()));
    let step = move |(icon, title, words, page): (Icon, Say, Say, Page)| {
        view! {
            <Card>
                <div class="stack help-step">
                    <IconView icon />
                    <h3>{text(title)}</h3>
                    <p class="plain muted">{text(words)}</p>
                    <Button
                        label=text(|t: &GalleryTexts| t.open_page)
                        on_press=move || go.run(page)
                    />
                </div>
            </Card>
        }
    };
    let steps = move || {
        (!searching.get()).then(|| {
            view! {
                <h2>{text(|t: &GalleryTexts| t.first_steps)}</h2>
                <div class="sides">{STEPS.map(step).collect_view()}</div>
            }
        })
    };
    let topics = Memo::new(move |_| help_topics(&locale.get(), &search.get()));
    let topic = move |topic: HelpTopic| {
        // Aranan yanıtta geçebilir; bu yüzden arama sürerken yanıtlar açık durur.
        // What is searched for may be in the answer, so the answers stand open while searching.
        let open = searching.get();
        let question = move |(question, answer)| {
            view! {
                <Collapse label=question open>
                    <p class="plain">{answer}</p>
                </Collapse>
            }
        };
        view! {
            <Card>
                <section class="stack">
                    <h2>{topic.title}</h2>
                    <div>{topic.questions.into_iter().map(question).collect_view()}</div>
                </section>
            </Card>
        }
    };
    let none = move || {
        topics.with(Vec::is_empty).then(|| {
            view! { <EmptyState title=text(|t: &GalleryTexts| t.help_none) icon=Icon::Search /> }
        })
    };
    view! {
        <div class="stack" id="help">
            <SearchBox value=search on_search=move |words| search.set(words) />
            {steps}
            {move || topics.get().into_iter().map(topic).collect_view()}
            <div role="status">{none}</div>
            <Card>
                <div class="row help-more">
                    <div>
                        <h2>{text(|t: &GalleryTexts| t.help_more)}</h2>
                        <p class="plain muted">{text(|t: &GalleryTexts| t.help_more_text)}</p>
                    </div>
                    <Button
                        label=text(|t: &GalleryTexts| t.write_us)
                        icon=Icon::Mail
                        kind=ButtonKind::Primary
                        on_press=move || go.run(Page::WriteUs)
                    />
                </div>
            </Card>
        </div>
    }
}

/// Bize yazın formu; gönderilince boşalır.
/// The form for writing to us; it is emptied once sent.
#[component]
pub fn WriteUs() -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let form = RwSignal::new(contact_form(locale.get_untracked()));
    let send = move |_: Values| {
        set_timeout(
            move || {
                let locale = locale.get_untracked();
                notices.show(Notice::success(GalleryTexts::of(&locale).message_sent));
                form.set(contact_form(locale));
            },
            Duration::from_millis(600),
        );
    };
    let field = move |name: &'static str| {
        let label = Signal::derive(move || contact_label(name, &locale.get()).to_owned());
        let options = Signal::derive(move || contact_topics(&locale.get()));
        let autocomplete = matches!(name, "name" | "email").then(|| name.to_owned());
        view! { <FormField name label options autocomplete /> }
    };
    view! {
        <Card>
            <FormView id="write-us" form on_submit=send>
                {["name", "email", "topic", "message", "agree"].map(field).collect_view()}
                <Actions>
                    <Button
                        label=text(|w: &Words| w.send)
                        icon=Icon::Send
                        kind=ButtonKind::Primary
                        busy=Signal::derive(move || form.with(Form::is_sending))
                        submit=true
                    />
                </Actions>
            </FormView>
        </Card>
    }
}
