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
// Uygulamanın yazıları ve hazır sözler.
let (texts, words) = (ShopTexts::of(&locale), Words::of(&locale));
// Menünün satırları; kısa ad, sayfanın adresidir.
let items = [
    NavItem::new("/", texts.board_view),
    // Açılıp kapanan bölüm ve içindeki sayfalar.
    NavItem::section("sales", texts.sales, [
        NavItem::new("/customers", texts.customers),
        NavItem::new("/orders", texts.order_list),
    ]),
];
// Bulunulan sayfanın bölümü açık gelir; bu yüzden dört satır görünür.
let mut navigation = Navigation::at(&items, "/orders");
assert_eq!(navigation.rows(&items).len(), 4);
// Menüde arama; büyük küçük harf ayırmaz.
navigation.search("MÜŞ");
// Bulunan satır, bölümüyle birlikte kalır.
let labels: Vec<_> = navigation.rows(&items).iter().map(|row| row.item.label.as_str()).collect();
assert_eq!(labels, [texts.sales, texts.customers]);

// Her satırın yazısı ve basılabilir olup olmadığı.
let rows = [(words.copy, true), (words.edit, false), (words.delete, true)];
let mut menu = Menu::new(&rows);
// Aşağı ok, basılamayan satırı atlar.
menu.press(MenuKey::Down, &rows);
assert_eq!(menu.at(), 2);

// Komut aramasında çıkacak işler.
let commands = [Command::new("/orders", texts.order_list), Command::new("dark", words.dark).group(words.look)];
let mut palette = Palette::default();
// Sözcüklerin ilk harfleri yeter; bölüm adında da aranır.
palette.search("gör koyu");
assert_eq!(palette.found(&commands)[0].id, "dark");

// İlk, en küçük ve en büyük boyut.
let mut panel = Panel::new(300, 220, 480);
// Sınırı aşan boyut en büyüğe iner.
panel.resize(900);
assert_eq!(panel.size(), 480);

// Değer, Apple bilgisayarda doğru olur; kısayol ona göre yazılır.
assert_eq!(Shortcut::command("k").label(false), "Ctrl+K");
assert_eq!(Shortcut::command("k").label(true), "⌘K");
```

- Yerin kısa adı sayfanın adresidir. `Navigation::at` bulunulan yerin bölümünü açık getirir. Başka yere geçilince `show` o yerin bölümlerini açar, ötekileri kapatır; `toggle` ile açılan bölüm o zamana kadar açık kalır.
- `Menu` pasif satırları atlar; `false` verilen satır pasiftir.
- `Palette` her sözcüğü işin adında ve bölümünün adında arar, son kullanılanları başa alır.
- `Panel` boyutu sınırlar içinde tutar; kullanıcının seçimini `layout` verir, `set_layout` geri okur. Saklamak için [Tercihler ve taslaklar](store.md) sayfasına bakın.
- `Shortcut::command` Windows ve Linux'ta Ctrl, Apple'da Cmd demektir.

## Web'de çerçeve

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::messages::Words;
use turevia::shell::{NavItem, Panel, Shortcut};
use turevia::theme::Icon;
use turevia::web::{AppFrame, FramePane, MenuButton, MenuItem, PageHeader, text, use_locale};

#[component]
fn Shop() -> impl IntoView {
    // Arayüzün o anki dili.
    let locale = use_locale();
    // Açık olan sayfanın kısa adı.
    let page = RwSignal::new("/basket".to_owned());
    // Menünün satırları. Dil değişince adları da değişir.
    let items = Signal::derive(move || {
        vec![NavItem::new("/basket", ShopTexts::of(&locale.get()).basket)]
    });
    // Menünün en altında duran satırlar.
    let pinned = Signal::derive(move || {
        vec![NavItem::new("/settings", Words::of(&locale.get()).settings)]
    });
    // Sayfadaki menünün satırları.
    let actions = Signal::derive(move || {
        // `|| ()` yerine yapılacak işi yazın.
        let copy = MenuItem::new(Words::of(&locale.get()).copy, || ());
        // Satırın simgesi ve sağında görünen kısayol.
        vec![copy.icon(Icon::Copy).shortcut(Shortcut::command("C"))]
    });
    // Ayrıntı panelinin boyutu ve açık olup olmadığı.
    let details = RwSignal::new(Panel::DETAILS);
    // Ayrıntı panelinin içi.
    let chosen = || view! { <p>{text(|t: &ShopTexts| t.basket)}</p> };
    view! {
        <AppFrame
            // Üst çubukta görünen ad.
            name=text(|t: &ShopTexts| t.basket)
            items
            pinned
            // Menüdeki her satırın simgesi.
            icon=|id: String| if id == "/settings" { Icon::Settings } else { Icon::Home }
            current=page
            // Menüden bir satır seçilince çalışır.
            on_go=move |id| page.set(id)
            // `remember`, panelin boyutunu bu adla tarayıcıda saklar.
            details=FramePane::new(details, chosen).remember("shop-details")
            // Menünün durumu da saklanır.
            remember="shop-menu"
        >
            // Sayfanın içi buradan başlar.
            <PageHeader title=text(|t: &ShopTexts| t.basket) />
            <MenuButton label=text(|w: &Words| w.options) items=actions />
        </AppFrame>
    }
}
```

- Bölgelerin adları ve kimlikleri masaüstündekiyle aynıdır: üst çubuk (`title-bar`), gezinme paneli (`navigation`), çalışma alanı (`workspace`), ayrıntı paneli (`details`), alt panel (`bottom`) ve durum çubuğu (`status-bar`). Kimlik, bölgenin `data-region` özelliğindedir.
- Üç panel üst çubuktaki düğmesiyle gösterilip gizlenir, kendi düğmesiyle incelir, kenarından boyutlanır. Kenar içeri çekilince panel önce incelir, sonra kapanır; çift tıklayınca ilk boyutuna döner. Kısayollar sırayla Ctrl+B, Ctrl+Alt+B ve Ctrl+J'dir; Ctrl+K komut paletini açar.
- `details` ve `bottom` bir `FramePane` alır; ilk değerleri `Panel::DETAILS` ve `Panel::BOTTOM`'dur. Panel yalnız bazı sayfalarda duracaksa `Option<FramePane>` veren bir `Signal` yazın. `remember` boyutu ve hâli tarayıcıda saklar.
- Ayrıntı paneli açıkken ekran 70 rem'den darsa gezinme paneli ince durur. 56 rem'den dar ekranda yan paneller sayfanın üstünde birer birer açılır, Esc ile veya dışına basınca kapanır.
- `on_go` verirseniz sayfayı uygulamanız değiştirir; vermezseniz tarayıcı o adrese gider.
- `switcher` adın yanına kurum, şube veya çalışma alanı seçtiren bir menü koyar; içine simgesi olan bir `MenuButton` yazın. Yer daralınca yalnız simgesi kalır.
- Üst çubuktakiler alttaki bölgelere kendiliğinden hizalanır ve panellerle birlikte kayar. Yer azaldıkça önce yazılar gizlenir, düğmeler kalır; telefonda panelleri komut aramasından açabilirsiniz.
- `tools` üst çubuğun sonuna düğme, `status` alta durum çubuğu ekler. `commands` ve `on_command` aramaya kendi işlerinizi katar.
- `LanguageMenu` ve `LookMenu` üst çubuk için hazır menülerdir; `tools` içine koyun. Birincisinde dil, ikincisinde görünüm (Sistem, Açık, Koyu) ile renk noktalı temalar seçilir. Seçimi uygulamanız saklar.
- Hesap menüsünün üstünde kişinin adı ve adresi dursun diye ilk satıra `MenuItem::heading("Ada Brook").detail("ada@example.com")` yazın. Başlığa basılmaz, klavye onu atlar; ekran okuyucu bölümün adı olarak okur.
- `logo` 32 piksel yüksekliğinde durur, eni kendi biçimine göre büyür. Geniş amblem ezilmez; `svg` öğesine `viewBox` yazın.
- “Sayfaya geç” bağlantısı adresi değiştirmez; yolunu `#/…` ile yazan uygulamada da kullanılabilir.
- `tools` içine düğme de koyabilirsiniz. Telefonda çubuk tek satırda kalsın diye web'deki düğmeye simge verin: dar ekranda yalnız simgesi görünür, adını ekran okuyucu okur. Simgesiz düğme sığmazsa çubuk ikinci satıra iner.
- `SplitButton`, `ContextMenu`, `Tabs`, `Collapse`, `PanelView` ve `Avatar` çerçevesiz de kullanılır. Kendi kısayollarınızı `use_shortcuts` ile verin.

## Giriş, kayıt ve açılış

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::web::{EntryScreen, SignIn, SignInForm, text};

#[component]
fn Enter() -> impl IntoView {
    // İş sürerken doğru olur; düğme yeniden basılamaz.
    let busy = RwSignal::new(false);
    // Yalnız alanlar doğru doldurulunca çalışır.
    let send = move |typed: SignIn| {
        // Parolayı sunucuda burada denetlersiniz.
        busy.set(true);
        // typed.email, typed.password, typed.stay
    };
    view! {
        // Ekranın düzeni ve uygulamanın adı.
        <EntryScreen name=text(|t: &ShopTexts| t.basket)>
            // `reset` ve `sign_up`, parola yenileme ve kayıt sayfalarının adresleridir.
            <SignInForm busy on_submit=send reset="/reset" sign_up="/sign-up" />
        </EntryScreen>
    }
}
```

- Form boş ve hatalı alanı kendisi söyler; `on_submit` yalnız alanlar uygun olunca çalışır. Parolayı denetlemek ve oturumu açmak uygulamanızın işidir.
- Giriş olmazsa nedeni `error` ile verin; e-postanın kayıtlı olup olmadığını belli etmeyen bir cümle yazın.
- `SignUpForm` kayıt, `ResetForm` parola yenileme, `SplashScreen` açılış, `WelcomeScreen` tanıtım ekranıdır. `SettingsCard`, `SettingRow` ve `AboutCard` ayarlar sayfasını kurar.
- `WelcomeScreen` ilk ekranın arkasında sessiz bir video döndürebilir: `film=Film { video, picture }`. Dosyaları kendi adresinizden sunun. Sunucunuz `Range` başlığını yanıtlamalıdır, yoksa Safari videoyu oynatmaz. `picture` videonun ilk karesidir; az hareket isteyen kullanıcı yalnız onu görür.
