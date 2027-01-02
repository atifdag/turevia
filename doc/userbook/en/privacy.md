# Encrypted fields and personal data

Values such as an identity number or health information can stand encrypted in the database. All the data of a person is exported and erased over the columns you mark as personal. This page explains encrypted fields, the key, secret settings, personal data and consent.

These parts give you tools; you decide by the law how long which data is kept and what the consent text says. The encryption has not had an independent review yet.

```toml
[dependencies]
turevia-audit = { git = "https://github.com/atifdag/turevia", features = ["database"] }
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-privacy = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
turevia-validation = { git = "https://github.com/atifdag/turevia" }
```

## Encrypted fields

```rust
use turevia_db::{Column, Id, Keyring, Schema, Table};
use turevia_validation::Kind;

const ID: Column<Id> = Column::new("id").person();
const NAME: Column<String> = Column::text("name", 120).personal();
// Stands encrypted; it is searched by exact match and the same one cannot be written twice.
const IDENTITY: Column<Option<String>> =
    Column::text("identity", 11).personal().sealed().matched().unique();
// Stands encrypted; it is only read together with its record.
const ALLERGY: Column<Option<String>> = Column::text("allergy", 200).personal().sealed();
const PATIENTS: Table = Table::new("patients", &[&ID, &NAME, &IDENTITY, &ALLERGY]);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // In the example the key is in memory; a real app reads it from a file or the environment.
    let keys = Keyring::read(&Keyring::fresh()?)?;
    let db = turevia_sqlite::memory().with_keys(keys);
    Schema::new("clinic", &[&PATIENTS]).upgrade(&db).await?;

    let add = PATIENTS.insert().set(&ID, Id::new()).set(&NAME, "Ada");
    db.run(&add.set(&IDENTITY, "10000000146".to_owned())).await?;

    // The value is encrypted while it is written and opened while it is read; the query is the usual one.
    let found = db.one(&PATIENTS.select().filter(IDENTITY.is("10000000146"))).await?;
    assert_eq!(found.get(&IDENTITY).as_deref(), Some("10000000146"));

    let same = PATIENTS.insert().set(&ID, Id::new()).set(&NAME, "Lina");
    let refused = db.run(&same.set(&IDENTITY, "10000000146".to_owned())).await.unwrap_err();
    assert_eq!(refused.kind(), Kind::AlreadyExists);
    Ok(())
}
```

Someone who gets hold of the database or its backup cannot read an encrypted value. The value is bound to its table, column and record; if it is moved to another record it does not open and gives an error.

| Can be done | Cannot be done |
| --- | --- |
| Reading it together with its record | **Sorting** by the value |
| Searching for an exactly matching value with `matched` | **Searching inside** the value (finding it by writing a part) |
| Preventing the same one from being written with `matched` | Filtering by greater, smaller or between |

- Do not encrypt a name that has to be searched in a list. If an identity number has to be searched by its last four digits, keep those in a separate column.
- `matched` keeps a keyed digest of the value in the column next to it. The value cannot be read from the digest, but it can be seen that two records carry the same value. Do not use it for values of few kinds such as “yes, no”.
- While changing an encrypted column choose the record by its number: `update(ID.is(id))`.
- The record of changes does not write an encrypted value, only that it changed.
- The app reads the value openly while it runs. Encryption does not protect against someone who gets into the app; permissions do.

## The key

The key can come from three places:

| Place | Call |
| --- | --- |
| A file on the server (suggested start) | `Keyring::file_or_new(path)` |
| An environment variable | `Keyring::read(&text)`; `Keyring::fresh()` makes the text |
| Your own key service | `Keyring::new(key, &older)` |

```rust
use turevia_db::{Db, Keyring, Result, Schema};

// If there is no file it is made with a new key and opened only to its owner.
fn open(db: Db) -> Result<Db> {
    Ok(db.with_keys(Keyring::file_or_new("/var/lib/clinic/keys")?))
}

// Adds a new key to the start of the file and writes the old values again with it.
async fn change_key(db: Db, schema: &Schema) -> Result<()> {
    let db = db.with_keys(Keyring::change_file("/var/lib/clinic/keys")?);
    let done = schema.reseal(&db).await?;
    println!("{} / {}", done.changed, done.seen);
    Ok(())
}
```

- **If the key is lost the encrypted values can never be read again.** Back the file up, but not in the same place as the backup of the database.
- The app can run while the key changes. First give the new key to all servers, then call `reseal`. If the work is cut off call it again; it goes on from where it stopped.
- If a second call of `reseal` changed no record you can delete the old key from the file. Keep the old key elsewhere to open old backups.
- In an app with tenants `tenants.reseal(&schema)` goes through all of them.

## Secret settings

Values such as a password or the key of a service are defined as a [setting](settings.md) but stand encrypted. They are not seen on the screen, in the list of changes or in the log.

```rust
use turevia_audit::{Trail, Who};
use turevia_db::{Db, Result};
use turevia_settings::{Changes, Secret, Setting, Settings};

const PASSWORD: Setting<Secret> = Setting::secret("mail.password", 200);

async fn save(db: &Db, settings: &Settings, trail: &Trail, typed: &str) -> Result<()> {
    let changes = Changes::new().secret(&PASSWORD, typed);
    settings.change_system(db, trail, &Who::user("admin-1"), &changes).await
}

async fn connect(db: &Db, settings: &Settings) -> Result<()> {
    // Only the code that connects reads the password.
    if let Some(password) = settings.system_secret(db, &PASSWORD).await? {
        sign_in(password.reveal());
    }
    Ok(())
}

fn sign_in(_password: &str) {}
```

- On the settings screen the box always opens empty and it says whether a value is saved. If the box is left empty the value does not change; the “Remove” button deletes it.
- Call `current.clear_secrets(&mut form)` after saving; the written password does not stay on the screen.
- The value of a tenant is read with `tenant_secret`; if the tenant gave none, the value of the system comes.

## Giving and erasing the data of a person

Mark a personal column with `personal` and the column that tells which person the record belongs to with `person`. A table with a personal column but no person is not made; so no table is forgotten.

```rust
use turevia_audit::{Trail, Who};
use turevia_db::{Column, Common, Db, Id, Result, Schema, Table};
use turevia_privacy::People;

const PATIENT: Column<Id> = Column::new("id").person();
const NAME: Column<String> = Column::text("name", 120).personal();
const PATIENTS: Table = Table::new("patients", &[&PATIENT, &NAME]);

const NUMBER: Column<Id> = Column::new("id");
// The column that tells which person the record belongs to is marked.
const OWNER: Column<Id> = Column::new("patient").links(&PATIENTS).person();
const STREET: Column<String> = Column::text("street", 200).personal();
const ADDRESSES: Table = Table::new("addresses", &[&NUMBER, &OWNER, &STREET]);

fn people() -> People<Common> {
    let clinic = Schema::new("clinic", &[&PATIENTS, &ADDRESSES]);
    // The addresses are deleted as a whole; the patient record stays and its personal values are emptied.
    People::of(&clinic).deletes(&ADDRESSES)
}

// The JSON text to be given to the person.
async fn give(db: &Db, patient: Id) -> Result<String> {
    Ok(people().export(db, patient).await?.json())
}

// Tells how many records were emptied, how many deleted and how many entries of the record of changes were cleaned.
async fn forget(db: &Db, trail: &Trail, clerk: &str, patient: Id) -> Result<()> {
    let done = people().erase(db, trail, &Who::user(clerk), patient).await?;
    println!("{} {} {}", done.cleared, done.deleted, done.entries);
    Ok(())
}
```

- Define a personal column that must be unique so that it can be empty (`Option`), otherwise two erased people would clash with the same empty text. If it has to be required, give it room for at least 36 letters; a random text is put in its place.
- In an erased record a required text becomes an empty text and a value that can be empty becomes empty. A record that must be kept, such as an invoice, stays.
- The tables and the [record of changes](audit.md) are changed in the same work; if one fails none happens. Who changed what and when stays in the record, the personal values go and the record does not break. The erasing itself is recorded too.
- If several modules have tables write `People::of(&clinic).and(&billing)`. In an app with tenants give a `TenantDb` opened for the tenant instead of `db`; only the data in that tenant is erased.
- **Backups, log files and copies you sent outside are not erased.** Tell the person how long backups are kept. If you restore a backup, run the erasing again.

## Consent

```rust
use turevia_db::Id;
use turevia_privacy::{Consent, Consents};

// Raise the number when the text changes; consent is asked for again.
const NEWS: Consent = Consent::new("newsletter", 1);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    turevia_privacy::schema().upgrade(&db).await?;
    let consents = Consents::new(&[NEWS]);
    let ada = Id::new();

    // The matters to ask the person.
    assert_eq!(consents.to_ask(&db, ada).await?, [NEWS]);
    consents.give(&db, ada, NEWS, "user-7").await?;
    assert!(consents.is_given(&db, ada, NEWS).await?);

    // Withdrawing consent and refusing it from the start are the same function.
    consents.refuse(&db, ada, NEWS, "user-7").await?;
    assert!(!consents.is_given(&db, ada, NEWS).await?);

    // Old answers are not deleted; who answered which text and when stays.
    assert_eq!(consents.history(&db, ada).await?.len(), 2);
    Ok(())
}
```

- A matter that was never answered and a matter whose text changed come up in the `to_ask` list. A person who refused is not asked again unless the text changes.
- Keep the old texts with their version numbers; that is how you show what the person consented to.
- The consent records stay when the data of the person is erased, because they carry only the number.
- In an app with tenants make the table with `turevia_privacy::tenant_schema()`.
