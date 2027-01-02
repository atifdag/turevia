# Settings

`turevia-settings` keeps the rules that change while the app runs, such as the due days of an invoice, a reminder message or the currency. The name, type, default and limit of each setting are written once in the code. The same definition is used for reading the value, changing it and showing its form on the screen.

Values read while the app starts, such as the address of a server, are another subject; they are explained on the page [Startup settings](config.md).

```toml
[dependencies]
turevia-audit = { git = "https://github.com/atifdag/turevia" }
turevia-settings = { git = "https://github.com/atifdag/turevia", features = ["database"] }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
```

## Defining and reading a setting

```rust
use turevia_audit::{Trail, Who};
use turevia_settings::{AnySetting, Changes, Setting, Settings};

// Each module tells its own settings. The name is lasting; do not change it after publishing.
const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);
const CURRENCY: Setting<String> = Setting::choice("invoice.currency", &["TRY", "EUR"], "TRY");
const INVOICE: &[&dyn AnySetting] = &[&DUE_DAYS, &CURRENCY];

const REMIND: Setting<bool> = Setting::flag("mail.remind", true);
const MAIL: &[&dyn AnySetting] = &[&REMIND];

// A setting that is not in the list cannot be read or written.
fn settings() -> Settings {
    Settings::new(INVOICE).and(MAIL)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    // Every change is recorded, so the tables of the record of changes are made too.
    turevia_audit::schema().upgrade(&db).await?;
    turevia_settings::schema().upgrade(&db).await?;

    // If no value was given the default in the code comes.
    let now = settings().system(&db).await?;
    assert_eq!(now.get(&DUE_DAYS), 30);

    let changes = Changes::new().set(&DUE_DAYS, 45).set(&REMIND, false);
    settings().change_system(&db, &Trail::new(), &Who::user("user-1"), &changes).await?;
    assert_eq!(settings().system(&db).await?.get(&DUE_DAYS), 45);
    Ok(())
}
```

- A setting is on or off (`flag`), a whole number (`number`), a number with decimals (`decimal`), text (`text`) or an option (`choice`).
- A value outside the limit is not written. If several settings change together and one cannot be written, none is; the name of the setting is in the error.
- Do not keep secret values such as a password or the key of a service here; the values are readable in the database and in the record of changes.
- The values can be read once at the start of a request and used throughout the work; a value that was read does not change later.

## The value of a tenant and the limit of the system

The value comes first from the tenant, otherwise from the system, otherwise from the default in the code. Tenants are explained on the page [Keeping tenants apart](tenants.md).

```rust
use turevia_audit::{Trail, Who};
use turevia_db::{Db, Result, TenantDb};
use turevia_settings::{Changes, Setting, Settings};

const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);

async fn limits(db: &Db, tenant: &TenantDb, settings: &Settings, trail: &Trail) -> Result<()> {
    // The system administrator: its own value is 45, tenants choose between 10 and 60.
    let system = Changes::new().set(&DUE_DAYS, 45).limit(&DUE_DAYS, 10, 60);
    settings.change_system(db, trail, &Who::user("admin-1"), &system).await?;

    // The administrator of the tenant gives its own value.
    let own = Changes::new().set(&DUE_DAYS, 20);
    settings.change_tenant(db, tenant, trail, &Who::user("user-7"), &own).await?;
    assert_eq!(settings.tenant(db, tenant).await?.get(&DUE_DAYS), 20);

    // When it lets go of its own value it goes back to the value of the system.
    let back = Changes::new().reset(&DUE_DAYS);
    settings.change_tenant(db, tenant, trail, &Who::user("user-7"), &back).await?;
    assert_eq!(settings.tenant(db, tenant).await?.get(&DUE_DAYS), 45);
    Ok(())
}
```

| What the system does | Effect on the tenant |
| --- | --- |
| `limit` | Chooses the number only in the given range |
| `only` | Chooses only one of the given options |
| `fix` | Cannot change the setting; the value of the system is used |
| `free` | The limit goes away, the one in the code stays |

- When the system narrows a limit, an old value left outside is not used; the tenant works with the value of the system. If the limit widens the old value comes back.
- Mark a setting that a tenant should never see with `system` in its definition.
- `now.source(&DUE_DAYS)` tells where the value comes from; use it to write “value of the system” on the screen.
- Make the tables of the tenants with `turevia_settings::tenant_schema()` and `turevia_audit::tenant_schema()` in the `tenants.upgrade` call.

## The settings form

The form comes from the definitions by itself: the type, the limit and the present value of a field are known, and a closed setting is not in the form. The screen builds the same form with the values that come from the server; the server runs the same rules again while saving.

```rust
use turevia_api::read_form;
use turevia_audit::{Trail, Who};
use turevia_axum::Fail;
use turevia_db::{Db, TenantDb};
use turevia_settings::Settings;

// The values that go to the screen.
async fn show(db: &Db, tenant: &TenantDb, settings: &Settings) -> Result<String, Fail> {
    Ok(settings.tenant(db, tenant).await?.write())
}

async fn save(
    db: &Db,
    tenant: &TenantDb,
    settings: &Settings,
    who: &Who,
    body: &str,
) -> Result<(), Fail> {
    let now = settings.tenant(db, tenant).await?;
    // The rules run again on the server; an error is seen below its field.
    let values = read_form(body, |locale| now.form(locale))?;
    // Only a setting that changed is written. One that did not change keeps following the value of the system.
    let changes = now.changes(&values);
    settings.change_tenant(db, tenant, &Trail::new(), who, &changes).await?;
    Ok(())
}
```

On the screen use the package without the `database` feature. An example for the web:

```rust
use leptos::prelude::*;
use turevia::web::{FormField, FormView, use_locale};
use turevia_settings::Settings;

// The app gives the titles; read them from your own set of texts.
fn title(name: &str) -> &'static str {
    match name {
        "invoice.due_days" => "Due days",
        "mail.remind" => "Reminder message",
        _ => "Other setting",
    }
}

// Sending is as in every other form.
#[component]
fn SettingsForm(settings: Settings, sent: String, on_save: Callback<()>) -> Option<impl IntoView> {
    let locale = use_locale();
    let form = settings.current(&sent)?.form(locale.get_untracked());
    let names: Vec<_> = form.fields().map(|field| field.name()).collect();
    let form = RwSignal::new(form);
    let fields = names.into_iter().map(|name| view! { <FormField name label=title(name) /> });
    Some(view! { <FormView id="settings" form on_submit=move |_| on_save.run(())>{fields.collect_view()}</FormView> })
}
```

- For a setting with options, `options` is given to the `FormField` part too. `current.options(&CURRENCY)` tells the short names that can be chosen.
- On the desktop and the phone the [form](form.md) parts are drawn with the same `Form` value as well.
