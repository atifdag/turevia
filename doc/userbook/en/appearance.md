# Appearance

The `theme` feature gives you themes, sizes and icons; the `fonts` feature gives you the typeface.

## Themes

Six themes are ready to use: Plain (`plain`), Turevia (`turevia`), Spring (`spring`), Summer (`summer`), Autumn (`autumn`) and Winter (`winter`). Each has a light and a dark look.

Plain is the first in the list and is used when no choice was made. It is shown in the typeface of the operating system and in the accent colour the user chose there; it has no painted bar, no scene and no pattern. On the web the browser gives the accent colour. On the desktop write the `accent` value given by `desktop::settings` into `Theme::with_accent`; a colour that cannot be read is made darker or lighter by itself. Do this whichever theme is chosen; the theme menu shows the dot of Plain in this colour too.

The ready themes are only defaults: your application can change their colours and typeface. Start your own theme from a ready one. `check` names the colours that cannot be read on their background; do not use the theme if it returns an error.

The seasonal themes scatter small drawings on the background of the web page. Put the paths of your own drawings in `motifs`; leave it empty for a plain background.

```rust
use turevia::theme::{Color, Theme, output};

// Start from a ready theme and change only what you want.
let mut shop = Theme::SPRING;
// The short name of the theme; it must differ from the other themes.
shop.id = "shop";
// The name of the typeface you will use.
shop.font = Some("Shop Sans");
// Removes the decorative patterns.
shop.motifs = &[];
// The accent color in the light look.
shop.light.accent = Color::hex("#1F6F43");
// Checks that the texts can be told from their ground.
assert_eq!(shop.check(), Ok(()));

// Turns the themes into the style text to put on the page.
let css = output::css(&[shop, Theme::TUREVIA]);
assert!(css.contains("--tv-font:\"Shop Sans\";"));
assert!(css.contains("--tv-accent:light-dark(#1F6F43,"));
```

On the web, add the text returned by `css` to the style of your page. The first theme you list is used when nothing is chosen. The user's choice is kept on the `html` tag:

```html
<html lang="tr" dir="ltr" data-theme="shop" data-look="dark">
```

`data-look` is `system`, `light` or `dark`. Without it, the system's choice is used. In your own styles, use colours by their role: `var(--tv-surface)`, `var(--tv-text)`, `var(--tv-accent)`.

The scene of the theme stands at the bottom of the navigation menu. Put your own SVG text in `scene`; give `None` for a plain menu. The colors and the drawing of the top bar are in `bar`; the text of a painted bar is white, so choose dark colors. If you give `None`, the bar has the color of the page ground and its text takes the main text color.

A photo can also cover the ground of a web page that has no menu. Add the text of `output::picture` after that of `css`; it works out from the colors of the theme how much to lighten and darken the photo so that text over it can be read. The ready photo of Spring is in `SPRING_PICTURE`; serve it at the address you give:

```rust
use turevia::theme::{SPRING_PICTURE, Theme, output};

// Makes the theme take its picture from the address you serve.
let css = output::picture(&Theme::SPRING, "/pictures/spring.webp");
assert!(css.contains("/pictures/spring.webp"));
// The picture itself is in the package; you can write it to a file and serve it.
assert!(!SPRING_PICTURE.is_empty());
```

## Icons

```rust
use turevia::theme::Icon;

// Every icon has a short name that does not change.
assert_eq!(Icon::Save.id(), "save");
// The drawing of the icon; it can be put on the page without a component too.
assert!(Icon::Save.svg().starts_with("<svg"));
```

An icon takes the colour of the text around it. `Icon::ALL` lists every icon. If `turns` returns true, mirror the icon in right-to-left languages.

## Typeface

```rust
use turevia::fonts;

// The style text that loads the typefaces from the `/fonts` address.
let css = fonts::css(&fonts::ALL, "/fonts");
assert!(css.contains("/fonts/TureviaSans-Regular.woff2"));

// The name and the content of the file; serve this file at the same address.
let (file, bytes) = fonts::TUREVIA_SANS.web[0];
assert_eq!(file, "TureviaSans-Regular.woff2");
// The license of the typeface is in the package too.
assert!(!bytes.is_empty() && !fonts::TUREVIA_SANS.license.is_empty());
```

The theme chooses the typeface: Turevia, Spring and Winter use Turevia Sans; Summer and Autumn use Turevia Serif. Both contain Latin and Arabic letters.

On the web, add the `css` text to the style of your page and serve the `web` files from the address you gave; the browser downloads only those of the chosen theme. On desktop and phones, use the `regular` and `semibold` files. An application that ships a typeface also shows its `license` text.

To use your own typeface, write its family name in the `font` field and ship its file with your application: declare it with `@font-face` on the web, and add it to the application on desktop and phones. You do not need the `fonts` feature for this. `None` uses the system typeface.
