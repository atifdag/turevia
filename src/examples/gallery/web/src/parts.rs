//! Düğmeler, geri bildirim parçaları, simgeler ve kaydırma alanı.
//! The buttons, the feedback parts, the icons and the scroll area.

use std::time::Duration;

use gallery_common::{GalleryTexts, PEOPLE, notice_looks, notice_places};
use leptos::prelude::*;
use turevia::locale::fill;
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Tone};
use turevia::validation::{Fault, Input, Kind};
use turevia::web::*;

/// Bütün simgeler.
/// All icons.
#[component]
pub fn Icons() -> impl IntoView {
    view! {
        <Card>
            <h2 class="tv-hidden">{text(|t: &GalleryTexts| t.icons)}</h2>
            <div class="row">
                {Icon::ALL.iter().map(|icon| view! { <IconView icon=*icon /> }).collect_view()}
            </div>
        </Card>
    }
}

/// Düğme türleri, bekletme ve kapalı düğme.
/// The kinds of buttons, waiting and a disabled button.
#[component]
pub fn Buttons() -> impl IntoView {
    let count = RwSignal::new(0_i64);
    let busy = RwSignal::new(false);
    let press = move || count.update(|count| *count += 1);
    let locale = use_locale();
    view! {
        <Card>
            <div class="stack">
                <h2 class="tv-hidden">{text(|t: &GalleryTexts| t.buttons)}</h2>
                <div class="row">
                    <Button
                        label=text(|t: &Words| t.save)
                        kind=ButtonKind::Primary
                        icon=Icon::Save
                        busy
                        on_press=press
                    />
                    <Button label=text(|t: &Words| t.cancel) on_press=press />
                    <Button
                        label=text(|t: &Words| t.details)
                        kind=ButtonKind::Quiet
                        tip=text(|t: &GalleryTexts| t.details_tip)
                        on_press=press
                    />
                    <Button
                        label=text(|t: &Words| t.delete)
                        kind=ButtonKind::Danger
                        icon=Icon::Delete
                        on_press=press
                    />
                    <Button label=text(|t: &GalleryTexts| t.disabled) disabled=true on_press=press />
                    <IconButton
                        icon=Icon::Refresh
                        label=text(|t: &GalleryTexts| t.wait)
                        on_press=move || busy.update(|busy| *busy = !*busy)
                    />
                </div>
                <p class="muted" id="count">
                    {move || {
                        let locale = locale.get();
                        let text = GalleryTexts::of(&locale).pressed;
                        fill(text, &locale, &[("count", count.get().into())])
                    }}
                </p>
            </div>
        </Card>
    }
}

/// Bildirimlerin yeri, görünüşü ve kapatma düğmesi. Seçilen, bütün ekranlarda geçerlidir.
/// The place, the look and the close button of the notices. The choice counts on all screens.
#[component]
fn NoticeStyles() -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let place = RwSignal::new(NoticePlace::default());
    let look = RwSignal::new(NoticeLook::default());
    let closable = RwSignal::new(true);
    let show = move || {
        let style = NoticeStyle::new(place.get_untracked(), look.get_untracked());
        let closable = closable.get_untracked();
        notices.set_style(if closable {
            style
        } else {
            style.without_close()
        });
        let saved = GalleryTexts::of(&locale.get_untracked()).notice_saved;
        notices.show(Notice::success(saved));
    };
    view! {
        <div class="row" id="notice-style">
            <Segments
                name="notice-place"
                label=text(|t: &GalleryTexts| t.notice_place)
                options=Signal::derive(move || notice_places(&locale.get()))
                selected=place
                on_select=move |one| {
                    place.set(one);
                    show();
                }
            />
            <Segments
                name="notice-look"
                label=text(|t: &GalleryTexts| t.notice_look)
                options=Signal::derive(move || notice_looks(&locale.get()))
                selected=look
                on_select=move |one| {
                    look.set(one);
                    show();
                }
            />
            <Checkbox
                label=text(|t: &GalleryTexts| t.notice_closable)
                checked=closable
                switch=true
                on_change=move |on| {
                    closable.set(on);
                    show();
                }
            />
        </div>
    }
}

/// Sayfayı beklenmeyen bir hatayla durdurur; hata ekranı ve kodu görünür.
/// Stops the page with an unexpected error; the error screen and its code are seen.
fn crash() {
    panic!("gallery crash");
}

/// Bildirimler, pencereler, rozetler ve boş durum. Silme taklittir.
/// Notices, windows, badges and the empty state. Deleting is imitated.
#[component]
pub fn Feedback() -> impl IntoView {
    let locale = use_locale();
    let notices = use_notices();
    let say = move |pick: fn(&GalleryTexts) -> &'static str| {
        pick(GalleryTexts::of(&locale.get_untracked()))
    };
    let (asking, editing) = (RwSignal::new(false), RwSignal::new(false));
    let deleting = RwSignal::new(false);
    let delete = move || {
        deleting.set(true);
        let done = move || {
            deleting.set(false);
            asking.set(false);
            let undo = Words::of(&locale.get_untracked()).undo;
            let back = move || {
                notices.show(Notice::success(say(|t| t.restored)));
            };
            notices.show(Notice::success(say(|t| t.deleted)).action(undo, back));
        };
        set_timeout(done, Duration::from_millis(600));
    };
    let unread = RwSignal::new(3_u32);
    let name = RwSignal::new("Ada Brook".to_owned());
    let show = move |tone: Tone, label: Signal<String>, pick: fn(&GalleryTexts) -> &'static str| {
        let press = move || {
            notices.show(Notice::new(tone, say(pick)));
        };
        view! { <Button label on_press=press /> }
    };
    view! {
        <Card>
            <div class="stack" id="feedback">
                <h2 class="tv-hidden">{text(|t: &GalleryTexts| t.feedback)}</h2>
                <Alert text=text(|t: &GalleryTexts| t.offline)>
                    <Button label=text(|t: &Words| t.retry) on_press=|| () />
                </Alert>
                <NoticeStyles />
                <div class="row">
                    {show(Tone::Info, text(|t: &Words| t.info), |t| t.notice_later)}
                    {show(Tone::Success, text(|t: &Words| t.success), |t| t.notice_saved)}
                    {show(Tone::Warning, text(|t: &Words| t.warning), |t| t.notice_space)}
                    {show(Tone::Danger, text(|t: &Words| t.error), |t| t.notice_failed)}
                </div>
                <div class="row">
                    <Button
                        label=text(|t: &GalleryTexts| t.edit_title)
                        icon=Icon::Edit
                        on_press=move || editing.set(true)
                    />
                    <Button
                        label=text(|t: &Words| t.delete)
                        icon=Icon::Delete
                        on_press=move || asking.set(true)
                    />
                    <CountBadge
                        count=unread
                        label=Signal::derive(move || {
                            let locale = locale.get();
                            let text = GalleryTexts::of(&locale).unread;
                            fill(text, &locale, &[("count", i64::from(unread.get()).into())])
                        })
                    >
                        <Button
                            label=text(|t: &Words| t.messages)
                            on_press=move || unread.set(0)
                        />
                    </CountBadge>
                </div>
                <div class="row">
                    <Badge label=text(|t: &GalleryTexts| t.paid) tone=Tone::Success />
                    <Badge label=text(|t: &GalleryTexts| t.pending) tone=Tone::Warning />
                    <Badge label=text(|t: &GalleryTexts| t.late) tone=Tone::Danger />
                    <Badge label=text(|t: &GalleryTexts| t.draft) />
                    <Badge label=text(|t: &GalleryTexts| t.active) active=true />
                </div>
                <EmptyState
                    icon=Icon::File
                    title=text(|t: &Words| t.no_messages)
                    text=text(|t: &GalleryTexts| t.no_messages_help)
                >
                    <Button
                        label=text(|t: &Words| t.refresh)
                        icon=Icon::Refresh
                        on_press=move || unread.set(120)
                    />
                </EmptyState>
                <FaultView
                    fault=Fault::new(Kind::Temporary).code("7K3M9QX2V0AB")
                    on_retry=move || {
                        notices.show(Notice::fault(&Kind::NotFound.into(), &locale.get_untracked()));
                    }
                />
                <Button
                    label=text(|t: &GalleryTexts| t.try_crash)
                    on_press=crash
                />
                <Confirm
                    open=asking
                    title=text(|t: &GalleryTexts| t.delete_title)
                    text=text(|t: &GalleryTexts| t.delete_text)
                    action=text(|t: &Words| t.delete)
                    busy=deleting
                    on_confirm=delete
                    on_close=move || asking.set(false)
                />
                <Dialog
                    open=editing
                    title=text(|t: &GalleryTexts| t.edit_title)
                    on_close=move || editing.set(false)
                >
                    <FieldFrame id="edit-name" label=text(|t: &Words| t.full_name)>
                        <TextBox
                            value=name
                            on_edit=move |input: Input| {
                                name.set(input.text.clone());
                                input
                            }
                        />
                    </FieldFrame>
                    <Actions>
                        <Button
                            label=text(|t: &Words| t.cancel)
                            kind=ButtonKind::Quiet
                            on_press=move || editing.set(false)
                        />
                        <Button
                            label=text(|t: &Words| t.save)
                            kind=ButtonKind::Primary
                            icon=Icon::Save
                            on_press=move || {
                                editing.set(false);
                                notices.show(Notice::success(say(|t| t.notice_saved)));
                            }
                        />
                    </Actions>
                </Dialog>
            </div>
        </Card>
    }
}

/// Kişi kartları, kayan kartlar ve kaydırma alanındaki liste.
/// The person cards, the sliding cards and the list in a scroll area.
#[component]
pub fn PeopleParts() -> impl IntoView {
    let locale = use_locale();
    let slide = |at: usize| {
        let texts = [
            |t: &GalleryTexts| t.feature_form,
            |t: &GalleryTexts| t.feature_data,
            |t: &GalleryTexts| t.feature_look,
        ];
        view! {
            <Card>
                <p class="plain">{text(texts[at])}</p>
            </Card>
        }
        .into_any()
    };
    let names = [
        "Ada Brook",
        "Omar Salim",
        "Deniz Kaya",
        "Grace Field",
        "Lina Noor",
    ];
    view! {
        <div class="sides">
            <Card>
                <div class="stack">
                    <h2>{text(|t: &GalleryTexts| t.persons)}</h2>
                    <PersonCard name="Ada Brook" detail=text(|t: &GalleryTexts| t.sales_team)>
                        <People people=names.map(Into::into).to_vec() />
                    </PersonCard>
                    <PersonCard name="Omar Salim" detail=text(|t: &GalleryTexts| t.legal) />
                </div>
            </Card>
            <div class="stack">
                <h2>{text(|t: &GalleryTexts| t.cards_slide)}</h2>
                <Carousel
                    label=text(|t: &GalleryTexts| t.cards_slide)
                    count=3
                    slide
                    beside=true
                    every=Duration::from_secs(6)
                />
            </div>
        </div>
        <Card>
            <div class="stack">
                <h2>{text(|t: &GalleryTexts| t.people)}</h2>
                <ScrollArea label=text(|t: &GalleryTexts| t.people)>
                    <table class="people">
                        <tbody>
                            {PEOPLE
                                .map(|(name, amount)| {
                                    view! {
                                        <tr>
                                            <td>
                                                <bdi>{name}</bdi>
                                            </td>
                                            <td>
                                                {move || locale.get().numbers.format(amount, 2)}
                                            </td>
                                        </tr>
                                    }
                                })
                                .collect_view()}
                        </tbody>
                    </table>
                </ScrollArea>
                <Separator />
                <p class="muted">{text(|t: &GalleryTexts| t.about)}</p>
            </div>
        </Card>
    }
}
