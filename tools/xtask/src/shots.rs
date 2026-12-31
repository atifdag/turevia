//! Örnek uygulamanın görüntülerini alır; görünüşü değişen parçaya böyle bakılır.
//! Takes pictures of the example app; this is how a part whose look has changed is looked at.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

use crate::check::{modules, served};
use crate::demo::connected;
use crate::process::{Outcome, command, read, root, run, tool, tool_in};

/// Aranan yazı görünene kadar sayfanın en çok kaç kez kaydırılacağı.
/// How many times at most the page is scrolled until the text looked for is seen.
const TRIES: usize = 8;

#[derive(Debug, PartialEq, Eq)]
pub enum Shots<'a> {
    Web { page: &'a str, values: &'a str },
    Android(Vec<Step<'a>>),
}

/// Telefonda yapılan bir adım.
/// One step made on the phone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step<'a> {
    Tap(&'a str),
    Hold(&'a str),
    Type(&'a str),
    Key(&'a str),
    Scroll(i8),
    Shot(&'a str),
}

impl<'a> Step<'a> {
    fn read(step: &'a str) -> Option<Self> {
        let (name, value) = step.split_once('=')?;
        if value.is_empty() {
            return None;
        }
        match name {
            "tap" => Some(Self::Tap(value)),
            "hold" => Some(Self::Hold(value)),
            "type" => Some(Self::Type(value)),
            "key" => Some(Self::Key(value)),
            "scroll" => value.parse().ok().map(Self::Scroll),
            // Ad dosya adı olur; başka klasöre yazdırmaz.
            // The name becomes the name of a file; it does not let another folder be written to.
            "shot" => (!value.contains(['/', '\\', '.'])).then_some(Self::Shot(value)),
            _ => None,
        }
    }
}

impl<'a> Shots<'a> {
    pub fn named(name: &str, rest: &'a [String]) -> Option<Self> {
        match (name, rest) {
            ("web", [page]) => Some(Self::Web { page, values: "" }),
            ("web", [page, values]) => Some(Self::Web { page, values }),
            ("android", [_, ..]) => {
                let steps = rest.iter().map(|step| Step::read(step));
                steps.collect::<Option<_>>().map(Self::Android)
            }
            _ => None,
        }
    }

    pub fn take(self) -> Outcome {
        let folder = root().join("src/target/shots");
        let problem = |error| format!("{} açılamadı: {error}", folder.display());
        fs::create_dir_all(&folder).map_err(problem)?;
        match self {
            Self::Web { page, values } => web(&folder, page, values)?,
            Self::Android(steps) => {
                let phone = Phone::connected()?;
                steps
                    .iter()
                    .try_for_each(|step| phone.make(*step, &folder))?;
            }
        }
        println!("> görüntüler: {}", folder.display());
        Ok(())
    }
}

fn web(folder: &Path, page: &str, values: &str) -> Outcome {
    let (node, modules) = (tool("node")?, modules()?);
    run(served(&mut command(node), &modules)
        .arg("tools/browser/shots.cjs")
        .arg(folder)
        .args([page, values]))
}

struct Phone {
    adb: PathBuf,
    name: String,
}

impl Phone {
    fn connected() -> Result<Self, String> {
        let home = env::var_os("ANDROID_HOME").map(PathBuf::from);
        let folder = home.map(|home| home.join("platform-tools"));
        let adb = tool("adb").or_else(|_| tool_in("adb", folder))?;
        let name = connected(&adb)?
            .ok_or("Bağlı telefon yok; önce şu çalıştırılır: cargo xtask demo android")?;
        Ok(Self { adb, name })
    }

    fn ask(&self, words: &[&str]) -> Result<String, String> {
        read(command(&self.adb).args(["-s", &self.name]).args(words))
    }

    fn input(&self, words: &[&str]) -> Outcome {
        self.ask(&[&["shell", "input"], words].concat())?;
        // Hareketin bitmesi beklenir; yoksa görüntü yarıda alınır.
        // The end of the movement is waited for; otherwise the picture is taken halfway.
        sleep(Duration::from_millis(700));
        Ok(())
    }

    fn make(&self, step: Step, folder: &Path) -> Outcome {
        match step {
            Step::Tap(text) => self.press(text, "60"),
            Step::Hold(text) => self.press(text, "900"),
            Step::Type(text) => self.input(&["text", &quoted(&text.replace(' ', "%s"))]),
            Step::Key(key) => self.input(&["keyevent", &quoted(key)]),
            Step::Scroll(times) => {
                (0..times.unsigned_abs()).try_for_each(|_| self.scroll(times > 0))
            }
            Step::Shot(name) => self.shot(&folder.join(format!("{name}.png"))),
        }
    }

    /// Yazıyı veya ekran okuyucudaki adı arar, görünmüyorsa aşağı kaydırır ve basar.
    /// Looks for the text or for the name in the screen reader, scrolls down if it is not seen, and
    /// presses it.
    fn press(&self, text: &str, time: &str) -> Outcome {
        for _ in 0..TRIES {
            let screen = self.ask(&["exec-out", "uiautomator", "dump", "/dev/tty"])?;
            if let Some((x, y)) = place(&screen, text) {
                let (x, y) = (x.to_string(), y.to_string());
                return self.input(&["swipe", &x, &y, &x, &y, time]);
            }
            self.scroll(true)?;
        }
        Err(format!("Ekranda bulunamadı: {text}"))
    }

    fn scroll(&self, down: bool) -> Outcome {
        let size = self.ask(&["shell", "wm", "size"])?;
        let (width, height) = screen_size(&size).ok_or("Ekranın boyutu okunamadı")?;
        let x = (width / 2).to_string();
        let (low, high) = ((height * 7 / 10).to_string(), (height * 3 / 10).to_string());
        let (from, to) = if down { (low, high) } else { (high, low) };
        self.input(&["swipe", &x, &from, &x, &to, "300"])
    }

    fn shot(&self, file: &Path) -> Outcome {
        // Ekranı okuyan komut hareketin bitmesini bekler. Hiç durmayan ekranda vazgeçer; görüntü yine
        // alınır.
        // The command that reads the screen waits for the movement to end. It gives up on a screen
        // that never stops; the picture is taken all the same.
        let _ = self.ask(&["exec-out", "uiautomator", "dump", "/dev/tty"]);
        let picture = command(&self.adb)
            .args(["-s", &self.name, "exec-out", "screencap", "-p"])
            .output()
            .map_err(|error| format!("Görüntü alınamadı: {error}"))?;
        if !picture.status.success() || picture.stdout.is_empty() {
            return Err("Görüntü alınamadı".to_owned());
        }
        let problem = |error| format!("{} yazılamadı: {error}", file.display());
        fs::write(file, picture.stdout).map_err(problem)
    }
}

/// Telefonun kabuğunda tek sözcük sayılan yazı.
/// A text that counts as a single word in the shell of the phone.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

/// Ekranın eni ve boyu; kullanıcı boyutu değiştirmişse son satırdaki geçerlidir.
/// The width and the height of the screen; if the user changed the size, the one on the last line
/// counts.
fn screen_size(answer: &str) -> Option<(u32, u32)> {
    let (_, size) = answer.trim().lines().last()?.rsplit_once(' ')?;
    let (width, height) = size.split_once('x')?;
    Some((width.parse().ok()?, height.parse().ok()?))
}

/// Yazısı veya adı verilen parçanın ortası.
/// The middle of the part whose text or name is given.
fn place(screen: &str, text: &str) -> Option<(u32, u32)> {
    let mut parts = screen.split("<node ").skip(1);
    parts.find_map(|part| {
        let said = ["text", "content-desc"].map(|name| value(part, name));
        if !said.into_iter().flatten().any(|said| plain(said) == text) {
            return None;
        }
        let edges = value(part, "bounds")?.split(['[', ',', ']']);
        let edges: Vec<u32> = edges.filter_map(|edge| edge.parse().ok()).collect();
        let [left, top, right, bottom] = edges[..] else {
            return None;
        };
        (right > left && bottom > top).then_some((left.midpoint(right), top.midpoint(bottom)))
    })
}

fn value<'a>(part: &'a str, name: &str) -> Option<&'a str> {
    let (_, rest) = part.split_once(&format!("{name}=\""))?;
    Some(rest.split_once('"')?.0)
}

/// XML'in özel yazdığı işaretler çevrilmiş yazı.
/// The text with the signs that XML writes specially turned back.
fn plain(text: &str) -> String {
    let signs = [
        ("&quot;", "\""),
        ("&apos;", "'"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&amp;", "&"),
    ];
    signs.iter().fold(text.to_owned(), |text, (written, sign)| {
        text.replace(written, sign)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: telefonun ekranında basılacak yerin bulunması. Niçin: benzer adlı veya görünmeyen
    /// parçaya basılırsa görüntü başka sayfadan alınır. Nasıl: adı işaretli, görünmeyen ve benzer
    /// adlı parçaların bulunduğu bir ekran okutulur.
    /// What: the place to press on the screen of the phone is found. Why: if a part with a similar
    /// name or one that is not seen is pressed, the picture is taken of another page. How: a screen
    /// with a name that has a sign, a part that is not seen and a similar name is read.
    #[test]
    fn the_part_with_the_given_name_is_found() {
        let screen = r#"<node text="Veri tabanı" content-desc="" bounds="[0,0][10,10]" />
            <node text="Veri" content-desc="" bounds="[0,0][0,0]" />
            <node text="Veri" content-desc="" bounds="[100,200][300,260]" />
            <node text="" content-desc="Kes &amp; yapıştır" bounds="[0,40][20,60]" />"#;
        assert_eq!(place(screen, "Veri"), Some((200, 230)));
        assert_eq!(place(screen, "Kes & yapıştır"), Some((10, 50)));
        assert_eq!(place(screen, "Form"), None);
    }

    /// Neyi: ekran boyutunun okunması. Niçin: boyut yanlış okunursa kaydırma ekranın dışında kalır.
    /// Nasıl: boyutu değiştirilmiş ve değiştirilmemiş telefonun yanıtı okutulur.
    /// What: the size of the screen is read. Why: if it is read wrong, the scroll stays outside the
    /// screen. How: the answers of a phone with a changed size and of one without are read.
    #[test]
    fn the_size_of_the_screen_is_read() {
        let own = "Physical size: 1344x2992\n";
        assert_eq!(screen_size(own), Some((1344, 2992)));
        let changed = format!("{own}Override size: 1080x2400\r\n");
        assert_eq!(screen_size(&changed), Some((1080, 2400)));
        assert_eq!(screen_size(""), None);
    }
}
