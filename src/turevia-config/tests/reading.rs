//! Ayarların kaynaklardan okunması ve hataların anlatılması.\
//! Reading the settings from the sources and explaining the mistakes.

use std::path::PathBuf;
use std::time::Duration;
use std::{env, fs, process};

use turevia_config::{Define, Place, Problem, Reader, Secret, Setting, sample};
use turevia_locale::Locale;

const PORT: Setting<u16> = Setting::new("server.port", "Port.").default("8080");
const HOSTS: Setting<Vec<String>> = Setting::new("server.hosts", "Hosts.").default("");
const WAIT: Setting<Duration> = Setting::new("server.wait", "Wait.").default("30s");
const DEBUG: Setting<bool> = Setting::new("debug", "Debug.").default("false");
const ADDRESS: Setting<Secret> = Setting::new("database.address", "Address.");
const NOTE: Setting<Option<String>> = Setting::new("note", "Note.");

const ALL: &[&dyn Define] = &[&PORT, &HOSTS, &WAIT, &DEBUG, &ADDRESS, &NOTE];

/// Testin kendi klasörü; iş bitince silinir.\
/// The own folder of the test; it is deleted at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let place = env::temp_dir().join(format!("turevia-config-{name}-{}", process::id()));
        fs::create_dir_all(&place).expect("klasör");
        Self(place)
    }

    fn write(&self, name: &str, text: &str) -> PathBuf {
        let place = self.0.join(name);
        fs::write(&place, text).expect("dosya");
        place
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn pairs(all: &[(&str, &str)]) -> Vec<(String, String)> {
    let own = |(name, value): &(&str, &str)| ((*name).to_owned(), (*value).to_owned());
    all.iter().map(own).collect()
}

fn words(all: &[&str]) -> Vec<String> {
    all.iter().map(|word| (*word).to_owned()).collect()
}

/// Neden: kuran kişi bir değeri geçici olarak değiştirebilmeli ve hangisinin geçerli olduğunu
/// bilmelidir. Nasıl: aynı ayar üç yere ayrı değerlerle yazılır.\
/// Why: the person installing the app must be able to change a value for a while and know which one
/// is used. How: the same setting is written in three places with different values.
#[test]
fn the_command_line_wins_over_the_environment_and_the_environment_over_the_file() {
    let folder = Folder::new("order");
    let file = folder.write(
        "shop.toml",
        "debug = true\n[server]\nport = 1\nhosts = [\"a.example.com\", \"b.example.com\"]\nwait = \"2m\"\n\
         [database]\naddress = \"file\"\n",
    );
    let environment = [
        ("SHOP_SERVER_PORT", "2"),
        ("SHOP_SERVER_WAIT", "5s"),
        ("HOME", "x"),
    ];
    let config = Reader::new(ALL)
        .file(file)
        .environment_from("SHOP", pairs(&environment))
        .command_line_from(words(&["serve", "--server.port=3", "--", "--later"]))
        .read()
        .expect("ayarlar doğru");
    assert_eq!(*config.get(&PORT), 3);
    assert_eq!(*config.get(&WAIT), Duration::from_secs(5));
    assert_eq!(*config.get(&HOSTS), ["a.example.com", "b.example.com"]);
    assert!(*config.get(&DEBUG));
    assert_eq!(config.get(&ADDRESS).reveal(), "file");
    assert_eq!(*config.get(&NOTE), None);
    assert_eq!(config.rest(), ["serve", "--later"]);
    assert!(config.unknown().is_empty());
}

/// Neden: kuran kişi hataları teker teker, her açılışta bir tane görmemelidir; gizli değer de
/// ekrana düşmemelidir. Nasıl: aynı anda üç hata yapılır.\
/// Why: the person installing the app must not see the mistakes one by one at each start, and a
/// secret value must not fall on the screen. How: three mistakes are made at once.
#[test]
fn all_mistakes_are_told_together_without_the_secret_value() {
    let problems = Reader::new(ALL)
        .environment_from("SHOP", pairs(&[("SHOP_SERVER_WAIT", "soon")]))
        .command_line_from(words(&[
            "--server.port",
            "70000",
            "--database.address",
            "s3cret",
        ]))
        .read()
        .expect_err("üç hata var");
    assert_eq!(problems.all().len(), 3);
    for locale in [Locale::TURKISH, Locale::ENGLISH, Locale::ARABIC] {
        let text = problems.text(&locale);
        for part in [
            "server.port",
            "70000",
            "65535",
            "SHOP_SERVER_WAIT",
            "database.address",
        ] {
            assert!(text.contains(part), "{part}: {text}");
        }
        assert!(!text.contains("s3cret") && !text.contains('$'), "{text}");
    }
    assert!(!format!("{problems} {problems:?}").contains("s3cret"));
}

/// Neden: yanlış yazılan ad sessizce yok sayılırsa kuran kişi ayarın geçerli olduğunu sanır.
/// Nasıl: üç kaynağa da birer yanlış ad yazılır.\
/// Why: if a mistyped name is silently ignored, the person installing the app believes the setting
/// is in use. How: a wrong name is written in each of the three sources.
#[test]
fn an_unknown_name_is_told_with_its_place() {
    let folder = Folder::new("unknown");
    let file = folder.write(
        "shop.toml",
        "[server]\nprot = 1\n[database]\naddress = \"x\"\n",
    );
    let config = Reader::new(ALL)
        .file(file)
        .environment_from("SHOP", pairs(&[("SHOP_PORT", "1")]))
        .command_line_from(words(&["--port=1"]))
        .read()
        .expect("bilinmeyen ad açılışı durdurmaz");
    let names: Vec<_> = config
        .unknown()
        .iter()
        .map(|one| one.name.as_str())
        .collect();
    assert_eq!(names, ["port", "SHOP_PORT", "server.prot"]);
    assert_eq!(config.unknown()[0].place, Place::CommandLine);
    assert!(
        config.unknown()[2]
            .text(&Locale::TURKISH)
            .contains("server.prot")
    );
}

/// Neden: parola, ayar dosyasından ve ortamdan ayrı tutulabilmelidir. Nasıl: bir kez yanındaki
/// dosyadan, bir kez bağlanan hizmetten okunur; hizmet durunca neden söylenir.\
/// Why: it must be possible to keep a password apart from the settings file and the environment.
/// How: it is read once from a file next to it and once from the connected service; when the service
/// is down the reason is told.
#[test]
fn a_secret_comes_from_its_own_file_or_from_the_service() {
    let folder = Folder::new("secret");
    folder.write("address.txt", "from file\n");
    let file = folder.write("shop.toml", "[database]\naddress_file = \"address.txt\"\n");
    let reader = || Reader::new(ALL).file(file.clone());
    let config = reader().read().expect("dosya var");
    assert_eq!(config.get(&ADDRESS).reveal(), "from file");

    let asked = |name: &str| Ok((name == "database.address").then(|| "service".to_owned()));
    let config = reader().vault(asked).read().expect("hizmet verdi");
    assert_eq!(config.get(&ADDRESS).reveal(), "service");

    let down = reader().vault(|_| Err("closed".to_owned())).read();
    let down = down.expect_err("hizmet kapalı");
    assert!(matches!(
        &down.all()[0],
        Problem::Unreadable {
            place: Place::Service,
            ..
        }
    ));
}

/// Neden: istenen dosya yoksa uygulama varsayılanlarla açılmamalıdır; bozuk satırın sırası da
/// bulunabilmelidir. Nasıl: olmayan bir yer ve bozuk bir dosya verilir.\
/// Why: if the file asked for is missing the app must not start with the defaults, and the broken
/// line must be easy to find. How: a place that does not exist and a broken file are given.
#[test]
fn a_missing_or_broken_file_stops_the_start() {
    let folder = Folder::new("broken");
    let address = || pairs(&[("SHOP_DATABASE_ADDRESS", "x")]);
    let reader = || Reader::new(ALL).environment_from("SHOP", address());
    assert!(reader().file(folder.0.join("none.toml")).read().is_ok());

    let missing = folder.0.join("none.toml").display().to_string();
    let missing = reader().command_line_from(["--config".to_owned(), missing]);
    let missing = missing.read().expect_err("istenen dosya yok");
    assert!(matches!(missing.all()[0], Problem::Unreadable { .. }));

    let broken = reader().file(folder.write("bad.toml", "debug = true\n[server]\nport = = 1\n"));
    let broken = broken.read().expect_err("dosya bozuk");
    assert!(
        matches!(broken.all()[0], Problem::Broken { line: 3, .. }),
        "{broken:?}"
    );
}

/// Neden: örnek dosya kodla birlikte değişmeli ve doldurulunca çalışmalıdır. Nasıl: üretilen dosya
/// olduğu gibi okunur, yalnız zorunlu ayar eksik çıkar; kapalı satırlar açılınca da okunur.\
/// Why: the sample file must change with the code and work once filled in. How: the generated file is
/// read as it is and only the required setting is missing; it can also be read with the lines turned
/// on.
#[test]
fn the_sample_file_can_be_read_back() {
    let folder = Folder::new("sample");
    for locale in [Locale::TURKISH, Locale::ENGLISH, Locale::ARABIC] {
        let text = sample(ALL, "SHOP", &locale);
        let read = Reader::new(ALL)
            .file(folder.write("shop.toml", &text))
            .read();
        let problems = read.expect_err("adres boş");
        let missing = Problem::Missing {
            name: "database.address".to_owned(),
        };
        assert_eq!(problems.all(), [missing], "{text}");

        let on: Vec<_> = text
            .lines()
            .map(|line| match line.strip_prefix("# ") {
                Some(rest) if rest.contains(" = ") => rest,
                _ => line,
            })
            .collect();
        let on = on
            .join("\n")
            .replace("address_file = \"\"", "address = \"x\"");
        let config = Reader::new(ALL).file(folder.write("shop.toml", &on)).read();
        let config = config.unwrap_or_else(|problems| panic!("{problems}: {on}"));
        assert_eq!(*config.get(&PORT), 8080);
        assert!(config.unknown().is_empty(), "{:?}", config.unknown());
    }
}

/// Neden: ortamda aynı ada dönüşen iki ayar birbirini ezer. Nasıl: `a.b` ve `a_b` birlikte verilir.\
/// Why: two settings that turn into the same name in the environment overwrite each other. How:
/// `a.b` and `a_b` are given together.
#[test]
#[should_panic(expected = "karışıyor")]
fn two_names_that_can_be_mixed_up_are_refused() {
    const ONE: Setting<u8> = Setting::new("a.b", "").default("1");
    const TWO: Setting<u8> = Setting::new("a_b", "").default("1");
    let _ = Reader::new(&[&ONE, &TWO]);
}
