# Uygulamayı sınamak

`turevia-testing`, sınama yazmayı kolaylaştıran araçları verir: uydurma veri, geçici veritabanı, elle ilerletilen saat, sahte ileti kutusu ve bellekte açılan masaüstü ekranı. Uygulamaya girmez; yalnız sınamada kullanılır.

```toml
[dev-dependencies]
turevia-testing = { git = "https://github.com/atifdag/turevia", features = ["database", "desktop"] }
```

## Uydurma veri ve geçici veritabanı

```rust
use turevia_db::{Column, Id, Result, Schema, Table};
use turevia_locale::{Currency, Locale};
use turevia_testing::{Samples, TestDatabase};

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 120).searched();
const PHONE: Column<String> = Column::text("phone", 20);
const LIMIT: Column<i64> = Column::decimal("credit_limit", 2);
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &PHONE, &LIMIT]);

#[tokio::main]
async fn main() -> Result<()> {
    // Her sınama kendi boş veritabanını açar; sınamalar birbirini etkilemez.
    let db = TestDatabase::memory(&Schema::new("shop", &[&CUSTOMERS])).await;
    // Aynı başlangıç değeri hep aynı veriyi verir.
    let mut samples = Samples::new(7, Locale::TURKISH);
    let rows: Vec<_> = (0..200)
        .map(|_| {
            let person = samples.person();
            let limit = samples.money(100_000, 5_000_000, Currency::LIRA);
            CUSTOMERS
                .insert()
                .set(&ID, Id::new())
                .set(&NAME, person.name)
                .set(&PHONE, person.phone)
                .set(&LIMIT, limit.value)
        })
        .collect();
    db.insert_all(&rows).await?;
    assert_eq!(db.count(&CUSTOMERS.select()).await?, 200);
    Ok(())
}
```

- `Samples` kişi, kuruluş, adres, telefon, IBAN, T.C. kimlik numarası, vergi numarası, plaka, tutar, tarih, ürün ve not üretir. Değerler üç dildedir ve formun kurallarından geçer.
- Numaralar uydurmadır ama denetim haneleri doğrudur; biri rastlantıyla gerçek bir numaraya denk gelebilir. Üretilen telefona ileti göndermeyin.
- Aynı veriyi uygulamanın tanıtımında da kullanabilirsiniz.
- `postgres` ve `sqlserver` özellikleriyle `TestDatabase::server`, verdiğiniz sunucuda boş bir veritabanı açar ve sınama bitince siler. Müşterinin veritabanının adresini vermeyin; yalnız sınama için ayrılmış sunucuyu kullanın.

## Saat ve iletiler

Süresi dolan kod, kapanan oturum ve zamanlı iş beklemeden sınanır:

```rust
use std::time::Duration;
use turevia_db::{Clock, Stamp};
use turevia_testing::{Outbox, clock};

// Kod saati dışarıdan alır; uygulamada `Clock::system()` verilir.
fn is_valid(clock: &Clock, sent: Stamp) -> bool {
    clock.now() < sent.after(Duration::from_secs(5 * 60))
}

fn main() {
    let (clock, outbox) = (clock(), Outbox::new());
    let sent = clock.now();
    outbox.sms("+905000000000", "Giriş kodunuz: 482913");

    // Kod, sahte kutudaki iletiden okunur.
    let message = outbox.last("+905000000000").expect("ileti gönderilmiş olmalı");
    assert_eq!(message.code(), Some("482913"));

    // Beklemeden zaman geçer.
    clock.advance(Duration::from_secs(4 * 60));
    assert!(is_valid(&clock, sent));
    clock.advance(Duration::from_secs(60));
    assert!(!is_valid(&clock, sent));
}
```

## Masaüstü ekranı

Ekran bellekte açılır; pencere görünmez, ekran kartı gerekmez:

```rust
use iced::Element;
use turevia::desktop::{Button, Ui};
use turevia_testing::desktop::{App, Role};

#[derive(Default)]
struct Cart {
    count: u32,
}

#[derive(Clone)]
struct Add;

fn view<'a>(ui: &Ui, cart: &'a Cart) -> Element<'a, Add> {
    Button::new(ui, format!("Ekle ({})", cart.count)).on_press(Add).into()
}

fn main() {
    let mut app = App::new((400.0, 200.0), Cart::default(), view, |cart, Add| cart.count += 1);
    // Düğme, ekran okuyucunun okuduğu adla bulunur ve fareyle tıklanır.
    app.press_on(Role::Button, "Ekle (0)");
    assert_eq!(app.shown.count, 1);
    assert!(app.has(Role::Button, "Ekle (1)"));
    // Ekranda adsız düğme veya kutu kalmamıştır.
    assert!(app.unnamed().is_empty());
}
```

- `write` yazı yazar, `key` bir tuşa basar, `tab` sonraki öğeye geçer, `go` adı verilen öğeye Tab ile gider.
- `node` öğenin kendisini verir; seçili olup olmadığına ve değerine ondan bakılır.
- `app.locale` ile dili değiştirip sağdan sola düzeni de sınayın.

## Web ve telefon

Web'de Turevia'nın parçaları doğru türü ve adı taşır; sayfayı [Playwright](https://playwright.dev) ile, kullanıcının gördüğü adlarla sınayın:

```js
import { expect, test } from "playwright/test";

test("kayıt eklenir", async ({ page }) => {
  await page.goto("/");
  await page.getByLabel("E-posta").fill("a@example.com");
  await page.getByRole("button", { name: "Kaydet" }).click();
  // Bildirim ekran okuyucuya da söylenir.
  await expect(page.getByRole("status")).toContainText("Kaydedildi");
});
```

Sayfa tuşlara hazır olmadan basılan düğme çalışmaz; sunucuda hazırlanan sayfada uygulamanın açıldığını gösteren bir işareti bekleyin. Android'de Compose'un `onNodeWithText` ve `onNodeWithContentDescription`, iPhone'da XCTest'in `buttons["Kaydet"]` aramaları aynı adları kullanır.
