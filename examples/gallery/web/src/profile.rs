//! Profil sayfası: kapak ve kişi, bilgileri, becerileri ve gönderileri. Takip, beğeni, yorum ve
//! gönderi yalnız bu sayfada saklanır.
//! The profile page: the cover and the person, the details, the skills and the posts. Follows,
//! likes, comments and posts are kept only on this page.

use gallery_common::{GalleryTexts, TODAY, at, person};
use leptos::prelude::*;
use turevia::locale::{Date, DateTime, Locale, Time, fill};
use turevia::messages::Words;
use turevia::screens::Tag;
use turevia::theme::{ButtonKind, Icon};
use turevia::validation::Input;
use turevia::web::{
    Avatar, Button, Card, Notice, PersonCard, Tags, TextBox, text, use_locale, use_notices,
};

use crate::app::Page;

const OWNER: &str = "Ada Brook";

/// Örneğin hazır cümlesi veya kullanıcının yazdığı.
/// A ready sentence of the example or what the user wrote.
#[derive(Clone, PartialEq)]
enum Said {
    Ready(&'static str),
    Typed(String),
}

impl Said {
    fn words(&self, texts: &GalleryTexts) -> String {
        match self {
            Self::Ready("walk") => texts.post_walk.to_owned(),
            Self::Ready("fair") => texts.post_fair.to_owned(),
            Self::Ready("come") => texts.post_come.to_owned(),
            Self::Ready("again") => texts.post_again.to_owned(),
            Self::Ready(_) => texts.post_nice.to_owned(),
            Self::Typed(words) => words.clone(),
        }
    }
}

#[derive(Clone, PartialEq)]
struct Comment {
    who: &'static str,
    said: Said,
    /// Bir önceki yoruma yanıt mı?
    /// Is it an answer to the comment before it?
    answer: bool,
}

#[derive(Clone, PartialEq)]
struct Post {
    id: usize,
    said: Said,
    picture: bool,
    at: DateTime,
    likes: i64,
    liked: bool,
    comments: Vec<Comment>,
}

fn sample_posts() -> Vec<Post> {
    let said = |who, said, answer| Comment {
        who,
        said: Said::Ready(said),
        answer,
    };
    vec![
        Post {
            id: 1,
            said: Said::Ready("walk"),
            picture: true,
            at: at(24, 18, 30),
            likes: 12,
            liked: false,
            comments: vec![
                said("Omar Salim", "come", false),
                said(OWNER, "again", true),
                said("Lina Noor", "nice", false),
            ],
        },
        Post {
            id: 0,
            said: Said::Ready("fair"),
            picture: false,
            at: at(18, 9, 15),
            likes: 31,
            liked: true,
            comments: Vec::new(),
        },
    ]
}

fn number(locale: &Locale, value: i64) -> String {
    locale.numbers.format(value, 0)
}

/// Yazılanı kırpıp verir ve kutuyu boşaltır; yalnız boşluk yazıldıysa bir şey yapmaz.
/// Gives what was typed, trimmed, and empties the box; does nothing if only spaces were typed.
fn take(typed: RwSignal<String>) -> Option<Said> {
    let words = typed.get_untracked().trim().to_owned();
    (!words.is_empty()).then(|| {
        typed.set(String::new());
        Said::Typed(words)
    })
}

/// Profil sayfası.
/// The profile page.
#[component]
pub fn Profile(go: Callback<Page>) -> impl IntoView {
    let locale = use_locale();
    let posts = RwSignal::new(sample_posts());
    let typed = RwSignal::new(String::new());
    let send = move || {
        if let Some(said) = take(typed) {
            posts.update(|posts| {
                // Örneklerin günü sabittir; yeni gönderi günün en yeni kaydı olur.
                // The day of the examples is fixed; a new post is the newest record of the day.
                let minute = u8::try_from(posts.len().min(59)).unwrap_or(59);
                let now = Time::new(15, minute).map(|time| DateTime::new(TODAY, time));
                let post = Post {
                    id: posts.len(),
                    said,
                    picture: false,
                    at: now.unwrap_or_else(|| at(25, 15, 0)),
                    likes: 0,
                    liked: false,
                    comments: Vec::new(),
                };
                posts.insert(0, post);
            });
        }
    };
    let skills = move || {
        let texts = GalleryTexts::of(&locale.get());
        let skills = [
            texts.skill_deal,
            texts.skill_slides,
            texts.skill_plan,
            texts.event_fair,
        ];
        let tag = |(color, label): (u8, &str)| Tag::new(color.to_string(), label, color);
        view! { <Tags tags=(0..).zip(skills).map(tag).collect() /> }
    };
    view! {
        <div class="stack">
            <Head go posts=Signal::derive(move || posts.with(Vec::len)) />
            <div class="profile">
                <div class="stack">
                    <Card>
                        <div class="stack">
                            <h2>{text(|w: &Words| w.about)}</h2>
                            <p class="plain" dir="auto">
                                {text(|t: &GalleryTexts| t.profile_about)}
                            </p>
                            <Facts />
                        </div>
                    </Card>
                    <Card>
                        <div class="stack">
                            <h2>{text(|t: &GalleryTexts| t.profile_skills)}</h2>
                            {skills}
                        </div>
                    </Card>
                </div>
                <div class="stack">
                    <Card>
                        <div class="work-write">
                            <TextBox
                                label=text(|t: &GalleryTexts| t.post_new)
                                value=typed
                                on_edit=move |input: Input| {
                                    typed.set(input.text.clone());
                                    input
                                }
                            />
                            <Button
                                label=text(|t: &GalleryTexts| t.post_share)
                                icon=Icon::Send
                                on_press=send
                            />
                        </div>
                    </Card>
                    <For
                        each=move || posts.with(|posts| posts.iter().map(|one| one.id).collect::<Vec<_>>())
                        key=|id| *id
                        children=move |id| view! { <PostCard posts id /> }
                    />
                </div>
            </div>
        </div>
    }
    .into_any()
}

/// Kapak, kişi, düğmeler ve sayılar.
/// The cover, the person, the buttons and the counts.
#[component]
fn Head(go: Callback<Page>, posts: Signal<usize>) -> impl IntoView {
    let locale = use_locale();
    let follows = RwSignal::new(false);
    let since = move || {
        let locale = locale.get();
        let date = locale.dates.format(Date::new(2023, 3, 14).unwrap_or(TODAY));
        let values = [("date", date.as_str().into())];
        let texts = GalleryTexts::of(&locale);
        let since = fill(texts.profile_since, &locale, &values);
        format!("{}, {since}", texts.izmir)
    };
    let count = move |label: fn(&GalleryTexts) -> &'static str, value: Signal<i64>| {
        view! {
            <div>
                <dt>{text(label)}</dt>
                <dd>{move || number(&locale.get(), value.get())}</dd>
            </div>
        }
    };
    let own = person(OWNER);
    view! {
        <section class="tv-card profile-head">
            <img class="profile-cover" src="film/waves.jpg" alt="" />
            <div class="profile-who">
                <Avatar name=own.name.clone() picture=own.picture.unwrap_or_default() />
                <div class="profile-name">
                    <h2 dir="auto">{own.name}</h2>
                    <p class="plain">{text(|t: &GalleryTexts| t.profile_job)}</p>
                    <p class="muted">{since}</p>
                </div>
                <dl class="profile-counts">
                    {count(
                        |t| t.posts,
                        Signal::derive(move || i64::try_from(posts.get()).unwrap_or(i64::MAX)),
                    )}
                    {count(|t| t.followers, Signal::derive(move || 1_240 + i64::from(follows.get())))}
                    {count(|t| t.following, Signal::derive(|| 86))}
                </dl>
                <div class="row">
                    <Button
                        label=text(|t: &GalleryTexts| t.write_message)
                        icon=Icon::Comment
                        kind=ButtonKind::Secondary
                        on_press=move || go.run(Page::Chat)
                    />
                    <Button
                        label=Signal::derive(move || {
                            let texts = GalleryTexts::of(&locale.get());
                            let label = if follows.get() { texts.unfollow } else { texts.follow };
                            label.to_owned()
                        })
                        icon=Signal::derive(move || {
                            Some(if follows.get() { Icon::Check } else { Icon::Add })
                        })
                        kind=ButtonKind::Primary
                        on_press=move || follows.update(|on| *on = !*on)
                    />
                </div>
            </div>
        </section>
    }
    .into_any()
}

/// Kişinin bilgileri.
/// The details of the person.
#[component]
fn Facts() -> impl IntoView {
    let fact = |label: fn(&GalleryTexts) -> &'static str, value: AnyView| {
        view! {
            <div>
                <dt>{text(label)}</dt>
                <dd dir="auto">{value}</dd>
            </div>
        }
    };
    view! {
        <dl class="facts">
            {fact(
                |t| t.company,
                text(|t: &GalleryTexts| t.profile_company_name).into_any(),
            )}
            <div>
                <dt>{text(|t: &Words| t.email)}</dt>
                <dd dir="auto"><a href="mailto:ada@example.com">"ada@example.com"</a></dd>
            </div>
            {fact(|t| t.city, text(|t: &GalleryTexts| t.izmir).into_any())}
            {fact(|t| t.profile_zone, text(|t: &GalleryTexts| t.profile_zone_name).into_any())}
        </dl>
    }
}

/// Bir gönderi, beğenisi ve yorumları.
/// One post with its likes and comments.
#[component]
fn PostCard(posts: RwSignal<Vec<Post>>, id: usize) -> impl IntoView {
    let locale = use_locale();
    let notices = use_notices();
    let typed = RwSignal::new(String::new());
    let post = Memo::new(move |_| posts.with(|all| all.iter().find(|one| one.id == id).cloned()));
    let change = move |change: &dyn Fn(&mut Post)| {
        posts.update(|all| {
            if let Some(post) = all.iter_mut().find(|one| one.id == id) {
                change(post);
            }
        });
    };
    let said = move || {
        let texts = GalleryTexts::of(&locale.get());
        post.with(|post| post.as_ref().map(|post| post.said.words(texts)))
    };
    let like = Signal::derive(move || {
        let locale = locale.get();
        let texts = GalleryTexts::of(&locale);
        let (likes, liked) = post.with(|post| {
            post.as_ref()
                .map_or((0, false), |post| (post.likes, post.liked))
        });
        let words = if liked {
            texts.post_unlike
        } else {
            texts.post_like
        };
        fill(words, &locale, &[("count", likes.into())])
    });
    let comments = move || {
        let texts = GalleryTexts::of(&locale.get());
        let comments = post.with(|post| {
            post.iter()
                .flat_map(|one| one.comments.clone())
                .collect::<Vec<_>>()
        });
        let one = |comment: Comment| {
            let who = person(comment.who);
            view! {
                <li class=if comment.answer { "post-answer" } else { "" }>
                    <Avatar name=who.name.clone() picture=who.picture.unwrap_or_default() />
                    <div>
                        <strong dir="auto">{who.name}</strong>
                        <p class="plain" dir="auto">
                            {comment.said.words(texts)}
                        </p>
                    </div>
                </li>
            }
        };
        (!comments.is_empty()).then(|| {
            view! { <ul class="post-comments">{comments.into_iter().map(one).collect_view()}</ul> }
        })
    };
    let send = move || {
        if let Some(said) = take(typed) {
            change(&|post| {
                post.comments.push(Comment {
                    who: OWNER,
                    said: said.clone(),
                    answer: false,
                });
            });
        }
    };
    let (moment, picture) = post.with_untracked(|post| {
        post.as_ref()
            .map_or((at(25, 15, 0), false), |post| (post.at, post.picture))
    });
    let own = person(OWNER);
    let picture = picture.then(|| {
        view! {
            <img
                class="post-picture"
                src="film/hills.svg"
                alt=text(|t: &GalleryTexts| t.post_walk_picture)
            />
        }
    });
    view! {
        <Card>
            <article class="stack">
                <PersonCard
                    name=own.name
                    picture=own.picture.unwrap_or_default()
                    detail=Signal::derive(move || Some(locale.get().format_date_time(moment)))
                />
                <p class="plain" dir="auto">
                    {said}
                </p>
                {picture}
                <div class="row">
                    <Button
                        label=like
                        icon=Icon::Star
                        kind=ButtonKind::Quiet
                        on_press=move || {
                            change(
                                &|post| {
                                    post.liked = !post.liked;
                                    post.likes += if post.liked { 1 } else { -1 };
                                },
                            );
                        }
                    />
                    <Button
                        label=text(|t: &GalleryTexts| t.post_share)
                        icon=Icon::Forward
                        kind=ButtonKind::Quiet
                        on_press=move || {
                            let texts = GalleryTexts::of(&locale.get_untracked());
                            notices.show(Notice::success(texts.post_shared));
                        }
                    />
                </div>
                {comments}
                <div class="work-write">
                    <TextBox
                        label=text(|t: &GalleryTexts| t.write_comment)
                        value=typed
                        on_edit=move |input: Input| {
                            typed.set(input.text.clone());
                            input
                        }
                    />
                    <Button
                        label=text(|w: &Words| w.send)
                        icon=Icon::Send
                        kind=ButtonKind::Secondary
                        on_press=send
                    />
                </div>
            </article>
        </Card>
    }
    .into_any()
}
