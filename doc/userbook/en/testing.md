# Testing the app

`turevia-testing` gives tools that make writing tests easier: made-up data, a temporary database, a clock moved by hand, a fake mailbox and a desktop screen opened in memory. It does not go into the app; it is used only in tests.

```toml
[dev-dependencies]
turevia-testing = { git = "https://github.com/atifdag/turevia", features = ["database", "desktop"] }
```

## Made-up data and a temporary database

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
    // Each test opens its own empty database; tests do not affect each other.
    let db = TestDatabase::memory(&Schema::new("shop", &[&CUSTOMERS])).await;
    // The same starting value always gives the same data.
    let mut samples = Samples::new(7, Locale::ENGLISH);
    let rows: Vec<_> = (0..200)
        .map(|_| {
            let person = samples.person();
            let limit = samples.money(100_000, 5_000_000, Currency::DOLLAR);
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

- `Samples` makes people, organizations, addresses, phones, IBANs, Turkish identity and tax numbers, number plates, amounts, dates, products and notes. The values come in three languages and pass the rules of the form.
- The numbers are made up but their check digits are right, so one can match a real number by chance. Do not send messages to the phones it makes.
- You can use the same data to show the app to others.
- With the `postgres` and `sqlserver` features `TestDatabase::server` makes an empty database on the server you give and deletes it when the test ends. Do not give the address of a customer's database; use only a server kept for tests.

## The clock and messages

A code whose time runs out, a session that closes and a timed job are tested without waiting:

```rust
use std::time::Duration;
use turevia_db::{Clock, Stamp};
use turevia_testing::{Outbox, clock};

// The code takes the clock from outside; in the app `Clock::system()` is given.
fn is_valid(clock: &Clock, sent: Stamp) -> bool {
    clock.now() < sent.after(Duration::from_secs(5 * 60))
}

fn main() {
    let (clock, outbox) = (clock(), Outbox::new());
    let sent = clock.now();
    outbox.sms("+905000000000", "Your sign in code: 482913");

    // The code is read from the message in the fake box.
    let message = outbox.last("+905000000000").expect("the message must have been sent");
    assert_eq!(message.code(), Some("482913"));

    // Time passes without waiting.
    clock.advance(Duration::from_secs(4 * 60));
    assert!(is_valid(&clock, sent));
    clock.advance(Duration::from_secs(60));
    assert!(!is_valid(&clock, sent));
}
```

## A desktop screen

The screen opens in memory; no window is seen and no graphics card is needed:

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
    Button::new(ui, format!("Add ({})", cart.count)).on_press(Add).into()
}

fn main() {
    let mut app = App::new((400.0, 200.0), Cart::default(), view, |cart, Add| cart.count += 1);
    // The button is found by the name a screen reader reads and clicked with the mouse.
    app.press_on(Role::Button, "Add (0)");
    assert_eq!(app.shown.count, 1);
    assert!(app.has(Role::Button, "Add (1)"));
    // No button or box without a name is left on the screen.
    assert!(app.unnamed().is_empty());
}
```

- `write` types text, `key` presses a key, `tab` moves to the next item, `go` goes to the item with the given name with Tab.
- `node` gives the item itself; whether it is selected and its value are looked at there.
- Change the language with `app.locale` and test the right-to-left layout too.

## Web and phones

On the web the parts of Turevia carry the right role and name; test the page with [Playwright](https://playwright.dev), using the names the user sees:

```js
import { expect, test } from "playwright/test";

test("a record is added", async ({ page }) => {
  await page.goto("/");
  await page.getByLabel("Email").fill("a@example.com");
  await page.getByRole("button", { name: "Save" }).click();
  // The notice is told to a screen reader too.
  await expect(page.getByRole("status")).toContainText("Saved");
});
```

A button pressed before the page is ready for keys does nothing; on a page prepared on the server, wait for a sign that shows the app has started. On Android the searches `onNodeWithText` and `onNodeWithContentDescription` of Compose, and on iPhone `buttons["Save"]` of XCTest, use the same names.
