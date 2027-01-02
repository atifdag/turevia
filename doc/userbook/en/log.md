# Keeping a log

The log is the technical record of what the app does while running and where it gets stuck. The code writes with the common `tracing` library; `turevia-log` adds the number of the request, the user, the organization and the module to the lines, masks secret values and writes the lines to the places you choose.

For now the packages are taken from the repository instead of crates.io, and all of them must come from the same place:

```toml
[dependencies]
tracing = "0.1"
turevia-config = { git = "https://github.com/atifdag/turevia" }
turevia-log = { git = "https://github.com/atifdag/turevia" }
```

## Setting it up

```rust
use tracing::{info, warn};
use turevia_config::{Reader, Setting};
use turevia_log::{Format, Levels, Request, RollingFile, Screen, Setup};

// The level of detail comes from the startup settings: `info, shop::orders=debug`.
const LEVELS: Setting<Levels> = Setting::new("log.levels", "The detail of the log.").default("info");

fn main() {
    let config = Reader::new(&[&LEVELS]).environment("SHOP").read().expect("the settings are right");
    let folder = std::env::temp_dir().join("shop-log");
    // `log` is kept until the app closes; when it is dropped the waiting lines are written.
    let log = Setup::new(config.get(&LEVELS).clone())
        .to(Screen::new(Format::Plain))
        // A new file is opened every day and at 10 MB; the last 14 files stay.
        .to(RollingFile::new(folder, "shop").format(Format::Json))
        // The app's own secret field; known names are masked already.
        .hide(["blood_type"])
        .start()
        .expect("the log is set up once");

    save_order("42");

    // The level changes without stopping the app.
    let levels = log.levels().module("shop::orders", tracing::level_filters::LevelFilter::DEBUG);
    log.set_levels(levels);
}

fn save_order(user: &str) {
    // Each request gets a number; all the lines inside carry it by themselves.
    let request = Request::new();
    request.span().in_scope(|| {
        // The number of the person's record is written, not their name.
        request.user(user);
        request.module("orders");
        info!(order = 7, "order saved");
        // *** is written in place of the password.
        warn!(password = "a1b2", "weak password");
    });
}
```

The line looks like this on the screen:

```text
2027-01-02T10:28:47.773Z INFO  shop request=7K3M9QX2V0AB user=42 module=orders: order saved order=7
```

- Log messages are not shown to the user; they are short and in one language.
- In work that waits (`async`), `.instrument(request.span().clone())` carries the details of the request.
- Go on with the number that comes from the server in front with `Request::from`. A number that is not written properly is replaced by a new one.
- `current_request` gives the number of the running request; put it into the error response. When the user tells you the number, you find all its lines.

## Secret values

The values of known names such as password, key, card number, IBAN and identity number are not written. The name is recognized whether it is written `apiKey`, `api-key` or `API_KEY`; `token=…` inside a text and a password in an address are masked too. Add your own names with `hide`. Do not give a secret value under an unknown name or inside a plain sentence; no tool can recognize that.

## Where to write

| Place | When |
| --- | --- |
| `Screen` | If the environment that runs the app collects the output |
| `RollingFile` | If the app runs on a single computer |
| `Collector` | If the logs of several servers are searched in one place |
| `Database` | If the log will be searched on a screen of the app itself |
| Your own `Place` | If it is written somewhere else |

Several places can be used together. `Collector` sends with OpenTelemetry, the common form of monitoring services; for a collector in the same network turn on the `http` feature and use `Collector::http`, and for a service that needs an encrypted connection give your own way of sending to `Collector::new`. The lines wait while the service is closed.

## Searching in the database

When the `database` feature is on the lines are written to the [database](database.md) too:

```rust
use std::time::Duration;
use turevia_config::Setting;
use turevia_db::{Db, Result};
use turevia_log::{Database, Levels, Line, Log, LogSearch, Setup, schema};

// Lines whose time is up are deleted by themselves.
const KEEP: Setting<Duration> = Setting::new("log.keep", "How long the log is kept.").default("30d");

// It is called in the update command of the administrator, together with the tables of the app.
async fn update_tables(db: &Db) {
    schema().upgrade(db).await.expect("the table of the log is made");
}

fn start(db: &Db, keep: Duration) -> Log {
    Setup::new(Levels::default()).to(Database::new(db, keep)).start().expect("the log is set up once")
}

// All lines are found with the error code the user tells.
async fn find(db: &Db, code: &str) -> Result<Vec<Line>> {
    LogSearch::new().request(code).read(db, 1, 50).await
}
```

`LogSearch` searches by level, request number, user, organization, part of the app, time and the text of the message. The newest line comes first. The writing uses a connection of its own and does not use up those of the app. The number of a user can count as personal information; choose how long to keep the log accordingly.
