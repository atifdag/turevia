# Web parçaları

Web parçaları Leptos ile yazılmıştır. Aynı parça tarayıcıda ve sunucuda çizilir.

```toml
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
turevia = { git = "https://github.com/atifdag/turevia", features = ["fonts", "web"] }
```

Sunucuda hazırlanan sayfa için `csr` yerine sunucuda `ssr`, tarayıcıda `hydrate` özelliğini açın. Yazı tipi dosyalarını, `fonts::css` içine yazdığınız adreste sunun.

Sayfayı Trunk ile derliyorsanız `Trunk.toml` dosyasına şunu yazın. Yazılmazsa Safari programı iki kez indirir:

```toml
[build]
pattern_preload = ""
```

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
- İsteğe bağlı `icon`, seçeneğin yazısının önüne simge koyar: `icon=|folder| Icon::Folder`.
- `IconButton` içindeki `label` görünmez ama ekran okuyucuda okunur ve ipucunda çıkar.
- `Tooltip` kendi öğenize ipucu ekler. Öğe klavyeyle odaklanabilmelidir. Bilinmesi şart olan bilgiyi yalnız ipucuna yazmayın.

## Form

`FormView` bir [formu](form.md) sayfada gösterir. `FormField` alanın türüne uyan kutuyu çizer; etiketi, açıklamayı ve hatayı ona bağlar. Form, arayüzün dilini kendiliğinden alır.

```rust
use leptos::prelude::*;
use turevia::form::{Field, Form, Values, Widget};
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::theme::ButtonKind;
use turevia::web::{Actions, Button, FormField, FormView, text};

turevia::locale::texts! {
    pub struct JoinTexts { email, birthday, city, ankara, izmir }
    "en" = "texts/join/en.ftl",
    "tr" = "texts/join/tr.ftl",
    "ar" = "texts/join/ar.ftl",
}

#[component]
fn Join() -> impl IntoView {
    let form = RwSignal::new(Form::new(Locale::ENGLISH, [
        Field::email("email").required(),
        Field::date("birthday", Default::default()),
        Field::choice("city").required(),
    ]));
    let ankara = text(|t: &JoinTexts| t.ankara);
    let izmir = text(|t: &JoinTexts| t.izmir);
    let cities = Signal::derive(move || {
        vec![("ankara".to_owned(), ankara.get()), ("izmir".to_owned(), izmir.get())]
    });
    view! {
        <FormView id="join" form on_submit=move |values: Values| {
            let _email = values.text("email");
            form.update(|form| form.finish(true));
        }>
            <FormField name="email" label=text(|t: &JoinTexts| t.email) />
            <FormField name="birthday" label=text(|t: &JoinTexts| t.birthday) />
            <FormField
                name="city"
                label=text(|t: &JoinTexts| t.city)
                options=cities
                widget=Widget::Search
            />
            <Actions>
                <Button
                    label=text(|w: &Words| w.save)
                    kind=ButtonKind::Primary
                    submit=true
                    busy=Signal::derive(move || form.with(Form::is_sending))
                />
            </Actions>
        </FormView>
    }
}
```

- Gönderilince alanlar denetlenir. Hata varsa odak ilk hatalı alana gider, yoksa `on_submit` değerleri alır.
- Kayıt sürerken form kilitlidir. Bitince `finish` ile sonucu bildirin. Yazılanlar korunur; `finish(true)` onları kaydedilmiş sayar.
- Kendi hata kodlarınızın cümlesini `explain` ile verin.
- `help` kutunun altındaki açıklama, `unit` yanındaki birimdir. `autocomplete` tarayıcının dolduracağı bilgiyi söyler: `name`, `new-password`.
- Alanlar sayfanın genişliğine göre bir ile dört sütuna dizilir. Uzun metin, dosya ve çoklu seçim bütün satırı kaplar; bunu `wide` ile değiştirebilirsiniz. Düğmeleri `Actions` içine koyun, asıl işin düğmesini en sona yazın.
- Zorunlu olmayan alanın etiketinde “isteğe bağlı” kendiliğinden yazar.

Seçim alanlarının görünüşünü `widget` belirler:

| `widget` | Görünüşü |
| --- | --- |
| Yazılmazsa | Tek seçimde açılan liste, çoklu seçimde onay kutuları |
| `Radios` | Bütün seçenekleri görünen tek seçim |
| `Search` | Yazdıkça daralan liste; seçenek çoksa kullanın |
| `Transfer` | Çoklu seçimde iki liste arasında taşıma |
| `Switch` | Onay kutusu yerine açma kapama |

### Dosyalar ve adımlar

- `on_file`, listeye giren her dosyayı ve numarasını verir. Dosyayı siz gönderir, ilerlemeyi `Form::set_file` ile bildirirsiniz. `on_retry`, gönderilemeyen dosya yeniden denenince çağrılır.
- Adımlı formda her adımın alanlarını `FormStep` içine koyun, adımların adlarını `FormSteps` ile gösterin. `submit` düğmesi son adıma kadar sonraki adıma geçer. Geri dönmek için `Form::back` çağırın.
- `Details`, etiketleri ve değerleri okunur biçimde sıralar.

Kutuları form olmadan da kullanabilirsiniz: `TextBox`, `Checkbox`, `Radios`, `Checks`, `Select`, `SearchSelect`, `SearchChecks`, `Transfer`, `Calendar`, `TimeList`, `Range`, `ColorBox` ve `FilePicker`. Etiketi ve hatayı bağlamak için `FieldFrame` içine koyun.

## Geri bildirim

Biten işi bildirimle, sonucu ağır işi onay penceresiyle, süren sorunu uyarı şeridiyle gösterin.

```rust
use leptos::prelude::*;
use turevia::messages::Words;
use turevia::theme::Icon;
use turevia::web::{Button, Confirm, Notice, text, use_locale, use_notices};

turevia::locale::texts! {
    pub struct ShopTexts { basket, price, tax, items }
    "en" = "texts/en.ftl",
    "tr" = "texts/tr.ftl",
    "ar" = "texts/ar.ftl",
}

#[component]
fn EmptyBasket() -> impl IntoView {
    let locale = use_locale();
    let notices = use_notices();
    let asking = RwSignal::new(false);
    let empty = move || {
        asking.set(false);
        let undo = Words::of(&locale.get_untracked()).undo;
        let basket = ShopTexts::of(&locale.get_untracked()).basket;
        notices.show(Notice::success(basket).action(undo, || ()));
    };
    view! {
        <Button
            label=text(|w: &Words| w.delete)
            icon=Icon::Delete
            on_press=move || asking.set(true)
        />
        <Confirm
            open=asking
            title=text(|t: &ShopTexts| t.basket)
            text=text(|t: &ShopTexts| t.tax)
            action=text(|w: &Words| w.delete)
            on_confirm=empty
            on_close=move || asking.set(false)
        />
    }
}
```

- Bildirimin süresi, sırası ve yeri kendiliğinden ayarlanır. `Notice::error` ile gösterilen hata, kullanıcı kapatana kadar kalır.
- `Confirm` başlığında işi ve kaydı, `action` düğmesinde işin adını yazın. İş sürerken `busy` verin; pencere kapanmaz ve düğmeye yeniden basılamaz.
- `ConfirmDelete` geri getirilemeyen kaydı silmeden önce sorar. `asked` değerine kaydın kısa adını ve ekrandaki adını yazınca açılır; yazıları hazırdır.
- `Dialog` her içeriği öne açılan pencerede gösterir. Kullanıcı kapatmak isteyince `on_close` çağrılır; `open` değerini siz değiştirirsiniz.

| Parça | Ne zaman |
| --- | --- |
| `Alert` | Sorun sürüyor ve sayfayı etkiliyor. Çözüm düğmesini içine koyun. |
| `Progress` | Uzun iş. Yüzdesini bilmiyorsanız `value` vermeyin, çizgi hareket eder. |
| `Loading` | Kısa bekleme. 0,3 saniyeden kısa işte görünmez. |
| `Skeleton` | Liste ilk kez yükleniyor. |
| `EmptyState` | Gösterilecek kayıt yok. Yapılabilecek işin düğmesini içine koyun. |
| `Badge` | Kaydın durumu: “Ödendi”, “Taslak”. Etkin kayıtta `active` verin; rozet temanın ana rengiyle dolar. |
| `CountBadge` | Bir öğenin köşesindeki sayı veya nokta. `label` ile tam adını verin: “3 okunmamış ileti”. |

## Yerleşim

| Parça | Görevi |
| --- | --- |
| `Card` | İlgili içeriği opak bir zeminde toplar. |
| `Glass` | Sayfanın üstünde sabit duran çubuğun cam zeminidir. Saydamlık azaltılmışsa opak olur. |
| `ScrollArea` | Sığmayan içeriği kendi içinde kaydırır; `label` ekran okuyucuda okunur. |
| `Separator` | Bölümleri çizgiyle ayırır. |
| `IconView` | Tek başına simge çizer. Ekran okuyucuda okunmadığı için yanında yazı bulunsun. |

## Uygulamanızı sınamak

Parçaların rolü ve görünen adı ekran okuyucuya da testlere de aynı biçimde sunulur. Tarayıcı testinde öğeyi CSS sınıfıyla değil, rolü ve adıyla bulun; sınıflar sürümler arasında değişebilir. Playwright ile:

```js
import { expect, test } from "@playwright/test";

test.use({ locale: "en-US" });

test("an empty form is not sent", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Save" }).click();
  const email = page.getByRole("textbox", { name: "Email" });
  await expect(email).toBeFocused();
  await expect(email).toHaveAttribute("aria-invalid", "true");
});
```

- Arayüz tarayıcının dilinde açılır. Testte dili `locale` ile seçin ve adları o dilde yazın.
- Alanın kutusu `<form kimliği>-<alan adı>` kimliğini taşır: `join` formunda `#join-email`.
