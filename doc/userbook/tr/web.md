# Web parçaları

Web parçaları Leptos ile yazılmıştır. Aynı parça tarayıcıda ve sunucuda çizilir.

```toml
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
turevia = { git = "https://github.com/atifdag/turevia", features = ["fonts", "web"] }
```

Sunucuda hazırlanan sayfa için `csr` yerine sunucuda `ssr`, tarayıcıda `hydrate` özelliğini açın. Yazı tipi dosyalarını, `fonts::css` içine yazdığınız adreste sunun.

```rust
use leptos::prelude::*;
use turevia::fonts;
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Look, Theme};
use turevia::web::{Button, Card, ThemeRoot, style, text};

#[component]
fn App() -> impl IntoView {
    let look = RwSignal::new(Look::System);
    let saving = RwSignal::new(false);
    view! {
        <style inner_html=fonts::css(&fonts::ALL, "/fonts") + &style(&Theme::ALL)></style>
        <ThemeRoot theme=Theme::TUREVIA look>
            <Card>
                <Button
                    label=text(|w: &Words| w.save)
                    kind=ButtonKind::Primary
                    icon=Icon::Save
                    busy=saving
                    on_press=move || saving.set(true)
                />
                <Button label=text(|w: &Words| w.cancel) on_press=move || saving.set(false) />
            </Card>
        </ThemeRoot>
    }
}
```

Bütün parçalar `ThemeRoot` içinde durur; temayı, görünümü, dili ve yazı yönünü o belirler. Bunlar değişince sayfa yeniden yüklenmez. `locale` yazmazsanız tarayıcının dili, o dil hazır değilse İngilizce kullanılır. Sayfayı sunucuda hazırlıyorsanız dili `Accept-Language` başlığından `Locale::choose` ile seçip `ThemeRoot` içine verin; tarayıcıda aynı dili `browser_locale()` verir.

`text`, yazıyı arayüzün dilinde verir; dil değişince yazı da değişir. `Words` hazır sözlerdir. Kendi yazılarınızı çeviri dosyasına koyun, etiketi koda tek dilde yazmayın.

## Düğmeler

| Tür | Kullanımı |
| --- | --- |
| `Primary` | Ekrandaki asıl iş. Bir ekranda bir tane olsun. |
| `Secondary` | İkinci iş; tür yazılmazsa bu kullanılır. |
| `Quiet` | “Vazgeç” ve “Ayrıntılar” gibi geri planda kalan iş. |
| `Danger` | Silme gibi geri dönüşü zor iş. |

- `busy` iş sürerken doğru olsun: düğme basışı yok sayar, dönen simge gösterir ve klavye odağını korur.
- `disabled` düğmeyi kapatır.
- `submit`, düğmeyi içinde bulunduğu formu gönderen düğme yapar.
- `tip`, ipucunda görünen ve ekran okuyucuda okunan ek açıklamadır.

## Seçenek, simgeli düğme ve ipucu

```rust
use leptos::prelude::*;
use turevia::messages::Words;
use turevia::theme::{Icon, Look};
use turevia::web::{IconButton, Segments, Tooltip, text, use_locale};

turevia::locale::texts! {
    pub struct ShopTexts { basket, price, tax, items }
    "en" = "texts/en.ftl",
    "tr" = "texts/tr.ftl",
    "ar" = "texts/ar.ftl",
}

#[component]
fn Tools() -> impl IntoView {
    let locale = use_locale();
    let look = RwSignal::new(Look::System);
    let options = Signal::derive(move || {
        let words = Words::of(&locale.get());
        let names = [words.system, words.light, words.dark].map(str::to_owned);
        Look::ALL.into_iter().zip(names).collect::<Vec<_>>()
    });
    view! {
        <Segments
            name="look"
            label=text(|w: &Words| w.look)
            options
            selected=look
            on_select=move |value| look.set(value)
        />
        <IconButton icon=Icon::Delete label=text(|w: &Words| w.delete) on_press=|| () />
        <Tooltip id="price-tip" text=text(|t: &ShopTexts| t.tax)>
            <a href="/price" aria-describedby="price-tip">{text(|t: &ShopTexts| t.price)}</a>
        </Tooltip>
    }
}
```

- `Segments` seçeneklerinden biri hep seçilidir. `name` sayfada tek olmalıdır. Ok tuşları seçimi değiştirir; sağdan sola dilde yönleri de değişir.
- `IconButton` içindeki `label` görünmez ama ekran okuyucuda okunur ve ipucunda çıkar.
- `Tooltip` kendi öğenize ipucu ekler. Öğe klavyeyle odaklanabilmelidir. Bilinmesi şart olan bilgiyi yalnız ipucuna yazmayın.

## Yerleşim

| Parça | Görevi |
| --- | --- |
| `Card` | İlgili içeriği opak bir zeminde toplar. |
| `Glass` | Sayfanın üstünde sabit duran çubuğun cam zeminidir. Saydamlık azaltılmışsa opak olur. |
| `ScrollArea` | Sığmayan içeriği kendi içinde kaydırır; `label` ekran okuyucuda okunur. |
| `Separator` | Bölümleri çizgiyle ayırır. |
| `IconView` | Tek başına simge çizer. Ekran okuyucuda okunmadığı için yanında yazı bulunsun. |
