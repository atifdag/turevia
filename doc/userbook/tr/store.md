# Tercihler ve taslaklar

Kullanıcının dili, teması, tablo ve panel düzenleri ile yarım kalan formu sonraki açılışta geri gelir. Kayıtlar kısa adlarıyla bir saklama yerinde durur. Hangi kaydın tutulacağına siz karar verirsiniz; adını vermediğiniz düzen ve form saklanmaz.

## Nerede saklanır

| Ortam | Hazır saklama yeri |
| --- | --- |
| Web | Tarayıcının kalıcı alanı (`BrowserStore`) |
| Masaüstü | Kullanıcının ayar klasöründe, kayıt başına bir dosya (`FileStore`) |
| Android | Uygulamanın ayar deposu (`TureviaPhoneStore`) |
| iPhone | Uygulamanın ayar deposu (`TureviaPhoneStore`) |

Yazı saklanamazsa uygulama durmaz; seçim o açılışta geçerli kalır, sonrakinde varsayılan gelir. Artık sunmadığınız bir dil veya tema kayıtta kalmışsa yok sayılır.

## Web

```rust
use leptos::prelude::*;
use turevia::form::{Field, Form, Values};
use turevia::locale::Locale;
use turevia::theme::{ButtonKind, Theme};
use turevia::web::{
    Actions, Button, FormField, FormView, LookMenu, ThemeRoot, browser_locale, use_preferences,
};

#[component]
fn App() -> impl IntoView {
    // Saklanan seçimle başlar; kullanıcı değiştirince kendiliğinden saklanır.
    let chosen = use_preferences([Theme::PLAIN, Theme::SPRING]);
    let form = RwSignal::new(Form::new(Locale::TURKISH, [Field::text("name").required()]));
    // Kayıt başarılıysa taslak kendiliğinden silinir.
    let save = move |_: Values| form.update(|form| form.finish(true));
    // Temanın adları; kullanıcının göreceği sözler.
    let themes = vec![
        (Theme::PLAIN, "Sade".to_owned()),
        (Theme::SPRING, "Bahar".to_owned()),
    ];
    view! {
        <ThemeRoot
            theme=Signal::derive(move || chosen.get().theme)
            look=Signal::derive(move || chosen.get().look)
            // Dil seçilmediyse tarayıcının dili kullanılır.
            locale=Signal::derive(move || chosen.get().locale_or(browser_locale()))
        >
            // Menüden seçilen görünüm hem ekrana hem saklama yerine gider.
            <LookMenu
                look=Signal::derive(move || chosen.get().look)
                on_look=move |look| chosen.update(|now| now.look = look)
                themes
                theme=Signal::derive(move || chosen.get().theme)
                on_theme=move |theme| chosen.update(|now| now.theme = theme)
            />
            // `draft` formun saklanacağı addır; yarım kalan form sonraki açılışta sorulur.
            <FormView id="order" form draft="order" on_submit=save>
                <FormField name="name" label="Ad" />
                <Actions>
                    <Button label="Kaydet" kind=ButtonKind::Primary submit=true />
                </Actions>
            </FormView>
        </ThemeRoot>
    }
}
```

- Tablo, pano, menü ve panel için `remember` özelliğine kısa bir ad verin: `<TableView remember="customers" … />`.
- Sayfayı sunucu çiziyorsa sayfa önce varsayılan görünümle gelir, saklanan seçim sayfa hazır olunca uygulanır.

## Masaüstü

```rust
use iced::Task;
use turevia::data::Table;
use turevia::desktop::{FileStore, FormEvent};
use turevia::form::Form;
use turevia::shell::{Preferences, Store};
use turevia::theme::Theme;

struct App {
    store: FileStore,
    chosen: Preferences,
    table: Table,
    form: Form,
}

impl App {
    fn open(mut table: Table, mut form: Form) -> Self {
        // Kullanıcının ayar klasöründe `my-app` adlı klasör açılır. Bu adı sonradan değiştirmeyin.
        let store = FileStore::new("my-app");
        // Saklanan tablo düzeni geri yüklenir; kayıt yoksa tablo olduğu gibi kalır.
        if let Some(layout) = store.read("customers") {
            table.set_layout(&layout);
        }
        // Kalan taslak forma sunulur. Kullanıcı karar vermeden alanlara yazılmaz.
        form.offer_draft(store.read_draft("order").as_deref());
        // Saklanan dil, tema ve görünüm; kullanıcı değiştirince `write` ile yazın.
        let chosen = Preferences::read(&store, &Theme::ALL);
        Self { store, chosen, table, form }
    }

    // Her olaydan sonra çağrılır; değişmeyen kayıt yeniden yazılmaz.
    fn keep(&self) {
        self.chosen.write(&self.store);
        self.store.write("customers", Some(&self.table.layout()));
        // Kaydedilen formun taslağı boş gelir ve kayıt silinir.
        self.store.write_draft("order", self.form.draft().as_deref());
    }

    fn on_form(&mut self, event: FormEvent) -> Task<FormEvent> {
        let (_answer, task) = event.apply(&mut self.form);
        self.keep();
        task
    }
}
```

- Kalan taslağı bildiren şeridi ekrana `FormView::draft` koyar; düğmeleri `FormEvent` ile gelir.
- `Board` ve `Panel` için de aynı `layout` ve `set_layout` çağrıları vardır.

## Android

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaFields
import io.github.atifdag.turevia.TureviaField
import io.github.atifdag.turevia.TureviaFormView
import io.github.atifdag.turevia.TureviaTableView
import io.github.atifdag.turevia.rememberTureviaForm
import io.github.atifdag.turevia.rememberTureviaPreferences
import io.github.atifdag.turevia.rememberTureviaTable

@Composable
fun Shop(texts: ShopTexts) {
    // Saklanan dil, tema ve görünümle başlar; değişince kendiliğinden saklanır.
    val chosen = rememberTureviaPreferences()
    Turevia(chosen) {
        // İlk değer sütunların ve sayfa boyunun saklanacağı addır.
        val table = rememberTureviaTable("basket", ::basketTable)
        TureviaTableView(texts.basket, table)
        // Yarım kalan form `join` adıyla saklanır ve sonraki açılışta sorulur.
        val form = rememberTureviaForm("join", ::joinForm)
        TureviaFormView(form, onSave = { form.finish(true) }) {
            TureviaFields { TureviaField("email", texts.email) }
        }
    }
}
```

- Ayar menüsünde `chosen.theme = …` yazmanız yeter; ekran değişir ve seçim saklanır. `chosen.language = null` telefonun diline döner.
- Android, ayar deposunu kullanıcının bulut yedeğine alabilir. Taslaklar yedeğe girmesin istiyorsanız `turevia.xml` dosyasını uygulamanızın yedek kurallarında dışarıda bırakın.

## iPhone

```swift
import SwiftUI
import Turevia

struct Shop: View {
    // Saklanan dil, tema ve görünümle başlar; değişince kendiliğinden saklanır.
    @State private var chosen = TureviaPreferences()
    // İlk değer sütunların ve sayfa boyunun saklanacağı addır.
    @State private var table = TureviaTable(name: "basket") { basketTable(language: $0) }
    // Yarım kalan form `join` adıyla saklanır ve sonraki açılışta sorulur.
    @State private var form = TureviaForm(draft: "join") { joinForm(language: $0) }
    let texts: ShopTexts

    var body: some View {
        TureviaRoot(chosen) {
            TureviaTableView(texts.basket, table: table)
            TureviaFormView(form, onSave: { form.finish(true) }) {
                TureviaField("email", label: texts.email)
            }
        }
    }
}
```

- Ayar menüsünde `chosen.theme = …` yazmanız yeter; ekran değişir ve seçim saklanır. `chosen.language = nil` telefonun diline döner.

## Taslakta ne bulunur

- Yalnız kullanıcının değiştirdiği alanlar ve bulunduğu adım yazılır.
- Parola, tek kullanımlık kod, kart numarası ve dosyalar hiçbir zaman yazılmaz. Başka bir alanı da dışarıda bırakmak için `Field::private` kullanın; kimlik numarası, maaş ve sağlık bilgisi için bunu öneririz.
- Kalan taslak varsa form “Yarım kalan bir kaydınız var.” der; kullanıcı **Sürdür** veya **Boş başla** düğmesine basar. Karar vermeden yazdıkları eski taslağın üstüne geçmez.
- Form kaydedilince taslak silinir. Kayıt başarısız olursa taslak kalır.
- Bir kaydı düzenleyen formda adı kayda göre verin: `customer-42`. Yoksa bir müşterinin taslağı ötekinde sorulur.
- Kullanıcı oturumu kapatınca bütün taslakları silin; aynı cihazı başkası kullanabilir. Bunu `remove_drafts`, telefonlarda `removeDrafts` yapar.

## Kendi saklama yeriniz

Tercihleri kullanıcının hesabına yazmak isterseniz kendi yerinizi verin. Çağrılar beklemeden döner; sunucudaki kayıtları program açılırken alıp elinizde tutun, değişikliği arkada gönderin.

```rust
use std::collections::BTreeMap;
use std::sync::Mutex;

use turevia::shell::Store;

struct AccountStore {
    // Sunucudan alınan kayıtlar.
    records: Mutex<BTreeMap<String, String>>,
}

impl Store for AccountStore {
    fn read(&self, name: &str) -> Option<String> {
        self.records.lock().ok()?.get(name).cloned()
    }

    fn write(&self, name: &str, text: Option<&str>) {
        // Önce eldeki kayıt değişir; ekran sunucuyu beklemez.
        let Ok(mut records) = self.records.lock() else { return };
        match text {
            Some(text) => records.insert(name.to_owned(), text.to_owned()),
            None => records.remove(name),
        };
        // Değişiklik burada arkada sunucuya gönderilir.
    }

    fn names(&self) -> Vec<String> {
        let records = self.records.lock();
        records.map_or_else(|_| Vec::new(), |records| records.keys().cloned().collect())
    }
}
```

Web'de bu yeri en dıştaki bileşende `provide_store` ile verin. Android'de `rememberTureviaPreferences(store = …)`, iPhone'da `TureviaPreferences(store: …)` alır; orada `TureviaStore` türünü yazarsınız.
