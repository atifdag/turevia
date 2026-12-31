//! Deponun bütün araçları tek komuttan çalışır: `cargo xtask`.
//! All tools of the repository run from one command: `cargo xtask`.

mod book;
mod check;
mod demo;
mod needs;
mod output;
mod process;
mod rules;
mod shots;

use std::env;
use std::process::ExitCode;

use check::Check;
use demo::Demo;
use output::Output;
use process::{Outcome, package, run};
use shots::Shots;

const USAGE: &str = "\
Kullanım: cargo xtask demo <web|desktop|android|ios> [ek değerler]
          cargo xtask build <web|desktop>
          cargo xtask check [bölüm]
          cargo xtask shots web <sayfa> [adres değerleri]
          cargo xtask shots android <adım>...
          cargo xtask book [tr|en|ar]
          cargo xtask fonts
          cargo xtask tools

demo   örnek uygulamayı çalıştırır:
  web      sayfayı sunar ve tarayıcıda açar; kaynak değişince sayfa yenilenir
  desktop  masaüstü penceresini açar
  android  bağlı telefona kurup açar; telefon yoksa sanal telefonu başlatır
  ios      sanal iPhone'a kurup açar; Mac ve Xcode gerekir

  Ek değerler web'de Trunk'a, masaüstünde uygulamaya verilir:
    cargo xtask demo web --port 9000

build  örnek uygulamanın dağıtılacak çıktısını derler:
  web      sunucu istemeyen, her adresten sunulabilen sayfa
  desktop  bu bilgisayarın sistemi için masaüstü programı

check  denetimleri çalıştırır; bölüm yazılmazsa telefon gerektirmeyenlerin hepsini:
  licenses, comments, lint, test, features, web, android, ios

shots  örnek uygulamanın görüntülerini src/target/shots klasörüne yazar:
  web      derlenmiş sayfayı telefondan geniş ekrana beş genişlikte çeker; önce check web gerekir
             cargo xtask shots web data 'lang=ar&look=dark&theme=winter'
  android  bağlı telefonda açık olan uygulamada adımları sırayla yapar:
             tap=yazı  hold=yazı  type=metin  key=tuş  scroll=kere  shot=ad
             cargo xtask shots android tap=Veri scroll=2 shot=veri

book   kullanım kitabını üç dilde derler, seçilen dili tarayıcıda açar; seçilmezse Türkçeyi
fonts  temaların yazı tiplerini kaynaklarından üretir
tools  bu bilgisayarda hangi bölümün çalışılabileceğini ve eksik araçları gösterir";

#[derive(Debug, PartialEq, Eq)]
enum Task<'a> {
    Demo(Demo, &'a [String]),
    Build(Output),
    Check(Option<Check>),
    Shots(Shots<'a>),
    Book(&'a str),
    Fonts,
    Tools,
}

/// Komut satırını okur; anlaşılmıyorsa `None`.
/// Reads the command line; `None` if it is not understood.
fn parse(args: &[String]) -> Option<Task<'_>> {
    let (task, rest) = args.split_first()?;
    match (task.as_str(), rest) {
        ("demo", [name, extra @ ..]) => {
            let demo = Demo::named(name)?;
            (demo.takes_extra() || extra.is_empty()).then_some(Task::Demo(demo, extra))
        }
        ("build", [name]) => Output::named(name).map(Task::Build),
        ("check", []) => Some(Task::Check(None)),
        ("check", [name]) => Some(Task::Check(Some(Check::named(name)?))),
        ("shots", [name, rest @ ..]) => Shots::named(name, rest).map(Task::Shots),
        ("book", []) => Some(Task::Book("tr")),
        ("book", [name]) => book::is_language(name).then_some(Task::Book(name)),
        ("fonts", []) => Some(Task::Fonts),
        ("tools", []) => Some(Task::Tools),
        _ => None,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(task) = parse(&args) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match start(task) {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn start(task: Task) -> Outcome {
    match task {
        Task::Demo(demo, extra) => demo.run(extra),
        Task::Build(output) => output.build(),
        Task::Check(Some(check)) => check.run(),
        Task::Check(None) => Check::WITHOUT_PHONE.into_iter().try_for_each(Check::run),
        Task::Shots(shots) => shots.take(),
        Task::Book(language) => book::build(language),
        Task::Fonts => run(&mut package("turevia-font-builder")),
        Task::Tools => {
            needs::show();
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: yalnız bilinen komutların çalışması. Niçin: yanlış yazılan komut sessizce başka bir iş
    /// yaparsa denetim yapılmış sanılır. Nasıl: doğru ve yanlış komut satırları ayrı ayrı okutulur.
    /// What: only known commands are run. Why: if a mistyped command silently did something else, a
    /// check would be taken as done. How: right and wrong command lines are read separately.
    #[test]
    fn only_known_tasks_are_run() {
        let known = |line: &str| {
            let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
            parse(&args).is_some()
        };
        for right in [
            "demo web --port 9000",
            "demo ios",
            "build web",
            "build desktop",
            "check",
            "check web",
            "shots web data",
            "shots web data lang=ar&look=dark",
            "shots android tap=Veri scroll=-2 shot=veri",
            "book",
            "book ar",
            "fonts",
            "tools",
        ] {
            assert!(known(right), "{right}");
        }
        for wrong in [
            "",
            "demo",
            "demo phone",
            "web",
            "demo android --fast",
            "build",
            "build ios",
            "check all of it",
            "check phone",
            "shots",
            "shots web",
            "shots web data lang=ar look=dark",
            "shots android",
            "shots android press=Veri",
            "shots android scroll=down",
            "shots android shot=../veri",
            "book de",
            "fonts now",
        ] {
            assert!(!known(wrong), "{wrong}");
        }
    }
}
