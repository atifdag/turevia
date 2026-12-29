use std::fmt::Write;

use leptos::ev::PointerEvent;
use leptos::html::Div;
use leptos::prelude::*;
use turevia_data::{BOARD_COLUMNS, Board, TileEdges, TileStep};
use turevia_locale::{Direction, fill};
use turevia_messages::Words;
use turevia_theme::{ButtonKind, Icon};
use web_sys::Element;

use crate::keep::keep;
use crate::popup::focus_first;
use crate::{IconView, PopupButton, text, use_locale};

/// Tutulan kutu: tutulduğu yer, o andaki pano ve kutunun yeni yerinden kaç piksel uzakta durduğu.
/// The box being held: where it was grabbed, the board at that moment and how many pixels the box is
/// away from its new place.
#[derive(Clone)]
struct Held {
    id: String,
    from: (f64, f64),
    board: Board,
    grip: Grip,
    shift: (f64, f64),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Grip {
    Title,
    Edges(TileEdges),
}

/// Kutunun panodaki yeri ve boyu, stil olarak.
/// The place and the size of a box on the board, as a style.
fn place_style(tile: &turevia_data::Tile) -> String {
    let ((x, y), (width, height)) = (tile.place(), tile.size());
    format!("--x:{};--y:{};--wide:{width};--tall:{height}", x + 1, y + 1)
}

/// Kutuları taşınan, boyu değişen, kapanan ve gizlenen özet panosu. Dar yerde kutular alt alta
/// iner.
/// A summary board whose boxes are moved, resized, folded and hidden. In a narrow place the boxes
/// go below each other.
#[component]
pub fn BoardView(
    /// Panonun ekran okuyucuda okunan adı.
    /// The name of the board read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Kutuların yerleri.
    /// The places of the boxes.
    board: RwSignal<Board>,
    /// Kutunun başlığı; kısa adını alır.
    /// The title of a box; takes its short name.
    #[prop(into)]
    title: Callback<String, String>,
    /// Kutunun içi; kısa adını alır.
    /// The inside of a box; takes its short name.
    #[prop(into)]
    draw: Callback<String, AnyView>,
    /// Yerleşimin tarayıcıda saklanacağı ad.
    /// The name under which the browser keeps the layout.
    #[prop(optional, into)]
    remember: Option<String>,
) -> impl IntoView {
    if let Some(name) = remember {
        keep(name, board, Board::layout, Board::set_layout);
    }
    let node = NodeRef::<Div>::new();
    let held = RwSignal::new(None::<Held>);
    // Menüsü açık olan kutu.
    // The box whose menu is open.
    let using = RwSignal::new(None::<String>);
    // Öğenin sayfadaki sırası değişince tarayıcı tutuşu bırakır ve menüyü kapatır; sıra, kullanıcı
    // işini bitirince yenilenir. O ana kadar yer stilden gelir.
    // When the order of an element on the page changes, the browser lets go of the grip and closes
    // the menu; the order is renewed when the user is done. Until then the place comes from the
    // style.
    let shown = Memo::new(move |before: Option<&Vec<String>>| {
        let id = |tile: &&turevia_data::Tile| tile.id().to_owned();
        let mut now = board.with(|board| board.shown().iter().map(id).collect::<Vec<_>>());
        let still = held.with(Option::is_some) || using.with(Option::is_some);
        if let (Some(before), true) = (before, still) {
            now.sort_by_key(|id| before.iter().position(|old| old == id));
        }
        now
    });
    Effect::new(move |_| {
        let listener = window_event_listener(leptos::ev::keydown, move |event| {
            if event.key() == "Escape"
                && let Some(before) = held.get_untracked()
            {
                board.set(before.board);
                held.set(None);
            }
        });
        on_cleanup(move || listener.remove());
    });
    let hidden = Memo::new(move |_| {
        board.with(|board| board.hidden().map(str::to_owned).collect::<Vec<_>>())
    });
    let choosing = RwSignal::new(false);
    let menu = move || {
        let row = |id: String| {
            let name = title.run(id.clone());
            let add = move |_| {
                board.update(|board| board.show(&id));
                choosing.set(false);
                let place = format!("[data-tile={id:?}] button");
                request_animation_frame(move || {
                    focus_first(node.get_untracked().as_deref(), &place);
                });
            };
            view! {
                <button type="button" class="tv-row" on:click=add>
                    <bdi>{name}</bdi>
                </button>
            }
        };
        let rows = hidden.get().into_iter().map(row).collect_view();
        view! { <div class="tv-options">{rows}</div> }
    };
    // Kutunun bırakılacağı yer.
    // The place where the box will be dropped.
    let target = move || {
        let id = held.with(|held| {
            let held = held.as_ref().filter(|held| held.grip == Grip::Title)?;
            Some(held.id.clone())
        })?;
        let style = board.with(|board| board.tile(&id).map(place_style))?;
        Some(view! { <div class="tv-tile-target" style=style></div> })
    };
    view! {
        <div class="tv-board" role="group" aria-label=move || label.get()>
            <div class="tv-actions">
                <PopupButton
                    label=text(|w: &Words| w.add_box)
                    icon=Icon::Add
                    open=choosing
                    disabled=Signal::derive(move || hidden.with(Vec::is_empty))
                >
                    {menu}
                </PopupButton>
            </div>
            <div
                class="tv-tiles"
                node_ref=node
                class:tv-holding=move || held.with(Option::is_some)
                style=move || format!("--rows:{}", board.with(Board::rows))
            >
                {target}
                <For
                    each=move || shown.get()
                    key=String::clone
                    children=move |id| view! { <TileView board held using title draw id grid=node /> }
                />
            </div>
        </div>
    }
    .into_any()
}

/// Kutuların tek sütuna dizilip dizilmediği.
/// Whether the boxes are in one column.
fn is_stacked(grid: NodeRef<Div>) -> bool {
    let columns = grid.get_untracked().and_then(|grid| {
        let style = window().get_computed_style(&grid).ok().flatten()?;
        style.get_property_value("grid-template-columns").ok()
    });
    columns.is_some_and(|columns| columns.split_whitespace().count() == 1)
}

#[component]
fn TileView(
    board: RwSignal<Board>,
    held: RwSignal<Option<Held>>,
    using: RwSignal<Option<String>>,
    title: Callback<String, String>,
    draw: Callback<String, AnyView>,
    id: String,
    grid: NodeRef<Div>,
) -> impl IntoView {
    let locale = use_locale();
    let id = StoredValue::new(id);
    let tile = Memo::new(move |_| id.with_value(|id| board.with(|board| board.tile(id).cloned())));
    let folded = Memo::new(move |_| tile.with(|tile| tile.as_ref().is_some_and(|t| t.is_folded())));
    let name = move || title.run(id.get_value());
    let style = move || {
        tile.with(|tile| {
            let tile = tile.as_ref()?;
            let mut style = place_style(tile);
            held.with(|held| {
                let own = held.as_ref().filter(|held| held.id == tile.id());
                if let Some(Held { shift: (x, y), .. }) = own {
                    let _ = write!(style, ";translate:{x:.1}px {y:.1}px");
                }
            });
            Some(style)
        })
    };
    // Fareye değil panoya göre; sürüklerken sayfa kayarsa kutu yine imlecin altındadır.
    // Measured from the board; if the page scrolls while dragging, the box is still under the
    // pointer.
    let point = move |event: &PointerEvent| {
        let corner = grid
            .get_untracked()
            .map(|grid| grid.get_bounding_client_rect());
        let corner = corner.map_or((0.0, 0.0), |corner| (corner.left(), corner.top()));
        (
            f64::from(event.client_x()) - corner.0,
            f64::from(event.client_y()) - corner.1,
        )
    };
    let grab = move |event: PointerEvent, grip: Grip, by_finger: bool| {
        // Parmak başlığın geri kalanında sayfayı kaydırır; telefonda kutu menüden taşınır.
        // On the rest of the title a finger scrolls the page; on a phone a box is moved from the
        // menu.
        let allowed = by_finger || event.pointer_type() != "touch";
        if !allowed || event.button() != 0 || is_stacked(grid) {
            return;
        }
        event.prevent_default();
        let _ = event_target::<Element>(&event).set_pointer_capture(event.pointer_id());
        held.set(Some(Held {
            id: id.get_value(),
            from: point(&event),
            board: board.get_untracked(),
            grip,
            shift: (0.0, 0.0),
        }));
    };
    let holding = held;
    let drag = move |event: PointerEvent| {
        let (Some(held), Some(grid)) = (held.get_untracked(), grid.get_untracked()) else {
            return;
        };
        let style = window().get_computed_style(&grid).ok().flatten();
        let read = |name: &str| {
            let value = style.as_ref()?.get_property_value(name).ok()?;
            value.trim_end_matches("px").parse::<f64>().ok()
        };
        let gap = read("column-gap").unwrap_or(0.0);
        let row = read("grid-auto-rows").unwrap_or(48.0) + gap;
        let column = (grid.get_bounding_client_rect().width() + gap) / f64::from(BOARD_COLUMNS);
        let turn = if locale.get_untracked().direction == Direction::RightToLeft {
            -1.0
        } else {
            1.0
        };
        let now = point(&event);
        let (across, down) = (now.0 - held.from.0, now.1 - held.from.1);
        let by = (across * turn / column, down / row);
        let Some(old) = held.board.tile(&held.id) else {
            return;
        };
        let add = |start: u16, by: f64| (f64::from(start) + by).round().clamp(0.0, 9_999.0) as u16;
        let mut next = held.board.clone();
        match held.grip {
            Grip::Title => {
                next.move_to(&held.id, add(old.place().0, by.0), add(old.place().1, by.1));
            }
            Grip::Edges(edges) => {
                let whole = |by: f64| by.round().clamp(-9_999.0, 9_999.0) as i32;
                next.stretch(&held.id, edges, (whole(by.0), whole(by.1)));
            }
        }
        if let (Grip::Title, Some(new)) = (held.grip, next.tile(&held.id)) {
            let steps = |new: u16, old: u16| f64::from(new) - f64::from(old);
            let moved = (
                steps(new.place().0, old.place().0) * turn * column,
                steps(new.place().1, old.place().1) * row,
            );
            let shift = (across - moved.0, down - moved.1);
            holding.update(|held| {
                if let Some(held) = held {
                    held.shift = shift;
                }
            });
        }
        if board.with_untracked(|board| *board != next) {
            board.set(next);
        }
    };
    let drop = move |_: PointerEvent| held.set(None);
    let act = move |change: &dyn Fn(&mut Board, &str)| {
        id.with_value(|id| board.update(|board| change(board, id)));
    };
    let step = move |step: TileStep| {
        let stacked = is_stacked(grid);
        act(&|board, id| match step {
            TileStep::Up if stacked => board.swap(id, false),
            TileStep::Down if stacked => board.swap(id, true),
            step => board.step(id, step),
        });
    };
    let open = RwSignal::new(false);
    Effect::new(move |before: Option<bool>| {
        let now = open.get();
        let own = id.get_value();
        if now {
            using.set(Some(own));
        } else if before == Some(true) {
            using.update(|using| {
                using.take_if(|using| *using == own);
            });
            // Sıra yenilenirken kaybolan odak menünün düğmesine döner.
            // The focus lost while the order is renewed returns to the button of the menu.
            request_animation_frame(move || {
                let lost = document()
                    .active_element()
                    .is_none_or(|one| one.local_name() == "body");
                if lost {
                    let place = format!("[data-tile={own:?}] [aria-haspopup]");
                    focus_first(grid.get_untracked().as_deref(), &place);
                }
            });
        }
        now
    });
    let menu = move || {
        let words = Words::of(&locale.get());
        let steps = [
            (TileStep::Up, words.move_up),
            (TileStep::Down, words.move_down),
            (TileStep::Back, words.move_back),
            (TileStep::Forward, words.move_forward),
            (TileStep::Wider, words.wider),
            (TileStep::Narrower, words.narrower),
            (TileStep::Taller, words.taller),
            (TileStep::Shorter, words.shorter),
        ];
        let across = |step: TileStep| {
            matches!(
                step,
                TileStep::Back | TileStep::Forward | TileStep::Wider | TileStep::Narrower
            )
        };
        let one_column = is_stacked(grid);
        let steps = steps
            .into_iter()
            .filter(|(one, _)| !(one_column && across(*one)));
        let row = |(one, label): (TileStep, &'static str)| {
            view! {
                <button type="button" class="tv-row" on:click=move |_| step(one)>
                    <bdi>{label}</bdi>
                </button>
            }
        };
        let hide = move |_| {
            open.set(false);
            act(&|board, id| board.hide(id));
        };
        view! {
            <div class="tv-options">
                {steps.map(row).collect_view()}
                <button type="button" class="tv-row" on:click=hide>
                    <bdi>{words.hide}</bdi>
                </button>
            </div>
        }
    };
    let title_id = move || format!("tv-tile-{}", id.get_value());
    let options = move || {
        let locale = locale.get();
        let values = [("name", name().as_str().into())];
        fill(Words::of(&locale).options_of, &locale, &values)
    };
    let edge = move |edges: TileEdges| {
        // Parmakla yalnız işareti görünen köşe tutulur.
        // With a finger only the corner whose mark is seen is held.
        let marked = edges.end && edges.bottom;
        let sides = [
            (edges.start, " tv-to-start"),
            (edges.end, " tv-to-end"),
            (edges.top, " tv-to-top"),
            (edges.bottom, " tv-to-bottom"),
        ];
        let sides = sides.into_iter().filter(|side| side.0).map(|side| side.1);
        let class = "tv-tile-edge".to_owned() + &sides.collect::<String>();
        view! {
            <span
                class=class
                aria-hidden="true"
                on:pointerdown=move |event| grab(event, Grip::Edges(edges), marked)
                on:pointermove=drag
                on:pointerup=drop
                on:pointercancel=drop
            ></span>
        }
    };
    let holds = move |moved: bool| {
        held.with(|held| {
            let own = held.as_ref();
            own.is_some_and(|h| id.with_value(|id| h.id == *id) && (h.grip == Grip::Title) == moved)
        })
    };
    let (is_held, is_moved) = (move || holds(false), move || holds(true));
    view! {
        <section
            class="tv-card tv-tile"
            class:tv-held=is_held
            class:tv-moved=is_moved
            class:tv-folded=move || folded.get()
            data-tile=id.get_value()
            aria-labelledby=title_id
            style=style
        >
            <div class="tv-tile-head">
                <span
                    class="tv-tile-grip"
                    aria-hidden="true"
                    on:pointerdown=move |event| grab(event, Grip::Title, true)
                    on:pointermove=drag
                    on:pointerup=drop
                    on:pointercancel=drop
                >
                    <IconView icon=Icon::Grip />
                </span>
                <h3
                    id=title_id
                    on:pointerdown=move |event| grab(event, Grip::Title, false)
                    on:pointermove=drag
                    on:pointerup=drop
                    on:pointercancel=drop
                >
                    <bdi>{name}</bdi>
                </h3>
                <button
                    type="button"
                    class="tv-tile-fold"
                    aria-label=name
                    aria-expanded=move || if folded.get() { "false" } else { "true" }
                    on:click=move |_| act(&|board, id| board.fold(id))
                >
                    {move || {
                        let icon = if folded.get() { Icon::ChevronDown } else { Icon::ChevronUp };
                        view! { <IconView icon /> }
                    }}
                </button>
                <PopupButton label=Signal::derive(options) only_icon=true kind=ButtonKind::Quiet open>
                    {menu}
                </PopupButton>
            </div>
            <div class="tv-tile-body" hidden=move || folded.get()>
                {draw.run(id.get_value())}
            </div>
            {TileEdges::ALL.into_iter().map(edge).collect_view()}
        </section>
    }
    .into_any()
}
