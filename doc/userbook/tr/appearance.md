# Görünüm

`theme` özelliği temaları, ölçüleri ve simgeleri; `fonts` özelliği yazı tipini verir.

## Temalar

Beş tema hazır gelir: Turevia (`turevia`), Bahar (`spring`), Yaz (`summer`), Güz (`autumn`) ve Kış (`winter`). Her birinin açık ve koyu hâli vardır.

Kendi temanızı hazır bir temadan başlayarak yazın. `check`, zemininde okunmayan renkleri söyler; hata dönerse temayı kullanmayın.

```rust
use turevia::theme::{Color, Theme, output};

let mut shop = Theme::SPRING;
shop.id = "shop";
shop.light.accent = Color::hex("#1F6F43");
assert_eq!(shop.check(), Ok(()));

let css = output::css(&[shop, Theme::TUREVIA]);
assert!(css.contains("--tv-accent:light-dark(#1F6F43,"));
```

Web'de `css` işlevinin verdiği metni sayfanın stiline ekleyin. İlk yazdığınız tema, seçim yapılmamışsa kullanılır. Kullanıcının seçimi sayfanın `html` etiketinde durur:

```html
<html lang="tr" dir="ltr" data-theme="shop" data-look="dark">
```

`data-look` değeri `system`, `light` veya `dark` olur. Yazılmazsa sistemin seçimi kullanılır. Kendi stilinizde renkleri görev adıyla kullanın: `var(--tv-surface)`, `var(--tv-text)`, `var(--tv-accent)`.

## Simgeler

```rust
use turevia::theme::Icon;

assert_eq!(Icon::Save.id(), "save");
assert!(Icon::Save.svg().starts_with("<svg"));
```

Simge, bulunduğu yazının rengini alır. `Icon::ALL` bütün simgeleri verir. `turns` doğru dönüyorsa simgeyi sağdan sola dilde yatay çevirin.

## Yazı tipi

```rust
use turevia::fonts;

assert_eq!(fonts::FAMILY, "Vazirmatn");
assert!(fonts::LICENSE.contains("SIL OPEN FONT LICENSE"));
```

Vazirmatn, Latin ve Arapça harfleri birlikte taşır. Web için `WEB_REGULAR` ve `WEB_SEMIBOLD`, masaüstü ve telefon için `REGULAR` ve `SEMIBOLD` dosyalarını kullanın. Yazı tipini dağıtan uygulama `LICENSE` metnini de dağıtır.
