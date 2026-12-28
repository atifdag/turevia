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
use turevia::web::{Button, Card, ThemeRoot, browser_locale, style};

struct Texts {
    save: &'static str,
    cancel: &'static str,
}

fn texts(locale: Locale) -> Texts {
    match locale.id {
        "tr" => Texts { save: "Kaydet", cancel: "Vazgeç" },
        "ar" => Texts { save: "حفظ", cancel: "إلغاء" },
        _ => Texts { save: "Save", cancel: "Cancel" },
    }
}

#[component]
fn App() -> impl IntoView {
    let locale = RwSignal::new(browser_locale());
    let look = RwSignal::new(Look::System);
    let saving = RwSignal::new(false);
    view! {
        <style inner_html=fonts::css(&fonts::ALL, "/fonts") + &style(&Theme::ALL)></style>
        <ThemeRoot theme=Theme::TUREVIA look locale>
            <Card>
                <Button
                    label=Signal::derive(move || texts(locale.get()).save.to_owned())
                    kind=ButtonKind::Primary
                    icon=Icon::Save
                    busy=saving
                    on_press=move || saving.set(true)
                />
                <Button
                    label=Signal::derive(move || texts(locale.get()).cancel.to_owned())
                    on_press=move || saving.set(false)
                />
            </Card>
        </ThemeRoot>
    }
}
```

Bütün parçalar `ThemeRoot` içinde durur; temayı, görünümü, dili ve yazı yönünü o belirler. Bunlar değişince sayfa yeniden yüklenmez. `locale` yazmazsanız tarayıcının dili, o dil hazır değilse İngilizce kullanılır. Sayfayı sunucuda hazırlıyorsanız dili `Accept-Language` başlığından `Locale::choose` ile seçip `ThemeRoot` içine verin; tarayıcıda aynı dili `browser_locale()` verir.

`Kaydet` gibi etiketleri uygulama verir, kütüphane çevirmez. Yazılarınızı örnekteki gibi seçili dilden alın; dil değişince etiketler de değişir.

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
use turevia::locale::Locale;
use turevia::theme::{Icon, Look};
use turevia::web::{IconButton, Segments, Tooltip};

struct Texts {
    look: &'static str,
    looks: [&'static str; 3],
    delete: &'static str,
    price: &'static str,
    tax: &'static str,
}

fn texts(locale: Locale) -> Texts {
    match locale.id {
        "tr" => Texts {
            look: "Görünüm",
            looks: ["Sistem", "Açık", "Koyu"],
            delete: "Sil",
            price: "Fiyat",
            tax: "Vergi dahildir",
        },
        "ar" => Texts {
            look: "المظهر",
            looks: ["النظام", "فاتح", "داكن"],
            delete: "حذف",
            price: "السعر",
            tax: "يشمل الضريبة",
        },
        _ => Texts {
            look: "Look",
            looks: ["System", "Light", "Dark"],
            delete: "Delete",
            price: "Price",
            tax: "Tax included",
        },
    }
}

#[component]
fn Tools(#[prop(into)] locale: Signal<Locale>) -> impl IntoView {
    let look = RwSignal::new(Look::System);
    let text = move |pick: fn(&Texts) -> &'static str| {
        Signal::derive(move || pick(&texts(locale.get())).to_owned())
    };
    let options = Signal::derive(move || {
        let names = texts(locale.get()).looks.map(str::to_owned);
        Look::ALL.into_iter().zip(names).collect::<Vec<_>>()
    });
    view! {
        <Segments
            name="look"
            label=text(|t| t.look)
            options
            selected=look
            on_select=move |value| look.set(value)
        />
        <IconButton icon=Icon::Delete label=text(|t| t.delete) on_press=|| () />
        <Tooltip id="price-tip" text=text(|t| t.tax)>
            <a href="/price" aria-describedby="price-tip">{text(|t| t.price)}</a>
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
