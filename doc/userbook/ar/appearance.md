<div dir="rtl">

# المظهر

تمنحك ميزة `theme` السمات والمقاسات والأيقونات، وتمنحك ميزة `fonts` الخط.

## السمات

خمس سمات جاهزة: Turevia (`turevia`) والربيع (`spring`) والصيف (`summer`) والخريف (`autumn`) والشتاء (`winter`). لكل منها مظهر فاتح ومظهر داكن.

ابدأ سمتك الخاصة من سمة جاهزة. تخبرك `check` بالألوان التي لا تُقرأ على خلفيتها؛ لا تستخدم السمة إذا أعادت خطأ.

</div>

```rust
use turevia::theme::{Color, Theme, output};

let mut shop = Theme::SPRING;
shop.id = "shop";
shop.light.accent = Color::hex("#1F6F43");
assert_eq!(shop.check(), Ok(()));

let css = output::css(&[shop, Theme::TUREVIA]);
assert!(css.contains("--tv-accent:light-dark(#1F6F43,"));
```

<div dir="rtl">

في الويب أضف النص الذي تعيده `css` إلى أنماط الصفحة. تُستخدم أول سمة تكتبها عندما لا يوجد اختيار. يُحفظ اختيار المستخدم في وسم `html`:

</div>

```html
<html lang="tr" dir="ltr" data-theme="shop" data-look="dark">
```

<div dir="rtl">

قيمة `data-look` هي `system` أو `light` أو `dark`. إذا لم تُكتب يُستخدم اختيار النظام. في أنماطك استخدم الألوان بأسماء وظائفها: `var(--tv-surface)` و`var(--tv-text)` و`var(--tv-accent)`.

## الأيقونات

</div>

```rust
use turevia::theme::Icon;

assert_eq!(Icon::Save.id(), "save");
assert!(Icon::Save.svg().starts_with("<svg"));
```

<div dir="rtl">

تأخذ الأيقونة لون النص المحيط بها. تعرض `Icon::ALL` كل الأيقونات. إذا أعادت `turns` القيمة true فاعكس الأيقونة أفقيًا في اللغات التي تُكتب من اليمين إلى اليسار.

## الخط

</div>

```rust
use turevia::fonts;

assert_eq!(fonts::FAMILY, "Vazirmatn");
assert!(fonts::LICENSE.contains("SIL OPEN FONT LICENSE"));
```

<div dir="rtl">

يحتوي Vazirmatn على الأحرف اللاتينية والعربية معًا. استخدم `WEB_REGULAR` و`WEB_SEMIBOLD` للويب، و`REGULAR` و`SEMIBOLD` لسطح المكتب والهاتف. التطبيق الذي يوزّع الخط يوزّع معه نص `LICENSE`.

</div>
