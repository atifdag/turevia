# Accounts and signing in

A person enters the app with an e-mail and a password or with a service such as Google. They can add a second step to signing in, and see and close their open sessions. This page explains the accounts on the server, the ready sign-in routes, the rules and the sign-in screens in four environments.

**This package has not had an independent review yet.** The code that digests passwords and encrypts values belongs to well-known libraries, but no outside expert has looked at the code that puts these libraries together. Make your decision knowing this.

```toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["macros", "net", "rt-multi-thread"] }
turevia-account = { git = "https://github.com/atifdag/turevia", features = ["password", "authenticator", "codes"] }
turevia-audit = { git = "https://github.com/atifdag/turevia", features = ["database"] }
turevia-axum = { git = "https://github.com/atifdag/turevia", features = ["password", "authenticator", "codes"] }
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
```

Every way of signing in is a feature of its own: `password` for passwords, `authenticator` for the authenticator app on the phone, `codes` for codes by SMS and e-mail, `external` for external sign-in services. Do not turn on what you do not use.

## A server with sign-in

```rust,no_run
use std::error::Error;
use std::net::SocketAddr;

use axum::extract::{FromRef, State};
use axum::{Router, routing::get};
use turevia_account::{About, Accounts, By, Message, NewAccount};
use turevia_audit::Who;
use turevia_axum::{Fail, Gate, Signed};
use turevia_db::{Keyring, Options};

#[derive(Clone)]
struct App {
    gate: Gate,
}

// The ready routes take the gate from what the app shares.
impl FromRef<App> for Gate {
    fn from_ref(app: &App) -> Self {
        app.gate.clone()
    }
}

// A request without a session never enters a function with `Signed`; its response is the “sign-in required” fault.
async fn hello(State(app): State<App>, Signed(session): Signed) -> Result<String, Fail> {
    let account = app.gate.accounts().account(session.account).await?;
    Ok(account.name)
}

// The package sends no messages; it tells this function what to send to whom. Write the text in `message.language`.
async fn send(message: Message) -> Result<(), Box<dyn Error + Send + Sync>> {
    let text = match &message.about {
        About::Code(code) => code.reveal().to_owned(),
        About::Reset(key) => format!("https://example.com/#reset={}", key.reveal()),
        About::Invite { key, .. } => format!("https://example.com/#invite={}", key.reveal()),
        About::PasswordChanged => "…".to_owned(),
        _ => return Ok(()),
    };
    match &message.by {
        // Your e-mail and SMS services are called here.
        By::Email(address) => drop((address, text)),
        By::Sms(phone) => drop((phone, text)),
        _ => {}
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // The key of the authenticator app stands encrypted; back up this file apart from the database.
    let keys = Keyring::file_or_new("shop.db.key")?;
    let db = turevia_sqlite::open("shop.db", Options::default()).with_keys(keys);
    turevia_audit::schema().upgrade(&db).await?;
    turevia_account::schema().upgrade(&db).await?;

    let accounts = Accounts::new(&db).sends(send);
    // The first person is added while installing, the others are invited.
    if accounts.find("ada@example.com").await?.is_none() {
        let password = std::env::var("SHOP_FIRST_PASSWORD")?;
        let ada = NewAccount::new("ada@example.com", "Ada Brook").password(password);
        accounts.add(&Who::job("setup"), ada).await?;
    }

    let gate = Gate::new(accounts).product("Shop");
    let app = Router::new()
        .route("/hello", get(hello))
        // Signing in and out, renewing, inviting and the other ready routes.
        .merge(gate.routes())
        .with_state(App { gate })
        // The limit on tries needs the address a request comes from.
        .into_make_service_with_connect_info::<SocketAddr>();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

- A password has at least 12 characters, and common passwords are not accepted. The database holds not the password itself but a digest that cannot be turned back.
- A wrong e-mail and a wrong password get the same response; nobody can tell who has an account. There is a limit on tries for each account and each address.
- If there is a proxy in front of your app, read the real address with `Gate::address` from the header it writes. Only the proxy must be able to write that header.
- Write `Gate::plain` while developing on your own computer; otherwise the browser does not send the cookies over a connection without encryption. Do not use it in production.
- Signing in, signing out and password changes are written to the [record of changes](audit.md). The [personal data](privacy.md) page explains how to erase the data of a person.

## The ready routes

All of them are under `/account`; write `Gate::at` for another place. Requests and responses are texts with names; in Rust they are written and read with the `Fields` type of the `turevia-api` package, on phones with `write_fields` and `read_fields`.

| Route | What is sent | What it does |
| --- | --- | --- |
| `POST /sign-in` | `email`, `password`, `stay` | Starts signing in and gives the next step |
| `POST /choose` | `key`, `tenant` | The choice of a person with more than one organization |
| `POST /second/send` | `key`, `way` | Sends the code by SMS or e-mail |
| `POST /second` | `key`, `way`, `code` | Checks the code and gives the next step |
| `POST /second/set-up` | `key`, `way`, `phone` | Sets up the second step in the middle of signing in, if the rules ask for one |
| `POST /renew` | `renewal` | Renews the session; a browser sends nothing |
| `POST /sign-out` | | Closes the session |
| `GET /me` | | The name, e-mail, language and organization of the person |
| `GET /tenants`, `POST /switch` | `tenant` | The organizations of the person and changing between them |
| `GET /sessions` | | The open sessions |
| `POST /sessions/close`, `/sessions/close-others` | `id` | Closes one session or all the others |
| `GET /steps` | | The second steps that are set up |
| `POST /steps/add`, `/steps/confirm`, `/steps/remove` | `way`, `code`, `phone`, `old_password` | Sets up, confirms and removes a second step |
| `POST /password` | `old_password`, `password` | Changes the password |
| `POST /forgot`, `/reset` | `email`; `key`, `password` | Asks for a reset link, writes the new password |
| `POST /invitation`, `/accept` | `key`; `key`, `name`, `language`, `password` | Shows and accepts an invitation |

The three routes that carry on signing in (`sign-in`, `choose`, `second`) give the same response: the session is open, an organization is to be chosen, a code is to be written or a second step is to be set up. The screen opens the next card by this response. It is read by `read_step` in Rust and `read_sign_in` on phones.

`way` is how the code comes: `authenticator`, `sms` or `email`. While the password or a second step is being changed, `old_password` is also asked for if the person did not sign in within the last ten minutes.

## Where are the keys kept?

A session goes on with two keys. The access key goes with every request and ends in 15 minutes. The renewal key gets a new one and is accepted once. If the same renewal key comes a second time it is taken as stolen and the session closes.

- **Web:** the keys are in cookies that the code of the page cannot read. A request made by another site is turned away. The page has nothing to do with the keys.
- **Desktop and phone:** put the header `x-turevia-keys: 1` on the request; the keys come in the response. Add the header `Authorization: Bearer …` to later requests. Keep the renewal key in the encrypted vault of the operating system, not next to the [preferences](store.md).

## The sign-in screens

| Card | Web and desktop | Android and iPhone |
| --- | --- | --- |
| E-mail and password | `SignInForm` | `TureviaSignIn` |
| Verification code | `CodeForm` | `TureviaCodeCard` |
| Choosing the organization | `TenantChoice` | `TureviaTenantChoice` |
| Setting up the app with a QR code | `AuthenticatorSetup` | `TureviaAuthenticatorSetup` |
| Asking for a link | `ResetForm` | `TureviaResetCard` |
| New password | `NewPasswordForm` | `TureviaNewPasswordCard` |
| Invitation | `InvitationForm` | `TureviaInvitationCard` |
| Open sessions | `DeviceList` | `TureviaDevices` |

The cards do not go to the server themselves; they give you what was written and you tell them the result. All of them are on the “Sign-in steps” tab of the “Data” page in the example app. The whole flow on the web is in the file `account.rs` of the example `src/examples/records/web`.

There is no separate card for setting up a second step with a phone number. Ask for the number with an ordinary [form](form.md) that has a `Field::phone` field, then open the verification code card.

### The session on the web

```rust
use leptos::prelude::*;
use turevia::validation::Fault;
use turevia::web::use_renewal;

async fn renew() -> Result<u64, Fault> {
    // `/account/renew` is asked for and the time read with `read_step` (`left`) is given.
    Ok(900)
}

#[component]
fn Session() -> impl IntoView {
    let signed_in = RwSignal::new(None::<bool>);
    // If the session was closed the second function runs and the sign-in screen opens.
    let renewal = use_renewal(
        move || async move {
            let left = renew().await;
            if left.is_ok() {
                signed_in.set(Some(true));
            }
            left
        },
        move |_| signed_in.set(Some(false)),
    );
    // This is how the page learns whether the session goes on when it opens.
    renewal.now();
    view! { <p>{move || format!("{:?}", signed_in.get())}</p> }
}
```

Open tabs renew in turn. Call `renewal.start(left)` after signing in and `renewal.stop()` after signing out.

### The session on the desktop

Turn on the `vault` feature of the `turevia` package for `Vault`. The vault is Credential Manager on Windows, Keychain on macOS and the secret service of the desktop on Linux.

```rust
use std::time::{Duration, SystemTime};

use iced::Subscription;
use turevia::desktop::{Vault, session_clock};
use turevia::shell::Renewal;
use turevia::validation::{Fault, Kind};
use turevia_api::{SessionKeys, SignInStep, read_step};

struct Session {
    vault: Vault,
    // The access key is only in memory.
    access: Option<String>,
    renewal: Renewal,
}

impl Session {
    // Called if the response of `/account/sign-in` or `/account/renew` opened the session.
    fn opened(&mut self, body: &str) -> Result<(), Fault> {
        let SignInStep::Open(SessionKeys { left, keys: Some((access, renewal)) }) = read_step(body)? else {
            return Err(Fault::new(Kind::Unexpected));
        };
        self.vault.write("renewal", Some(&renewal));
        self.access = Some(access);
        self.renewal.opened(SystemTime::now(), Duration::from_secs(left));
        Ok(())
    }

    // Asked each time the clock ticks; if a key comes back, `/account/renew` is asked for.
    fn to_send(&mut self) -> Option<String> {
        if self.renewal.begin(SystemTime::now()) { self.vault.read("renewal") } else { None }
    }

    // Called if the renewal did not work. Without a connection the session stays and it is tried again.
    fn failed(&mut self, fault: &Fault) {
        if fault.kind == Kind::SignInRequired {
            self.access = None;
            self.vault.write("renewal", None);
            self.renewal.closed();
        } else {
            self.renewal.failed(SystemTime::now());
        }
    }

    // Tells every few seconds.
    fn subscription(&self) -> Subscription<()> {
        if self.access.is_some() { session_clock() } else { Subscription::none() }
    }
}
```

- If there is a key in the vault when the app opens, renew at once; otherwise open the sign-in screen.
- A Linux computer may have no vault; `write` then gives `false` and the person signs in again at the next start. Do not write the key to a file instead.

### The session on phones

`TureviaSession` keeps the keys in the encrypted vault of the phone and renews them before they end. Requests that come together wait for a single renewal. Have one in the app.

```kotlin
package com.example.shop

import android.content.Context
import io.github.atifdag.turevia.PhoneStep
import io.github.atifdag.turevia.TureviaSession
import io.github.atifdag.turevia.TureviaVault
import io.github.atifdag.turevia.readSignIn
import io.github.atifdag.turevia.writeFields
import java.io.IOException

// The function that sends requests is yours; it puts the header `x-turevia-keys: 1` on every request.
class Signing(context: Context, private val post: suspend (path: String, body: String) -> Pair<Int, String>) {
    // Sends the renewal key and gives the new keys.
    val session = TureviaSession(TureviaVault(context)) { renewal ->
        val (status, text) = post("/account/renew", writeFields(mapOf("renewal" to renewal)))
        // The session was closed; with `null` the keys are deleted. With other errors the session stays.
        if (status == 401) return@TureviaSession null
        val step = readSignIn(text) as? PhoneStep.Open
        step?.keys ?: throw IOException("$status")
    }

    // The response tells which card to open. If it is `null`, read the fault with `PhoneFault.read`.
    suspend fun signIn(email: String, password: String): PhoneStep? {
        val fields = mapOf("email" to email, "password" to password, "stay" to "true")
        val (status, text) = post("/account/sign-in", writeFields(fields))
        val step = if (status == 200) readSignIn(text) else null
        if (step is PhoneStep.Open) session.open(step.keys)
        return step
    }
}
```

```swift
import Turevia

// The function that sends requests is yours; it puts the header `x-turevia-keys: 1` on every request.
typealias Post = @Sendable (_ path: String, _ body: String) async throws -> (status: Int, text: String)

struct NoAnswer: Error {}

struct Signing {
    let post: Post
    let session: TureviaSession

    init(post: @escaping Post) {
        self.post = post
        // Sends the renewal key and gives the new keys.
        session = TureviaSession { renewal in
            let answer = try await post("/account/renew", writeFields(fields: ["renewal": renewal]))
            // The session was closed; with `nil` the keys are deleted. With other errors the session stays.
            if answer.status == 401 { return nil }
            guard case .open(let keys)? = readSignIn(text: answer.text) else { throw NoAnswer() }
            return keys
        }
    }

    // The response tells which card to open. If it is `nil`, read the fault with `PhoneFault.read`.
    func signIn(email: String, password: String) async throws -> PhoneStep? {
        let fields = ["email": email, "password": password, "stay": "true"]
        let answer = try await post("/account/sign-in", writeFields(fields: fields))
        guard answer.status == 200, let step = readSignIn(text: answer.text) else { return nil }
        if case .open(let keys) = step { await session.open(keys) }
        return step
    }
}
```

Call `session.access()` before every request and put the key it gives in the `Authorization` header. If it gives nothing, open the sign-in screen. When signing out, call `session.close()` after the request `/account/sign-out`.

## Membership, invitations and sign-in rules

```rust
use turevia_account::{About, Accounts, Message, NewAccount, Rules};
use turevia_audit::Who;
use turevia_db::{Schema, Tenants};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    let tenants = Tenants::shared(&db);
    for one in tenants.upgrade(&Schema::new("shop", &[])).await? {
        one.done?;
    }
    turevia_audit::schema().upgrade(&db).await?;
    turevia_account::schema().upgrade(&db).await?;
    let accounts = Accounts::new(&db).tenants(&tenants).sends(|message: Message| async move {
        // The link of the invitation is sent here.
        assert!(matches!(message.about, About::Invite { .. }));
        Ok(())
    });
    let north = tenants.add("north", "North Ltd.").await?.id();
    let setup = Who::job("setup");

    // A person has one account and belongs to organizations by membership.
    let ada = NewAccount::new("ada@example.com", "Ada Brook").password("seven green kites fly");
    let ada = accounts.add(&setup, ada).await?;
    accounts.join(&setup, ada, north).await?;
    assert_eq!(accounts.members(north).await?.len(), 1);

    // An invitation is valid for 7 days. The one who invites is not told whether the address has an account.
    let by = Who::user(ada.to_string());
    accounts.invite(&by, "lina@example.com", "en", Some(north)).await?;
    assert_eq!(accounts.invites(Some(north)).await?.len(), 1);

    // The system asks everyone for two steps.
    accounts.set_system_rules(&setup, &Rules::new().two_steps()).await?;
    // A tenant can only make the rules tighter; it cannot remove the second step the system asks for.
    let own = Rules::new().only(["password"]).without_email_code();
    accounts.set_tenant_rules(&by, north, &own).await?;
    let now = accounts.rules(Some(north)).await?;
    assert!(now.needs_two() && !now.allows("external") && !now.takes_email_code());
    Ok(())
}
```

The organization of a session is in `session.tenant`. Open the records of the organization with it; do not take the number of the organization from the request:

```rust
use turevia_account::Session;
use turevia_db::{Across, Error, Result, TenantDb, Tenants};
use turevia_validation::Kind;

async fn own_records(tenants: &Tenants, session: &Session) -> Result<TenantDb> {
    // A session without a tenant: a system administrator or a person who is not a member of any.
    let none = || Error::new(Kind::NotAllowed, "the session has no tenant");
    tenants.open(Across::Record(session.tenant.ok_or_else(none)?)).await
}
```

In your own routes that change the account itself, use `session.owner()` in place of `session.account`. A session opened with the organization's own method cannot change the account, which the person also uses in other organizations; `owner` turns that away.

A session does not tell what the person is allowed to do. Read the permission from the records on the server with every request.

## External sign-in services

Turn on the `external` feature and first register your app on the page of the service itself.

```rust
use turevia_account::{Accounts, NewService};
use turevia_audit::Who;
use turevia_axum::Gate;
use turevia_config::Secret;
use turevia_db::{Id, Result};

// A service of the system is used by everyone, a service of a tenant only by its members.
async fn add(accounts: &Accounts, who: &Who, north: Id, secret: Secret) -> Result<()> {
    let google = NewService::google("1234.apps.googleusercontent.com").secret(secret);
    accounts.add_service(who, None, google).await?;
    // Any service that speaks OpenID Connect is added with its address.
    let own = NewService::new("North", "https://sign-in.north.example", "shop");
    accounts.add_service(who, Some(north), own).await?;
    Ok(())
}

// The first address is also written on the page of the service; the second is the page opened after signing in. The address of the phone app is added apart.
fn gate(accounts: Accounts) -> Gate {
    Gate::new(accounts)
        .external("https://example.com/account/external/back", "https://example.com/")
        .also_back("com.example.shop:/signed-in")
}
```

- The screen takes the services with `GET /account/external` and learns the address to go to with `POST /account/external/go`. When a phone app comes back it calls the route `POST /account/external/arrive`.
- An external identity is not joined by itself with an account that has the same e-mail. The person first signs in to the account and then adds it with `POST /account/external/add`.
- A session opened with a service of an organization holds only in that organization.

## Times, passwords and cleaning

```rust
use std::time::Duration;

use turevia_account::{Accounts, Passwords, Times};

fn stricter(accounts: Accounts) -> Accounts {
    let mut times = Times::default();
    // A session that is not used for half an hour closes; the default is 12 hours.
    times.idle = Duration::from_secs(30 * 60);
    // A renewal whose response was lost on the way can be repeated within a few seconds. Turn it on for phones whose connection often breaks.
    times.repeat = Duration::from_secs(5);
    // The list of leaked passwords: the file downloaded from the “Have I Been Pwned” service.
    let passwords = Passwords::new().least(14).leaked("leaked-passwords.txt");
    accounts.times(times).passwords(passwords)
}

// Deletes ended sessions and old tries. Run it once a day; if it does not run, only the tables grow.
async fn every_day(accounts: &Accounts) -> turevia_db::Result<u64> {
    accounts.clean().await
}
```

- A session closes after 30 days without use if “Keep me signed in” was chosen, and after 12 hours if not. Every session lasts at most 90 days.
- When the password changes, the other sessions of the person close and the person is told.
- Add your own way of signing in with `Accounts::enter`: you recognize the person; the rules, the second step and the session stay in the package.
