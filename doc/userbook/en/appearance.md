# Appearance

The `theme` feature gives you themes, sizes and icons; the `fonts` feature gives you the typeface.

## Themes

Five themes are ready to use: Turevia (`turevia`), Spring (`spring`), Summer (`summer`), Autumn (`autumn`) and Winter (`winter`). Each has a light and a dark look.

Start your own theme from a ready one. `check` names the colours that cannot be read on their background; do not use the theme if it returns an error.

```rust
use turevia::theme::{Color, Theme, output};

let mut shop = Theme::SPRING;
shop.id = "shop";
shop.light.accent = Color::hex("#1F6F43");
assert_eq!(shop.check(), Ok(()));

let css = output::css(&[shop, Theme::TUREVIA]);
assert!(css.contains("--tv-accent:light-dark(#1F6F43,"));
```

On the web, add the text returned by `css` to the style of your page. The first theme you list is used when nothing is chosen. The user's choice is kept on the `html` tag:

```html
<html lang="tr" dir="ltr" data-theme="shop" data-look="dark">
```

`data-look` is `system`, `light` or `dark`. Without it, the system's choice is used. In your own styles, use colours by their role: `var(--tv-surface)`, `var(--tv-text)`, `var(--tv-accent)`.

## Icons

```rust
use turevia::theme::Icon;

assert_eq!(Icon::Save.id(), "save");
assert!(Icon::Save.svg().starts_with("<svg"));
```

An icon takes the colour of the text around it. `Icon::ALL` lists every icon. If `turns` returns true, mirror the icon in right-to-left languages.

## Typeface

```rust
use turevia::fonts;

assert_eq!(fonts::FAMILY, "Vazirmatn");
assert!(fonts::LICENSE.contains("SIL OPEN FONT LICENSE"));
```

Vazirmatn contains both Latin and Arabic letters. Use `WEB_REGULAR` and `WEB_SEMIBOLD` on the web, `REGULAR` and `SEMIBOLD` on desktop and phones. An application that ships the typeface also ships the `LICENSE` text.
