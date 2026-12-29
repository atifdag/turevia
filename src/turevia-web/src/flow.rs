//! Onay akışı: bağlı noktalar ve seçilen noktanın ayarları.
//! The approval flow: the connected steps and the settings of the chosen step.

use leptos::ev::{DragEvent, KeyboardEvent};
use leptos::html::{Aside, Div};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_locale::fill;
use turevia_messages::Words;
use turevia_screens::{Flow, FlowPlace, FlowStep, StepKind};
use turevia_theme::{ButtonKind, Icon, Tone};
use turevia_validation::Input;
use web_sys::{Element, ScrollIntoViewOptions, ScrollLogicalPosition};

use crate::popup::focus_soon;
use crate::{
    Badge, Button, Details, IconButton, IconView, People, PeopleFilter, Person, Segments, Select,
    TextBox, text, use_locale,
};

/// Dönüş yeri listesinde hazırlayanın kısa adı; noktaların kısa adıyla karışmaz.
/// The short name of the author in the list of places to go back to; it does not clash with the
/// short names of the steps.
const AUTHOR: &str = "-";

const fn kind_icon(kind: StepKind) -> Icon {
    match kind {
        StepKind::Approve => Icon::Check,
        StepKind::Sign => Icon::Edit,
        StepKind::Review => Icon::Search,
        StepKind::Inform => Icon::Mail,
    }
}

const fn kind_name(kind: StepKind, words: &Words) -> &'static str {
    match kind {
        StepKind::Approve => words.step_approve,
        StepKind::Sign => words.step_sign,
        StepKind::Review => words.step_review,
        StepKind::Inform => words.step_inform,
    }
}

const fn place_name(place: FlowPlace, words: &Words) -> &'static str {
    match place {
        FlowPlace::Done => words.flow_done,
        FlowPlace::Current => words.flow_current,
        FlowPlace::Waiting => words.flow_waiting,
    }
}

const fn place_tone(place: FlowPlace) -> Tone {
    match place {
        FlowPlace::Done => Tone::Success,
        FlowPlace::Current => Tone::Info,
        FlowPlace::Waiting => Tone::Plain,
    }
}

/// Noktanın görünen adı: kullanıcının yazdığı, yazmadıysa türünün adı.
/// The seen name of the step: what the user wrote, or the name of its kind.
fn step_name(step: &FlowStep, words: &Words) -> String {
    let own = step.title.trim();
    if own.is_empty() {
        kind_name(step.kind, words).to_owned()
    } else {
        own.to_owned()
    }
}

/// Belgenin geçtiği noktalar ve seçilen noktanın ayarları. Değişiklik hemen `flow` değerine işlenir.
/// The steps a document goes through and the settings of the chosen step. A change is applied to
/// `flow` at once.
///
/// ```ignore
/// let flow = RwSignal::new(Flow::new([
///     FlowStep::new("sales", StepKind::Approve, ["Ada Brook"]),
///     FlowStep::new("head", StepKind::Sign, ["Grace Field"]),
/// ]));
/// view! { <FlowEditor label="Teklif onayı" flow people /> }
/// ```
#[component]
pub fn FlowEditor(
    /// Ekran okuyucuda okunan adı.
    /// The name read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Akış.
    /// The flow.
    flow: RwSignal<Flow>,
    /// Noktalara konabilecek kişiler.
    /// The people who can be put at the steps.
    #[prop(into)]
    people: Signal<Vec<Person>>,
    /// Akışın başında yazan ad, örneğin belgenin adı.
    /// The name written at the start of the flow, for example that of the document.
    #[prop(optional, into)]
    start: MaybeProp<String>,
    /// Yalnız görüntülensin mi?
    /// Is it only shown?
    #[prop(optional, into)]
    locked: Signal<bool>,
) -> impl IntoView {
    let locale = use_locale();
    let node = NodeRef::<Div>::new();
    let panel = NodeRef::<Aside>::new();
    let chosen = RwSignal::new(None::<String>);
    let dragged = RwSignal::new(None::<String>);
    let over = RwSignal::new(None::<usize>);
    let focus = move |id: &str| focus_soon(node, format!("[data-step='{id}']"));
    let choose = move |id: Option<String>| {
        chosen.set(id);
        // Dar yerde panel noktaların altında kalır; görünür yere getirilir.
        // In a narrow place the panel is below the steps; it is brought into view.
        request_animation_frame(move || {
            if let Some(panel) = panel.try_get_untracked().flatten() {
                let options = ScrollIntoViewOptions::new();
                options.set_block(ScrollLogicalPosition::Nearest);
                panel.scroll_into_view_with_scroll_into_view_options(&options);
            }
        });
    };
    let add = move |place: usize| {
        if let Some(id) = flow.try_update(|flow| flow.add(place)).flatten() {
            focus(&id);
            choose(Some(id));
        }
    };
    let move_to = move |id: &str, place: usize| {
        if flow.try_update(|flow| flow.move_to(id, place)) == Some(true) {
            focus(id);
        }
    };
    let ids = Memo::new(move |_| {
        flow.with(|flow| {
            let ids = flow.steps().iter().map(|step| step.id.clone());
            ids.collect::<Vec<_>>()
        })
    });
    let place_of = move |id: &str| ids.with(|ids| ids.iter().position(|one| one == id));
    let gap = move |place: Signal<usize>| {
        let is_passed = move || {
            let place = place.get();
            flow.with(|flow| {
                place == 0 && flow.is_started()
                    || place
                        .checked_sub(1)
                        .and_then(|before| flow.steps().get(before))
                        .is_some_and(|step| flow.place(&step.id) == FlowPlace::Done)
            })
        };
        let can_add =
            Memo::new(move |_| !locked.get() && flow.with(|flow| flow.can_add(place.get())));
        view! {
            <div
                class="tv-flow-gap"
                class:tv-done=is_passed
                class:tv-over=move || over.get() == Some(place.get())
            >
                {move || {
                    can_add
                        .get()
                        .then(|| {
                            view! {
                                <button
                                    type="button"
                                    class="tv-flow-add"
                                    aria-label=text(|w: &Words| w.flow_add)
                                    title=text(|w: &Words| w.flow_add)
                                    on:click=move |_| add(place.get_untracked())
                                >
                                    <IconView icon=Icon::Add />
                                </button>
                            }
                        })
                }}
            </div>
        }
        .into_any()
    };
    let one = move |id: String| {
        let own = StoredValue::new(id);
        let place = Signal::derive(move || own.with_value(|id| place_of(id)).unwrap_or(0));
        let press = move |event: KeyboardEvent| {
            let by = match event.key().as_str() {
                "ArrowUp" => -1,
                "ArrowDown" => 1,
                _ => return,
            };
            event.prevent_default();
            let Some(to) = place.get_untracked().checked_add_signed(by) else {
                return;
            };
            if event.ctrl_key() || event.meta_key() {
                if !locked.get_untracked() {
                    move_to(&own.get_value(), to);
                }
            } else if let Some(next) = ids.with_untracked(|ids| ids.get(to).cloned()) {
                focus(&next);
            }
        };
        let is_free =
            move || !locked.get() && own.with_value(|id| flow.with(|flow| flow.is_free(id)));
        view! {
            <li>
                {gap(place)}
                <button
                    type="button"
                    class="tv-flow-step"
                    class:tv-dragged=move || dragged.get() == Some(own.get_value())
                    data-step=own.get_value()
                    aria-pressed=move || {
                        if chosen.get() == Some(own.get_value()) { "true" } else { "false" }
                    }
                    draggable=move || if is_free() { "true" } else { "false" }
                    on:click=move |_| choose(Some(own.get_value()))
                    on:keydown=press
                    on:dragstart=move |event: DragEvent| {
                        // Firefox taşımayı ancak veri konunca başlatır.
                        // Firefox starts the drag only when data is set.
                        if let Some(data) = event.data_transfer() {
                            let _ = data.set_data("text/plain", &own.get_value());
                        }
                        dragged.set(Some(own.get_value()));
                    }
                    on:dragend=move |_| {
                        dragged.set(None);
                        over.set(None);
                    }
                >
                    <StepFace id=own.get_value() flow people />
                </button>
            </li>
        }
        .into_any()
    };
    let drag = move |event: DragEvent| {
        if dragged.with_untracked(Option::is_some) {
            event.prevent_default();
            let place = place_at(&event);
            let fits = flow.with_untracked(|flow| flow.can_add(place));
            over.set(fits.then_some(place));
        }
    };
    let drop = move |event: DragEvent| {
        event.prevent_default();
        let (id, place) = (dragged.get_untracked(), over.get_untracked());
        dragged.set(None);
        over.set(None);
        if let (Some(id), Some(place)) = (id, place) {
            // Aşağı inen nokta, kalktığı yer kadar kayar.
            // A step moving down shifts by the place it left.
            let shift = place_of(&id).is_some_and(|own| own < place);
            move_to(&id, place - usize::from(shift));
        }
    };
    let remove = move |id: String| {
        let place = place_of(&id).unwrap_or(0);
        if flow.try_update(|flow| flow.remove(&id)) == Some(true) {
            chosen.set(None);
            let next = ids.with_untracked(|ids| ids.get(place).or(ids.last()).cloned());
            if let Some(next) = next {
                focus(&next);
            }
        }
    };
    let close = move || {
        if let Some(id) = chosen.get_untracked() {
            focus(&id);
        }
        chosen.set(None);
    };
    let open = Memo::new(move |_| {
        let id = chosen.get()?;
        flow.with(|flow| {
            flow.step(&id)?;
            Some((id.clone(), !locked.get() && flow.is_open(&id)))
        })
    });
    let inside = move || match open.get() {
        Some((id, true)) => {
            view! { <StepForm id flow people on_remove=remove on_move=move_to /> }.into_any()
        }
        Some((id, false)) => view! { <StepFacts id flow locked /> }.into_any(),
        None => view! { <p>{text(|w: &Words| w.flow_pick)}</p> }.into_any(),
    };
    let title = Signal::derive(move || {
        let words = Words::of(&locale.get());
        open.get()
            .map_or("", |(_, is_open)| {
                if is_open {
                    words.flow_edit
                } else {
                    words.details
                }
            })
            .to_owned()
    });
    let end = Signal::derive(move || ids.with(Vec::len));
    let side = view! {
                <aside class="tv-flow-panel" node_ref=panel>
                    {move || {
                        open.with(Option::is_some)
                            .then(|| {
                                view! {
                                    <header>
                                        <h3>{title}</h3>
                                        <IconButton
                                            icon=Icon::Close
                                            label=text(|w: &Words| w.close)
                                            on_press=close
                                        />
                                    </header>
                                }
                            })
                    }} {inside}
                </aside>
    }
    .into_any();
    view! {
        <div class="tv-flow" role="group" aria-label=move || label.get() node_ref=node>
            <div class="tv-flow-parts">
                <ol on:dragover=drag on:drop=drop>
                    <li>
                        <span class="tv-flow-end" dir="auto">
                            {move || {
                                start
                                    .get()
                                    .filter(|name| !name.is_empty())
                                    .unwrap_or_else(|| {
                                        Words::of(&locale.get()).flow_start.to_owned()
                                    })
                            }}
                        </span>
                    </li>
                    <For each=move || ids.get() key=Clone::clone children=one />
                    <li>
                        {gap(end)} <span class="tv-flow-end">{text(|w: &Words| w.flow_end)}</span>
                    </li>
                </ol>
                {side}
            </div>
        </div>
    }
    .into_any()
}

/// Farenin üstünde olduğu yerden önceki nokta sayısı.
/// The number of steps before the place of the mouse.
fn place_at(event: &DragEvent) -> usize {
    let target = event
        .current_target()
        .and_then(|target| target.dyn_into::<Element>().ok());
    let Some(steps) = target.and_then(|list| list.query_selector_all("[data-step]").ok()) else {
        return 0;
    };
    let above = |at: &u32| {
        let step = steps
            .item(*at)
            .and_then(|one| one.dyn_into::<Element>().ok());
        step.is_some_and(|step| {
            let area = step.get_bounding_client_rect();
            area.top() + area.height() / 2.0 < f64::from(event.client_y())
        })
    };
    (0..steps.length()).filter(above).count()
}

/// Noktanın çizimdeki yüzü: simgesi, adı, kişileri, süresi ve durumu.
/// The face of the step in the drawing: its icon, name, people, time limit and state.
#[component]
fn StepFace(id: String, flow: RwSignal<Flow>, people: Signal<Vec<Person>>) -> impl IntoView {
    let locale = use_locale();
    let own = Memo::new(move |_| {
        flow.with(|flow| {
            let step = flow.step(&id)?.clone();
            let back = step.back.as_ref().and_then(|back| flow.step(back)).cloned();
            let place = flow.is_started().then(|| flow.place(&id));
            Some((step, back, place))
        })
    });
    move || {
        let locale = locale.get();
        let words = Words::of(&locale);
        own.get().map(|(step, back, place)| {
            let tone = place.map_or(Tone::Plain, place_tone);
            let icon = if place == Some(FlowPlace::Done) {
                Icon::Success
            } else {
                kind_icon(step.kind)
            };
            let own_kind = (!step.title.trim().is_empty())
                .then(|| view! { <small>{kind_name(step.kind, words)}</small> });
            let names = if step.people.is_empty() {
                view! { <small class="tv-flow-fault">{words.flow_no_people}</small> }.into_any()
            } else {
                view! { <small dir="auto">{step.people.join(", ")}</small> }.into_any()
            };
            let days = (step.days > 0).then(|| {
                let count = [("count", i64::from(step.days).into())];
                view! { <small>{fill(words.day_count, &locale, &count)}</small> }
            });
            let back = back.map(|back| {
                let name = step_name(&back, words);
                let back = fill(
                    words.flow_back_to,
                    &locale,
                    &[("name", name.as_str().into())],
                );
                view! { <small>{back}</small> }
            });
            let faces = people.with(|people| {
                let known = people.iter().filter(|one| step.people.contains(&one.name));
                known.cloned().collect::<Vec<_>>()
            });
            let state = place.map(|place| {
                view! { <Badge label=place_name(place, words) tone=place_tone(place) /> }
            });
            view! {
                <span class=format!("tv-flow-mark tv-tone-{}", tone.id())>
                    <IconView icon />
                </span>
                <span class="tv-flow-text">
                    <strong dir="auto">{step_name(&step, words)}</strong>
                    {own_kind}
                    {names}
                    {days}
                    {back}
                </span>
                <span class="tv-flow-state">{state} <People people=faces /></span>
            }
            .into_any()
        })
    }
}

/// Değişmeyen noktanın bilgileri.
/// The details of a step that does not change.
#[component]
fn StepFacts(id: String, flow: RwSignal<Flow>, locked: Signal<bool>) -> impl IntoView {
    let locale = use_locale();
    let rows = Signal::derive(move || {
        let locale = locale.get();
        let words = Words::of(&locale);
        flow.with(|flow| {
            let Some(step) = flow.step(&id) else {
                return Vec::new();
            };
            let mut rows = vec![
                (words.flow_name, step_name(step, words)),
                (words.flow_kind, kind_name(step.kind, words).to_owned()),
                (words.flow_people, step.people.join(", ")),
            ];
            if step.days > 0 {
                let count = [("count", i64::from(step.days).into())];
                rows.push((words.flow_days, fill(words.day_count, &locale, &count)));
            }
            rows.into_iter()
                .map(|(name, value)| (name.to_owned(), value))
                .collect()
        })
    });
    view! {
        {move || (!locked.get()).then(|| view! { <p>{text(|w: &Words| w.flow_locked)}</p> })}
        <Details rows />
    }
}

/// Noktanın ayarları; değişen hemen işlenir.
/// The settings of the step; a change is applied at once.
#[component]
fn StepForm(
    id: String,
    flow: RwSignal<Flow>,
    people: Signal<Vec<Person>>,
    #[prop(into)] on_remove: Callback<String>,
    on_move: impl Fn(&str, usize) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let locale = use_locale();
    let id = StoredValue::new(id);
    let step = Memo::new(move |_| {
        flow.with(|flow| id.with_value(|id| flow.step(id).cloned()))
            .unwrap_or_default()
    });
    let change = move |change: &dyn Fn(&mut FlowStep)| {
        let mut step = step.get_untracked();
        change(&mut step);
        flow.update(|flow| {
            flow.change(step);
        });
    };
    let kinds = Signal::derive(move || {
        let words = Words::of(&locale.get());
        StepKind::ALL
            .map(|kind| (kind.id().to_owned(), kind_name(kind, words).to_owned()))
            .to_vec()
    });
    let pick = move |chosen: Option<String>| {
        let kind = StepKind::ALL
            .into_iter()
            .find(|kind| Some(kind.id()) == chosen.as_deref());
        change(&|step| step.kind = kind.unwrap_or(step.kind));
    };
    let answers = Signal::derive(move || {
        let words = Words::of(&locale.get());
        vec![
            (false, words.flow_anyone.to_owned()),
            (true, words.flow_everyone.to_owned()),
        ]
    });
    let backs = Signal::derive(move || {
        let words = Words::of(&locale.get());
        let author = (AUTHOR.to_owned(), words.flow_author.to_owned());
        let before = flow.with(|flow| {
            let before = id.with_value(|id| flow.before(id).to_vec());
            let waits = before
                .into_iter()
                .filter(|one| one.kind != StepKind::Inform);
            let named = waits.map(|one| (one.id.clone(), step_name(&one, words)));
            named.collect::<Vec<_>>()
        });
        std::iter::once(author).chain(before).collect::<Vec<_>>()
    });
    let has_many = move || step.with(|step| step.kind != StepKind::Inform && step.people.len() > 1);
    let assign = move |names: Vec<String>| change(&|step| step.people.clone_from(&names));
    let turn = move |chosen: Option<String>| {
        let back = chosen.filter(|back| back != AUTHOR);
        change(&|step| step.back.clone_from(&back));
    };
    let answered = move || step.with(|step| step.kind != StepKind::Inform);
    let is_free = Memo::new(move |_| id.with_value(|id| flow.with(|flow| flow.is_free(id))));
    let place = Memo::new(move |_| {
        flow.with(|flow| {
            let own = id.with_value(|id| flow.steps().iter().position(|one| one.id == *id));
            (own.unwrap_or(0), flow.steps().len())
        })
    });
    let can_rise = Signal::derive(move || {
        let own = place.get().0;
        is_free.get() && own > 0 && flow.with(|flow| flow.can_add(own - 1))
    });
    let can_sink = Signal::derive(move || is_free.get() && place.get().0 + 1 < place.get().1);
    view! {
        <div class="tv-flow-set tv-flow-wide">
        <span aria-hidden="true">{text(|w: &Words| w.flow_name)}</span>
        <TextBox
            label=text(|w: &Words| w.flow_name)
            value=Signal::derive(move || step.with(|step| step.title.clone()))
            on_edit=move |input: Input| {
                change(&|step| step.title.clone_from(&input.text));
                input
            }
        />
        </div>
        <div class="tv-flow-set tv-flow-wide">
        <span aria-hidden="true">{text(|w: &Words| w.flow_kind)}</span>
        <Select
            label=text(|w: &Words| w.flow_kind)
            options=kinds
            selected=Signal::derive(move || Some(step.with(|step| step.kind.id().to_owned())))
            on_select=pick
        />
        </div>
        <div class="tv-flow-set">
            <span>{text(|w: &Words| w.flow_people)}</span>
            <PeopleFilter
                label=text(|w: &Words| w.flow_people)
                people
                chosen=Signal::derive(move || step.with(|step| step.people.clone()))
                on_change=assign
            />
            <small dir="auto">
                {move || {
                    let names = step.with(|step| step.people.join(", "));
                    if names.is_empty() {
                        Words::of(&locale.get()).flow_no_people.to_owned()
                    } else {
                        names
                    }
                }}
            </small>
        </div>
        <Show when=has_many>
            <div class="tv-flow-set">
                <span>{text(|w: &Words| w.flow_answer)}</span>
                <Segments
                    name="flow-answer"
                    label=text(|w: &Words| w.flow_answer)
                    options=answers
                    selected=Signal::derive(move || step.with(|step| step.everyone))
                    on_select=move |everyone| change(&|step| step.everyone = everyone)
                />
            </div>
        </Show>
        <Show when=answered>
            <div class="tv-flow-set tv-flow-wide">
            <span aria-hidden="true">{text(|w: &Words| w.flow_days)}</span>
            <TextBox
                label=text(|w: &Words| w.flow_days)
                unit=MaybeProp::derive(move || Some(Words::of(&locale.get()).day_unit.to_owned()))
                keyboard=turevia_form::Keyboard::Digits
                value=Signal::derive(move || {
                    step.with(|step| {
                        if step.days == 0 { String::new() } else { step.days.to_string() }
                    })
                })
                on_edit=move |input: Input| {
                    // En çok üç rakam kalır.
                    // At most three digits stay.
                    let digits = input.text.chars().filter(char::is_ascii_digit);
                    let digits = digits.take(3).collect::<String>();
                    let days = digits.parse().unwrap_or(0);
                    change(&|step| step.days = days);
                    let text = if days == 0 { String::new() } else { days.to_string() };
                    let caret = input.caret.min(text.len());
                    Input::new(text, caret)
                }
            />
            </div>
            <div class="tv-flow-set tv-flow-wide">
            <span aria-hidden="true">{text(|w: &Words| w.flow_back)}</span>
            <Select
                label=text(|w: &Words| w.flow_back)
                options=backs
                selected=Signal::derive(move || {
                    let back = step.with(|step| step.back.clone());
                    Some(back.unwrap_or_else(|| AUTHOR.to_owned()))
                })
                on_select=turn
            />
            </div>
        </Show>
        <div class="tv-actions">
            <IconButton
                icon=Icon::ArrowUp
                label=text(|w: &Words| w.move_up)
                disabled=Signal::derive(move || !can_rise.get())
                on_press=move || id.with_value(|id| on_move(id, place.get_untracked().0 - 1))
            />
            <IconButton
                icon=Icon::ArrowDown
                label=text(|w: &Words| w.move_down)
                disabled=Signal::derive(move || !can_sink.get())
                on_press=move || id.with_value(|id| on_move(id, place.get_untracked().0 + 1))
            />
            <Button
                label=text(|w: &Words| w.delete)
                icon=Icon::Delete
                kind=ButtonKind::Quiet
                disabled=Signal::derive(move || !is_free.get() || place.get().1 < 2)
                on_press=move || on_remove.run(id.get_value())
            />
        </div>
    }
    .into_any()
}
