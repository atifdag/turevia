# Görünüm

`theme` özelliği temaları, ölçüleri ve simgeleri; `fonts` özelliği yazı tipini verir.

## Temalar

Altı tema hazır gelir: Sade (`plain`), Turevia (`turevia`), Bahar (`spring`), Yaz (`summer`), Güz (`autumn`) ve Kış (`winter`). Her birinin açık ve koyu hâli vardır.

Sade, listede ilk sıradadır ve seçim yapılmamışsa kullanılır. İşletim sisteminin yazı tipiyle ve kullanıcının sistemde seçtiği vurgu rengiyle görünür; boyalı çubuğu, manzarası ve deseni yoktur. Vurgu rengini web'de tarayıcı verir. Masaüstünde `desktop::settings` işlevinin verdiği `accent` değerini `Theme::with_accent` içine yazın; okunmayan renk kendiliğinden koyulaştırılır veya açılır. Bunu seçili tema hangisi olursa olsun yapın; tema menüsü Sade'nin renk noktasını da bu renkle gösterir.

Hazır temalar yalnız varsayılandır: renkleri ve yazı tipini uygulamanız değiştirebilir. Kendi temanızı hazır bir temadan başlayarak yazın. `check`, zemininde okunmayan renkleri söyler; hata dönerse temayı kullanmayın.

Mevsim temalarının web sayfasında zemine küçük çizimler serpilir. `motifs` alanına kendi çizimlerinizin yollarını yazın; boş bırakırsanız zemin düz olur.

```rust
use turevia::theme::{Color, Theme, output};

// Hazır bir temadan başlayıp yalnız istediğinizi değiştirin.
let mut shop = Theme::SPRING;
// Temanın kısa adı; öteki temalarınkinden ayrı olmalıdır.
shop.id = "shop";
// Kullanacağınız yazı tipinin adı.
shop.font = Some("Shop Sans");
// Süs desenlerini kaldırır.
shop.motifs = &[];
// Açık görünümdeki vurgu rengi.
shop.light.accent = Color::hex("#1F6F43");
// Yazıların zemininden ayırt edildiğini denetler.
assert_eq!(shop.check(), Ok(()));

// Temaları sayfaya konacak stil metnine çevirir.
let css = output::css(&[shop, Theme::TUREVIA]);
assert!(css.contains("--tv-font:\"Shop Sans\";"));
assert!(css.contains("--tv-accent:light-dark(#1F6F43,"));
```

Web'de `css` işlevinin verdiği metni sayfanın stiline ekleyin. İlk yazdığınız tema, seçim yapılmamışsa kullanılır. Kullanıcının seçimi sayfanın `html` etiketinde durur:

```html
<html lang="tr" dir="ltr" data-theme="shop" data-look="dark">
```

`data-look` değeri `system`, `light` veya `dark` olur. Yazılmazsa sistemin seçimi kullanılır. Kendi stilinizde renkleri görev adıyla kullanın: `var(--tv-surface)`, `var(--tv-text)`, `var(--tv-accent)`.

Gezinme menüsünün altında temanın manzarası durur. `scene` alanına kendi SVG metninizi yazın; `None` verirseniz menünün zemini düz olur. Üst çubuğun renkleri ve çizimi `bar` alanındadır; boyalı çubuğun yazısı beyaz olduğundan koyu renkler seçin. `None` verirseniz çubuk sayfanın zeminiyle aynı renkte olur ve yazısı ana yazı rengini alır.

Menüsü olmayan web sayfasının zeminini fotoğraf da kaplayabilir. `output::picture` metnini `css` metninden sonra ekleyin; fotoğrafın üstündeki yazının okunması için gereken aydınlatma ve karartmayı temanın renklerinden hesaplar. Bahar'ın hazır fotoğrafı `SPRING_PICTURE` içindedir, onu verdiğiniz adreste sunun:

```rust
use turevia::theme::{SPRING_PICTURE, Theme, output};

// Temanın resmini, sunduğunuz adresten aldırır.
let css = output::picture(&Theme::SPRING, "/pictures/spring.webp");
assert!(css.contains("/pictures/spring.webp"));
// Resmin kendisi pakettedir; dosyaya yazıp sunabilirsiniz.
assert!(!SPRING_PICTURE.is_empty());
```

## Simgeler

```rust
use turevia::theme::Icon;

// Her simgenin değişmeyen kısa bir adı vardır.
assert_eq!(Icon::Save.id(), "save");
// Simgenin çizimi; parça kullanmadan da sayfaya konabilir.
assert!(Icon::Save.svg().starts_with("<svg"));
```

Simge, bulunduğu yazının rengini alır. `Icon::ALL` bütün simgeleri verir. `turns` doğru dönüyorsa simgeyi sağdan sola dilde yatay çevirin.

## Yazı tipi

```rust
use turevia::fonts;

// Yazı tiplerini `/fonts` adresinden yükleyen stil metni.
let css = fonts::css(&fonts::ALL, "/fonts");
assert!(css.contains("/fonts/TureviaSans-Regular.woff2"));

// Dosyanın adı ve içeriği; bu dosyayı aynı adreste sunun.
let (file, bytes) = fonts::TUREVIA_SANS.web[0];
assert_eq!(file, "TureviaSans-Regular.woff2");
// Yazı tipinin lisansı da pakettedir.
assert!(!bytes.is_empty() && !fonts::TUREVIA_SANS.license.is_empty());
```

Yazı tipini tema seçer: Turevia, Bahar ve Kış Turevia Sans, Yaz ve Güz Turevia Serif kullanır. İkisinde de Latin ve Arapça harfler bulunur.

Web'de `css` metnini sayfanın stiline ekleyin ve `web` dosyalarını verdiğiniz adreste sunun; tarayıcı yalnız seçili temanınkileri indirir. Masaüstünde ve telefonda `regular` ve `semibold` dosyalarını kullanın. Yazı tipini dağıtan uygulama `license` metnini de gösterir.

Kendi yazı tipinizi kullanmak için `font` alanına ailenin adını yazın ve dosyasını uygulamanızla birlikte verin: web'de `@font-face` ile tanıtın, masaüstünde ve telefonda uygulamaya ekleyin. Bu durumda `fonts` özelliğini açmanız gerekmez. `None` sistemin yazı tipini kullanır.
