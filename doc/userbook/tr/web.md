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
use turevia::locale::Locale;
use turevia::theme::{ButtonKind, Icon, Look, Theme};
use turevia::web::{Button, Card, ThemeRoot, style};

#[component]
fn App() -> impl IntoView {
    let look = RwSignal::new(Look::System);
    let saving = RwSignal::new(false);
    view! {
        <style inner_html=fonts::css(&fonts::ALL, "/fonts") + &style(&Theme::ALL)></style>
        <ThemeRoot theme=Theme::TUREVIA look locale=Locale::TURKISH>
            <Card>
                <Button
                    label="Kaydet"
                    kind=ButtonKind::Primary
                    icon=Icon::Save
                    busy=saving
                    on_press=move || saving.set(true)
                />
                <Button label="Vazgeç" on_press=move || saving.set(false) />
            </Card>
        </ThemeRoot>
    }
}
```

Bütün parçalar `ThemeRoot` içinde durur; temayı, görünümü, dili ve yazı yönünü o belirler. Bunlar değişince sayfa yeniden yüklenmez.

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
use turevia::theme::{Icon, Look};
use turevia::web::{IconButton, Segments, Tooltip};

#[component]
fn Tools() -> impl IntoView {
    let look = RwSignal::new(Look::System);
    let options = vec![
        (Look::System, "Sistem".to_owned()),
        (Look::Light, "Açık".to_owned()),
        (Look::Dark, "Koyu".to_owned()),
    ];
    view! {
        <Segments
            name="look"
            label="Görünüm"
            options
            selected=look
            on_select=move |value| look.set(value)
        />
        <IconButton icon=Icon::Delete label="Sil" on_press=|| () />
        <Tooltip id="price-tip" text="Vergi dahildir">
            <a href="/price" aria-describedby="price-tip">"Fiyat"</a>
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
