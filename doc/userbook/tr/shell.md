# Uygulama çerçevesi

`shell` özelliği gezinme menüsünün, menülerin, komut paletinin, kısayolların ve panellerin durumunu tutar. Ekran çizmez.

Örneklerdeki `ShopTexts` uygulamanın yazı takımıdır; [Dil, sayı ve tarih](locale.md#yazılar-ve-çeviriler) sayfasındaki gibi bir kez tanımlanır.

## Davranış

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

- Yerin kısa adı sayfanın adresidir. `Navigation::at` bulunulan yerin bölümünü açık getirir. Başka yere geçilince `show` o yerin bölümlerini açar, ötekileri kapatır; `toggle` ile açılan bölüm o zamana kadar açık kalır.
- `Menu` pasif satırları atlar; `false` verilen satır pasiftir.
- `Palette` her sözcüğü işin adında ve bölümünün adında arar, son kullanılanları başa alır.
- `Panel` boyutu sınırlar içinde tutar; `layout` ve `set_layout` ile kullanıcının seçimini saklayabilirsiniz.
- `Shortcut::command` Windows ve Linux'ta Ctrl, Apple'da Cmd demektir.

## Web'de çerçeve

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::messages::Words;
use turevia::shell::{NavItem, Shortcut};
use turevia::theme::Icon;
use turevia::web::{AppFrame, MenuButton, MenuItem, PageHeader, text, use_locale};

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
    view! {
        <AppFrame
            name=text(|t: &ShopTexts| t.basket)
            items
            pinned
            icon=|id: String| if id == "/settings" { Icon::Settings } else { Icon::Home }
            current=page
            on_go=move |id| page.set(id)
            remember="shop-menu"
        >
            <PageHeader title=text(|t: &ShopTexts| t.basket) />
            <MenuButton label=text(|w: &Words| w.options) items=actions />
        </AppFrame>
    }
}
```

- Ctrl+B menüyü geniş, ince ve gizli hâle geçirir, Ctrl+K komut paletini açar. Dar ekranda menü sayfanın üstünde açılır.
- `on_go` verirseniz sayfayı uygulamanız değiştirir; vermezseniz tarayıcı o adrese gider.
- `tools` üst çubuğun sonuna düğme, `status` alta durum çubuğu ekler. `commands` ve `on_command` aramaya kendi işlerinizi katar.
- `LanguageMenu` ve `LookMenu` üst çubuk için hazır menülerdir; `tools` içine koyun. Birincisinde dil, ikincisinde görünüm (Sistem, Açık, Koyu) ile renk noktalı temalar seçilir. Seçimi uygulamanız saklar.
- `SplitButton`, `ContextMenu`, `Tabs`, `Collapse`, `PanelView` ve `Avatar` çerçevesiz de kullanılır. Kendi kısayollarınızı `use_shortcuts` ile verin.

## Giriş, kayıt ve açılış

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

- Form boş ve hatalı alanı kendisi söyler; `on_submit` yalnız alanlar uygun olunca çalışır. Parolayı denetlemek ve oturumu açmak uygulamanızın işidir.
- Giriş olmazsa nedeni `error` ile verin; e-postanın kayıtlı olup olmadığını belli etmeyen bir cümle yazın.
- `SignUpForm` kayıt, `ResetForm` parola yenileme, `SplashScreen` açılış, `WelcomeScreen` tanıtım ekranıdır. `SettingsCard`, `SettingRow` ve `AboutCard` ayarlar sayfasını kurar.
- `WelcomeScreen` ilk ekranın arkasında sessiz bir video döndürebilir: `film=Film { video, picture }`. Dosyaları kendi adresinizden sunun. Sunucunuz `Range` başlığını yanıtlamalıdır, yoksa Safari videoyu oynatmaz. `picture` videonun ilk karesidir; az hareket isteyen kullanıcı yalnız onu görür.
