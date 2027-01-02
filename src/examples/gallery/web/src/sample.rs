//! Bütün alan türlerini gösteren form.
//! The form that shows every kind of field.

use std::time::Duration;

use gallery_common::{
    GalleryTexts, STEPS, explain, field_help, field_label, field_options, sample_form, summary,
};
use leptos::prelude::*;
use turevia::form::{FileState, Form, Values, Widget};
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon};
use turevia::web::*;

/// Bütün alan türlerini gösteren üç adımlı form. Kaydetme ve dosya gönderme taklittir.
/// A form of three steps that shows every kind of field. Saving and sending files are imitated.
#[component]
pub fn SampleForm() -> impl IntoView {
    let locale = use_locale();
    let form = RwSignal::new(sample_form(locale.get_untracked()));
    let sent = RwSignal::new(None::<Values>);
    let steps = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        vec![
            Words::of(&locale.get()).who.to_owned(),
            texts.step_work.to_owned(),
            texts.step_send.to_owned(),
        ]
    });
    let send = move |values| {
        set_timeout(
            move || {
                form.update(|form| form.finish(true));
                sent.set(Some(values));
            },
            Duration::from_millis(600),
        );
    };
    let last = move || form.with(Form::is_last_step);
    let rows = Signal::derive(move || {
        let locale = locale.get();
        sent.with(|sent| sent.as_ref().map(|values| summary(values, &locale)))
    });
    view! {
        <Card>
            <div class="stack" id="form">
                <h2>{text(|t: &GalleryTexts| t.form)}</h2>
                <FormView
                    id="job"
                    form
                    draft="gallery-job"
                    on_submit=send
                    explain=move |error| explain(error, &locale.get())
                >
                    <FormSteps names=steps />
                    {STEPS
                        .into_iter()
                        .enumerate()
                        .map(|(index, names)| {
                            view! {
                                <FormStep index>
                                    {names
                                        .iter()
                                        .map(|name| view! { <SampleField name form /> })
                                        .collect_view()}
                                </FormStep>
                            }
                        })
                        .collect_view()}
                    <Actions>
                        <Button
                            label=text(|t: &Words| t.back)
                            disabled=Signal::derive(move || form.with(Form::step) == 0)
                            on_press=move || form.update(Form::back)
                        />
                        <Button
                            label=Signal::derive(move || {
                                let words = Words::of(&locale.get());
                                if last() { words.save } else { words.next }.to_owned()
                            })
                            kind=ButtonKind::Primary
                            icon=MaybeProp::derive(move || last().then_some(Icon::Save))
                            busy=Signal::derive(move || form.with(Form::is_sending))
                            submit=true
                        />
                    </Actions>
                </FormView>
                <p class="muted" id="sent" role="status">
                    {move || rows.get().map(|_| GalleryTexts::of(&locale.get()).saved)}
                </p>
                {move || {
                    rows.get()
                        .map(|rows| {
                            view! {
                                <Separator />
                                <h2>{text(|t: &GalleryTexts| t.summary)}</h2>
                                <Details rows />
                            }
                        })
                }}
            </div>
        </Card>
    }
}

#[component]
fn SampleField(name: &'static str, form: RwSignal<Form>) -> impl IntoView {
    let locale = use_locale();
    let widget = match name {
        "contact" => Widget::Radios,
        "city" | "languages" => Widget::Search,
        "teams" => Widget::Transfer,
        "news" => Widget::Switch,
        _ => Widget::Auto,
    };
    let filled = match name {
        "name" => Some("name".to_owned()),
        "password" | "again" => Some("new-password".to_owned()),
        "birthday" => Some("bday".to_owned()),
        _ => None,
    };
    // İlk deneme yarıda kesilir; yeniden deneme düğmesi böyle görünür.
    // The first try stops halfway; this is how the retry button can be seen.
    let imitate = move |id: u64, end: FileState| {
        form.update(|form| form.set_file(name, id, FileState::Sending(40)));
        set_timeout(
            move || form.update(|form| form.set_file(name, id, end)),
            Duration::from_millis(800),
        );
    };
    view! {
        <FormField
            name
            label=Signal::derive(move || field_label(name, &locale.get()).to_owned())
            help=MaybeProp::derive(move || field_help(name, &locale.get()).map(str::to_owned))
            options=Signal::derive(move || field_options(name, &locale.get()))
            widget
            unit=(name == "level").then(|| "%".to_owned())
            autocomplete=filled
            on_file=move |(id, _)| imitate(id, FileState::Failed)
            on_retry=move |id| imitate(id, FileState::Done)
        />
    }
}
