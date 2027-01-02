# Application frame

The `shell` feature keeps the state of the navigation menu, menus, command search, shortcuts and panels. It draws no screen.

`ShopTexts` in the examples is the text set of the application; it is declared once, as shown in [Language, numbers and dates](locale.md#texts-and-translations).

## Behavior

```rust
use shop::ShopTexts;
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::shell::{Menu, MenuKey, NavItem, Navigation, Palette, Command, Panel, Shortcut};

let locale = Locale::TURKISH;
let (texts, words) = (ShopTexts::of(&locale), Words::of(&locale));
let items = [
    NavItem::new("/", texts.board_view),
    NavItem::section("sales", texts.sales, [
        NavItem::new("/customers", texts.customers),
        NavItem::new("/orders", texts.order_list),
    ]),
];
let mut navigation = Navigation::at(&items, "/orders");
assert_eq!(navigation.rows(&items).len(), 4);
navigation.search("MÜŞ");
let labels: Vec<_> = navigation.rows(&items).iter().map(|row| row.item.label.as_str()).collect();
assert_eq!(labels, [texts.sales, texts.customers]);

let rows = [(words.copy, true), (words.edit, false), (words.delete, true)];
let mut menu = Menu::new(&rows);
menu.press(MenuKey::Down, &rows);
assert_eq!(menu.at(), 2);

let commands = [Command::new("/orders", texts.order_list), Command::new("dark", words.dark).group(words.look)];
let mut palette = Palette::default();
palette.search("gör koyu");
assert_eq!(palette.found(&commands)[0].id, "dark");

let mut panel = Panel::new(300, 220, 480);
panel.resize(900);
assert_eq!(panel.size(), 480);

assert_eq!(Shortcut::command("k").label(false), "Ctrl+K");
assert_eq!(Shortcut::command("k").label(true), "⌘K");
```

- The short name of a place is the address of its page. `Navigation::at` brings the section of the current place open. When the user goes to another place, `show` opens the sections of that place and closes the others; a section opened with `toggle` stays open until then.
- `Menu` skips disabled rows; a row given with `false` is disabled.
- `Palette` looks for every word in the name of the action and of its section and puts the recently used ones first.
- `Panel` keeps the size within its limits; you can store the user's choice with `layout` and `set_layout`.
- `Shortcut::command` means Ctrl on Windows and Linux and Cmd on Apple.

## The frame on the web

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::messages::Words;
use turevia::shell::{NavItem, Panel, Shortcut};
use turevia::theme::Icon;
use turevia::web::{AppFrame, FramePane, MenuButton, MenuItem, PageHeader, text, use_locale};

#[component]
fn Shop() -> impl IntoView {
    let locale = use_locale();
    let page = RwSignal::new("/basket".to_owned());
    let items = Signal::derive(move || {
        vec![NavItem::new("/basket", ShopTexts::of(&locale.get()).basket)]
    });
    let pinned = Signal::derive(move || {
        vec![NavItem::new("/settings", Words::of(&locale.get()).settings)]
    });
    let actions = Signal::derive(move || {
        let copy = MenuItem::new(Words::of(&locale.get()).copy, || ());
        vec![copy.icon(Icon::Copy).shortcut(Shortcut::command("C"))]
    });
    let details = RwSignal::new(Panel::DETAILS);
    let chosen = || view! { <p>{text(|t: &ShopTexts| t.basket)}</p> };
    view! {
        <AppFrame
            name=text(|t: &ShopTexts| t.basket)
            items
            pinned
            icon=|id: String| if id == "/settings" { Icon::Settings } else { Icon::Home }
            current=page
            on_go=move |id| page.set(id)
            details=FramePane::new(details, chosen).remember("shop-details")
            remember="shop-menu"
        >
            <PageHeader title=text(|t: &ShopTexts| t.basket) />
            <MenuButton label=text(|w: &Words| w.options) items=actions />
        </AppFrame>
    }
}
```

- The regions have the same names and identities as on the desktop: title bar (`title-bar`), navigation pane (`navigation`), workspace (`workspace`), details pane (`details`), bottom pane (`bottom`) and status bar (`status-bar`). The identity is in the `data-region` attribute of the region.
- The three panes are shown and hidden with their button in the title bar, shrunk with their own button and resized by their edge. When the edge is pulled in, the pane gets thin first and closes after that; a double click brings back its first size. The shortcuts are Ctrl+B, Ctrl+Alt+B and Ctrl+J in that order, and Ctrl+K opens the command search.
- `details` and `bottom` take a `FramePane`; the first values are `Panel::DETAILS` and `Panel::BOTTOM`. If the pane stands only on some pages, write a `Signal` that gives an `Option<FramePane>`. `remember` keeps the size and the state in the browser.
- While the details pane is open and the screen is narrower than 70 rem, the navigation pane stays thin. Below 56 rem the side panes open over the page, one at a time, and close with Esc or a press outside.
- If you give `on_go` your app changes the page; otherwise the browser goes to that address.
- `switcher` puts a menu beside the name that lets the user choose an organization, a branch or a workspace; write a `MenuButton` that has an icon in it. When room runs out only its icon is left.
- What is in the top bar aligns itself to the regions below and slides together with the panes. As room runs out the texts are hidden first and the buttons stay; on a phone you can open the panes from the command search.
- `tools` adds buttons to the end of the top bar and `status` adds a status bar at the bottom. `commands` and `on_command` add your own actions to the search.
- `LanguageMenu` and `LookMenu` are ready menus for the top bar; put them inside `tools`. The first chooses the language, the second the look (System, Light, Dark) and the themes with their color dots. Your app stores the choice.
- You can put buttons in `tools` as well. So that the bar stays in one row on a phone, give the button an icon on the web: on a narrow screen only the icon is seen and a screen reader reads its name. If a button without an icon does not fit, the bar goes down to a second row.
- `SplitButton`, `ContextMenu`, `Tabs`, `Collapse`, `PanelView` and `Avatar` are used without the frame too. Give your own shortcuts with `use_shortcuts`.

## Signing in, signing up and starting

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::web::{EntryScreen, SignIn, SignInForm, text};

#[component]
fn Enter() -> impl IntoView {
    let busy = RwSignal::new(false);
    let send = move |typed: SignIn| {
        busy.set(true);
        // typed.email, typed.password, typed.stay
    };
    view! {
        <EntryScreen name=text(|t: &ShopTexts| t.basket)>
            <SignInForm busy on_submit=send reset="/reset" sign_up="/sign-up" />
        </EntryScreen>
    }
}
```

- The form itself reports empty and wrong fields; `on_submit` runs only when the fields are fine. Checking the password and opening the session is the work of your app.
- If signing in fails give the reason with `error`; write a sentence that does not reveal whether the email is registered.
- `SignUpForm` is for signing up, `ResetForm` for resetting the password, `SplashScreen` for starting and `WelcomeScreen` for introducing the product. `SettingsCard`, `SettingRow` and `AboutCard` build the settings page.
- `WelcomeScreen` can repeat a silent video behind the first screen: `film=Film { video, picture }`. Serve the files from your own address. Your server must answer the `Range` header, otherwise Safari does not play the video. `picture` is the first frame of the video; a user who asked for less motion sees only that.
