# Startup settings

These are the values the app reads when it starts: the port to listen on, the address of the database, the place of the files. The app is restarted to change them. Each setting is defined once in the code; the person installing the app gives its value in a file, in the environment or on the command line.

This part is in its own package and, for now, is taken from the repository instead of crates.io. Both lines must come from the same place:

```toml
[dependencies]
turevia = { git = "https://github.com/atifdag/turevia", features = ["messages"] }
turevia-config = { git = "https://github.com/atifdag/turevia" }
```

## Defining and reading

```rust
use std::time::Duration;

use turevia::locale::Locale;
use turevia_config::{Define, Reader, Secret, Setting};

// If a setting with a default is not given, this value is used.
const PORT: Setting<u16> =
    Setting::new("server.port", "The port the server listens on.").default("8080");
const WAIT: Setting<Duration> =
    Setting::new("server.wait", "The longest time to wait for a response.").default("30s");
// A setting without a default is required. `Secret` hides the value in all output.
const ADDRESS: Setting<Secret> = Setting::new("database.address", "The address of the database.");
// A setting that may be left out is written with `Option`.
const NOTICE: Setting<Option<String>> = Setting::new("notice", "The notice shown at sign in.");

const SETTINGS: &[&dyn Define] = &[&PORT, &WAIT, &ADDRESS, &NOTICE];

fn main() {
    // It is fine if there is no file; the values can come from the environment or the command line.
    let read = Reader::new(SETTINGS)
        .file("shop.toml")
        .environment("SHOP")
        .command_line()
        .read();
    let config = match read {
        Ok(config) => config,
        Err(problems) => {
            // All missing and wrong values are written together; the app does not start halfway.
            eprintln!("{}", problems.text(&Locale::ENGLISH));
            return;
        }
    };
    // Mistyped names do not stop the start, but they must be seen.
    for unknown in config.unknown() {
        eprintln!("{}", unknown.text(&Locale::ENGLISH));
    }
    println!("{} {:?}", config.get(&PORT), config.get(&WAIT));
    // A secret value is opened only where it is used.
    let _address: &str = config.get(&ADDRESS).reveal();
}
```

## Where a value comes from

The order is the one below; the first value found is used.

| Place | How `server.port` is written |
| --- | --- |
| Command line | `--server.port 9000` or `--server.port=9000` |
| Environment | `SHOP_SERVER_PORT=9000` |
| Secret service | Asked only for secret settings |
| Settings file | `port = 9000` in the `[server]` section |
| Code | `default("8080")` |

- The place of the settings file is changed with `--config` or `SHOP_CONFIG`. If a file given this way does not exist, the app does not start.
- A duration is written like `30s`, `5m` or `2h`. A list is `["a", "b"]` in the file and `a,b` in the other places.
- Implement `Read` for your own type; with `Expected::Choice` the valid values are listed in the error message and in the sample file.

## Secret values

- A secret value is not given on the command line, because other users of the computer can see it.
- To keep the value in its own file, add `_file` to the end of the name: `address_file = "address.txt"` or `SHOP_DATABASE_ADDRESS_FILE`. A place in the settings file is read relative to the folder of that file.
- Connect a secret service with `vault`. The function gets the name of the setting; it returns `Ok(None)` if there is no value and the reason if the service cannot be reached.

## Sample file

`sample` writes all the settings with their explanation, type and default. Add it to your app as a command; the file stays up to date with the code.

```rust
use turevia::locale::Locale;
use turevia_config::{Define, Setting, sample};

const PORT: Setting<u16> =
    Setting::new("server.port", "The port the server listens on.").default("8080");
const SETTINGS: &[&dyn Define] = &[&PORT];

fn main() {
    // The command `shop sample-config > shop.toml` makes the file.
    if std::env::args().nth(1).as_deref() == Some("sample-config") {
        print!("{}", sample(SETTINGS, "SHOP", &Locale::ENGLISH));
    }
}
```
