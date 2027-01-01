//! Gezinme panelinin satırları ve dibindeki manzara.\
//! The rows of the navigation pane and the scene at its bottom.

use accesskit::Role;
use iced::advanced::svg::{self, Renderer as _};
use iced::advanced::widget::{Id, Tree};
use iced::advanced::{Layout, Renderer as _, Widget, renderer};
use iced::keyboard::key::Named;
use iced::widget::{button, container, space};
use iced::{Border, Element, Length, Padding, Point, Rectangle, Size, Theme, mouse};
use turevia_messages::Words;
use turevia_shell::{MenuKey, NavItem, NavRow, Navigation, PaneLook, Region, places};
use turevia_theme::{Icon, SCENE_COVER, size};
use turevia_validation::Input;

use crate::app_panes::shrink_button;
use crate::button::LIT;
use crate::local::Wish;
use crate::part::Part;
use crate::short::Short;
use crate::ui::{Ui, paint};
use crate::wrap::passes;
use crate::{Button, MenuButton, MenuItem, Naming, TextBox};

/// Satırın yüksekliği.\
/// The height of a row.
const HEIGHT: f32 = 40.0;

/// Dipteki sabit satırın yüksekliği.\
/// The height of a pinned row at the bottom.
const PINNED: f32 = 34.0;

/// Alt düzeydeki satırın içerlemesi.\
/// How far a row of a lower level is set in.
const INDENT: f32 = 32.0;

/// Menünün kenar boşluğu.\
/// The space at the edges of the menu.
const GUTTER: f32 = size::GAP * 1.5;

/// Menüde olan.\
/// What happens in the menu.
#[derive(Debug, Clone)]
pub(crate) enum Step {
    Go(String),
    Turn(String),
    Search(Input),
    /// İnce menüyü genişletip aramaya geçer.\
    /// Widens the slim menu and goes to the search.
    Widen,
    /// Paneli inceltir veya genişletir.\
    /// Shrinks the pane or widens it.
    Shrink,
    /// Verilen satırdan komşusuna; `None` arama kutusudur.\
    /// From the given row to its neighbor; `None` is the search box.
    Walk(Option<String>, MenuKey),
}

/// Menünün çizimi.\
/// The drawing of the menu.
pub(crate) struct Nav<'b> {
    pub ui: Ui,
    pub items: &'b [NavItem],
    pub pinned: &'b [NavItem],
    pub current: &'b str,
    pub icon: &'b dyn Fn(&str) -> Icon,
    pub navigation: &'b Navigation,
    pub search: &'b Input,
    pub search_id: Id,
    /// Yerlerin kaydığı alan.\
    /// The area the places scroll in.
    pub list: Id,
    pub look: PaneLook,
    /// İnceltme düğmesinin kimliği.\
    /// The identity of the shrinking button.
    pub shrink_id: Id,
}

/// Satırın kimliği.\
/// The identity of a row.
pub(crate) fn row_id(id: &str) -> Id {
    Id::from(format!("nav-{id}"))
}

/// Yerin satırını kaydırma alanında görünür kılan istek; satır menüde yoksa istek de yoktur.\
/// The wish that makes the row of the place visible in the scroll area; if the menu has no such row
/// there is no wish.
pub(crate) fn reveal(navigation: &Navigation, items: &[NavItem], id: &str, list: &Id) -> Wish {
    let rows = navigation.rows(items);
    let Some(at) = rows.iter().position(|row| row.item.id == id) else {
        return Wish::NONE;
    };
    #[expect(clippy::cast_precision_loss, reason = "menüde az satır bulunur")]
    let top = GUTTER + at as f32 * (HEIGHT + EDGE);
    Wish::show(list.clone(), top, HEIGHT)
}

/// Odaktaki satırın komşusu. Aramadan aşağı inilir, ilk satırdan aramaya çıkılır.\
/// The neighbor of the focused row. One goes down from the search, and up to it from the first row.
pub(crate) fn neighbor(
    navigation: &Navigation,
    items: &[NavItem],
    pinned: &[NavItem],
    from: Option<&str>,
    key: MenuKey,
) -> Option<String> {
    let mut all = navigation.rows(items);
    all.extend(Navigation::default().rows(pinned));
    let at = from.and_then(|from| all.iter().position(|row| row.item.id == from));
    let to = match (at, key) {
        (None, MenuKey::Down) => 0,
        (Some(at), MenuKey::Down) => (at + 1).min(all.len().saturating_sub(1)),
        (Some(at), MenuKey::Up) => at.checked_sub(1)?,
        _ => return None,
    };
    all.get(to).map(|row| row.item.id.clone())
}

impl Nav<'_> {
    pub(crate) fn draw<'a>(&self) -> Element<'a, Step> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let slim = self.look == PaneLook::Strip;
        let rows = if slim {
            Navigation::default().rows(self.items)
        } else {
            self.navigation.rows(self.items)
        };
        let id = self.shrink_id.clone();
        let shrink = shrink_button(ui, Region::Navigation, self.look, id, Step::Shrink);
        let search: Element<'a, Step> = if slim {
            let open = Button::only_icon(ui, Icon::Search, words.search_menu);
            let top = vec![shrink.into(), open.on_press(Step::Widen).into()];
            let top = ui.column(top).spacing(EDGE).align_x(iced::Center);
            container(top).center_x(Length::Fill).into()
        } else {
            let naming = Naming::new(words.search_menu).bare();
            let naming = naming.id(self.search_id.clone());
            let search = TextBox::new(ui, &naming, self.search.clone(), Step::Search);
            let search = search.placeholder(words.search_menu).icon(Icon::Search);
            let search = search
                .on_key(|key| (key == Named::ArrowDown).then_some(Step::Walk(None, MenuKey::Down)));
            let top = ui
                .row(vec![ui.filling(search), shrink.into()])
                .spacing(EDGE);
            container(top).padding([0.0, GUTTER]).into()
        };
        let list: Element<'a, Step> = if rows.is_empty() {
            let told = Part::new(Role::Status, words.no_results, ui.muted(words.no_results));
            container(told.live())
                .padding(GUTTER * 2.0)
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else {
            let rows = rows.iter().map(|row| self.line(row, HEIGHT)).collect();
            let rows = container(ui.column(rows).spacing(EDGE)).padding(GUTTER);
            let area = ui.bare_scroll(rows);
            let area = area.id(self.list.clone());
            area.width(Length::Fill).height(Length::Fill).into()
        };
        let scene = ui.theme.scene.filter(|_| !slim);
        let list = match scene {
            Some(scene) => Element::new(Scenery {
                content: list,
                scene: svg::Handle::from_memory(scene.as_bytes()),
                cover: SCENE_COVER[usize::from(ui.dark)],
            }),
            None => list,
        };
        let mut parts = vec![search, list];
        if !self.pinned.is_empty() {
            let rows = Navigation::default().rows(self.pinned);
            let rows = rows.iter().map(|row| self.line(row, PINNED)).collect();
            let rows = ui.column(rows).spacing(EDGE);
            parts.push(container(ui.separator()).padding([0.0, GUTTER]).into());
            parts.push(container(rows).padding([EDGE, GUTTER]).into());
        }
        let inside = ui.column(parts).spacing(0).height(Length::Fill);
        let inside = container(inside).height(Length::Fill);
        inside.padding(Padding::ZERO.top(size::GAP)).into()
    }

    fn line<'a>(&self, row: &NavRow<'_>, height: f32) -> Element<'a, Step> {
        let item = row.item;
        let holds = item.holds(self.current);
        if self.look == PaneLook::Strip {
            return self.short(item, holds);
        }
        let (press, open) = if item.is_section() {
            (Step::Turn(item.id.clone()), Some(row.open))
        } else {
            (Step::Go(item.id.clone()), None)
        };
        // Kapalı bölümde kalan yer, bölümün satırında belli olur.
        // A place left in a closed section is shown on the row of the section.
        let here = holds && !row.open;
        let ui = &self.ui;
        let colors = *ui.colors();
        let top = row.level == 0;
        let ink = match (here, top) {
            (true, _) => colors.text.mix(colors.accent, 0.68),
            (false, true) => colors.text.mix(colors.accent, 0.28),
            _ => colors.text,
        };
        let mark = container(space()).width(4).height(height * 0.55);
        let accent = paint(colors.accent).scale_alpha(if here { 1.0 } else { 0.0 });
        let mark = mark.style(move |_| {
            container::background(accent).border(iced::border::rounded(size::SMALL_RADIUS))
        });
        #[expect(clippy::cast_precision_loss, reason = "menüde birkaç düzey bulunur")]
        let inset = size::GAP + row.level as f32 * INDENT;
        let mut parts = vec![mark.into(), space().width(inset).into()];
        if top {
            let icon = colors.text.mix(colors.accent, 0.72);
            parts.push(ui.icon((self.icon)(&item.id), icon));
            parts.push(space().width(GUTTER).into());
        }
        let label = Short::new(ui, item.label.clone()).ink(paint(ink));
        let label = if here || top { label.strong() } else { label };
        parts.push(ui.filling(label));
        if let Some(open) = open {
            let icon = if open {
                Icon::ChevronUp
            } else {
                Icon::ChevronDown
            };
            parts.push(ui.sized_icon(icon, paint(colors.muted), 16.0));
        }
        let edge = Padding::ZERO;
        let edge = if ui.rtl() {
            edge.left(GUTTER)
        } else {
            edge.right(GUTTER)
        };
        let drawn = container(ui.row(parts).spacing(0));
        let drawn = button(drawn.width(Length::Fill).center_y(height))
            .padding(edge)
            .width(Length::Fill)
            .on_press(press.clone())
            .style(move |_, status| {
                let held = matches!(status, button::Status::Hovered | button::Status::Pressed);
                let ground = match (here, held) {
                    (true, _) => Some(colors.surface.mix(colors.accent, LIT)),
                    (false, true) => Some(colors.surface.mix(colors.accent, 0.08)),
                    _ => None,
                };
                button::Style {
                    background: ground.map(|ground| paint(ground).into()),
                    text_color: paint(ink),
                    border: Border {
                        radius: size::CONTROL_RADIUS.into(),
                        ..Border::default()
                    },
                    ..button::Style::default()
                }
            });
        let role = if open.is_some() {
            Role::Button
        } else {
            Role::Link
        };
        let mut part = Part::new(role, item.label.clone(), drawn);
        part.facts.expanded = open;
        part.facts.selected = here.then_some(true);
        part.facts.tell_state(ui);
        let (id, message) = (item.id.clone(), press.clone());
        part.keys(ui, move |key| {
            let walk = |key| Step::Walk(Some(id.clone()), key);
            Some(match key {
                Named::Enter | Named::Space => message.clone(),
                Named::ArrowUp => walk(MenuKey::Up),
                Named::ArrowDown => walk(MenuKey::Down),
                _ => return None,
            })
        })
        .ring_within(colors.accent)
        .on_press(press)
        .id(row_id(&item.id))
        .into()
    }

    /// İnce menünün satırı: bölümün yerleri yanında açılır.\
    /// A row of the slim menu: the places of a section open beside it.
    fn short<'a>(&self, item: &NavItem, here: bool) -> Element<'a, Step> {
        let ui = &self.ui;
        let icon = (self.icon)(&item.id);
        let drawn: Element<'a, Step> = if item.is_section() {
            let all = places(&item.items).into_iter().map(|place| {
                let here = place.id == self.current;
                MenuItem::new(place.label)
                    .checked(here)
                    .on_press(Step::Go(place.id))
            });
            let menu = MenuButton::only_icon(ui, icon, item.label.clone(), all.collect());
            menu.lit(here).beside().id(row_id(&item.id)).into()
        } else {
            let button = Button::only_icon(ui, icon, item.label.clone()).lit(here);
            let button = button.on_press(Step::Go(item.id.clone()));
            button.id(row_id(&item.id)).into()
        };
        container(drawn)
            .center_x(Length::Fill)
            .center_y(HEIGHT)
            .into()
    }
}

const EDGE: f32 = size::GAP / 2.0;

/// Arkasında, dibe yaslı bir çizim duran kaydırılan liste. Liste çizimin üstüne taşınca çizim
/// soluklaşır.\
/// A scrolling list with a drawing behind it that leans on the bottom. The drawing fades when the
/// list reaches over it.
struct Scenery<'a, Message> {
    content: Element<'a, Message>,
    scene: svg::Handle,
    cover: f32,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Scenery<'_, Message> {
    passes!(content: children size layout operate mouse update overlay);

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
        let bounds = layout.bounds();
        let own = renderer.measure_svg(&self.scene);
        #[expect(clippy::cast_precision_loss, reason = "çizimin boyu küçüktür")]
        let share = own.height as f32 / (own.width.max(1) as f32);
        let height = bounds.width * share;
        let place = Rectangle::new(
            Point::new(bounds.x, bounds.y + bounds.height - height),
            Size::new(bounds.width, height),
        );
        let list = layout.children().next().map(|list| list.bounds().height);
        let under = list.is_some_and(|list| list > bounds.height - height * 0.5);
        let cover = self.cover * if under { 0.6 } else { 1.0 };
        let scene = svg::Svg::new(self.scene.clone()).opacity(cover);
        let content = self.content.as_widget();
        renderer.with_layer(bounds, |renderer| {
            renderer.draw_svg(scene, place, bounds);
        });
        renderer.with_layer(*viewport, |renderer| {
            let tree = &tree.children[0];
            content.draw(tree, renderer, theme, style, layout, cursor, viewport);
        });
    }
}
