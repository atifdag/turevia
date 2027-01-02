//! Yazı kuralları: iki dilli açıklama, belgeye gönderme, emoji ve üç dilin kitabı.
//! The writing rules: comments in two languages, mentions of documents, emoji and the book in
//! three languages.

use std::collections::BTreeMap;
use std::fs;

use crate::process::{Outcome, command, read, root};

/// Açıklamaları `#` ile başlayan dosyalar.
/// Files whose comments start with `#`.
const HASH: [&str; 6] = ["sh", "toml", "yml", "ftl", "pro", "properties"];
const SLASH: [&str; 8] = ["rs", "kt", "kts", "swift", "css", "js", "cjs", "mjs"];
const DOCUMENTS: [&str; 6] = [".md", "devbook", "userbook", "CHANGELOG", "README", "PLAN"];
const PLANS: [&str; 4] = ["PLAN", "doc/plans", "(plans/", "/plans/"];
const LANGUAGES: [&str; 2] = ["en", "ar"];

/// Çeviri dosyalarının durduğu yerler: hazır sözler, örnek uygulamanın yazıları ve hazır sözün
/// değiştirilmesini gösteren ders dosyaları.
/// The places of the translation files: the ready words, the texts of the example app and the
/// lesson files that show how a ready word is changed.
const TEXT_HOMES: [&str; 3] = [
    "src/turevia-messages/texts/",
    "src/examples/gallery/common/texts/",
    "tools/book/texts/words.",
];

/// Yazısı aynı, anlamı ayrı sözler: örnek uygulamanın sayfa adı ile akış ekranının bölüm başlığı.
/// Words with the same text and another meaning: a page name of the example app and the section
/// heading of the flow screen.
const OTHER_MEANING: [[&str; 2]; 1] = [["people", "flow_people"]];

/// Depodaki bir yazı dosyası.
/// A text file of the repository.
struct Text {
    path: String,
    text: String,
}

impl Text {
    fn ending(&self) -> &str {
        self.path.rsplit_once('.').map_or("", |(_, ending)| ending)
    }

    fn is_under(&self, places: &[&str]) -> bool {
        places.iter().any(|place| self.path.starts_with(place))
    }

    /// Koşula uyan satırlar, dosya adı ve satır numarasıyla.
    /// The lines that meet the condition, with the file name and the line number.
    fn lines<'a>(&'a self, wrong: impl Fn(&str) -> bool + 'a) -> impl Iterator<Item = String> + 'a {
        let lines = (1..).zip(self.text.lines());
        lines
            .filter(move |(_, line)| wrong(line))
            .map(|(number, line)| format!("{}:{number}: {}", self.path, line.trim()))
    }
}

/// Git'in izlediği ve yeni eklenen yazı dosyaları. Resim gibi yazı olmayan dosyalar atlanır.
/// The text files tracked by Git and the new ones. Files that are not text, such as images, are
/// passed over.
fn texts() -> Result<Vec<Text>, String> {
    let list = ["ls-files", "-z", "-co", "--exclude-standard"];
    let list = read(command("git").args(list))?;
    let texts = list.split('\0').filter_map(|path| {
        let text = fs::read_to_string(root().join(path)).ok()?;
        let path = path.to_owned();
        Some(Text { path, text })
    });
    Ok(texts.collect())
}

fn report(rule: &str, wrong: impl Iterator<Item = String>) -> Outcome {
    let wrong: Vec<String> = wrong.collect();
    if wrong.is_empty() {
        return Ok(());
    }
    Err(format!("{rule}:\n{}", wrong.join("\n")))
}

pub fn comments() -> Outcome {
    println!("> açıklamalar ve belgeler");
    let texts = texts()?;
    let code = || {
        texts
            .iter()
            .filter(|text| text.is_under(&["src/", "tools/"]))
    };
    report(
        "Kod açıklaması belgeye gönderme yapamaz",
        code().flat_map(|text| text.lines(|line| mentions_document(text.ending(), line))),
    )?;
    report(
        "Türkçe açıklamanın altında İngilizcesi yok",
        texts.iter().flat_map(|text| {
            let lines = one_language(text.ending(), &text.text);
            lines.map(|(number, line)| format!("{}:{number}: {line}", text.path))
        }),
    )?;
    report(
        "Emoji kullanılmaz",
        texts
            .iter()
            .flat_map(|text| text.lines(|line| line.contains(is_emoji))),
    )?;
    let files = || texts.iter().filter(|text| text.ending() == "ftl");
    report(
        "Çeviri dosyası yalnız hazır sözlerin ve örnek uygulamanın paketinde durur",
        files()
            .filter(|text| !text.is_under(&TEXT_HOMES))
            .map(|text| text.path.clone()),
    )?;
    let sets = files().filter(|text| text.is_under(&TEXT_HOMES[..2]));
    let sets = sets.map(|text| (text.path.as_str(), text.text.as_str()));
    report("Aynı söz iki kez çevrilmez", repeated(sets).into_iter())?;
    let books = [
        "README.md",
        "CONTRIBUTING.md",
        "SECURITY.md",
        "doc/devbook/",
        "doc/userbook/",
    ];
    let books = texts.iter().filter(|text| text.is_under(&books));
    report(
        "Kanonik belge iş planına gönderme yapamaz",
        books.flat_map(|text| text.lines(|line| PLANS.iter().any(|plan| line.contains(plan)))),
    )
}

/// Bütün dillerde aynı yazılan sözler. Dosyanın yolu `takım/dil.ftl` biçimindedir.
/// The words written the same in every language. The path of a file has the form
/// `set/language.ftl`.
fn repeated<'a>(files: impl Iterator<Item = (&'a str, &'a str)>) -> Vec<String> {
    let mut words: BTreeMap<(&str, &str), BTreeMap<&str, String>> = BTreeMap::new();
    for (path, text) in files {
        let (set, language) = path.rsplit_once('/').unwrap_or(("", path));
        for (key, value) in entries(text) {
            words.entry((set, key)).or_default().insert(language, value);
        }
    }
    let mut same: BTreeMap<&BTreeMap<&str, String>, Vec<(&str, &str)>> = BTreeMap::new();
    for (name, texts) in &words {
        same.entry(texts).or_default().push(*name);
    }
    let other = |names: &[(&str, &str)]| {
        let allowed = |pair: &[&str; 2]| names.iter().all(|(_, key)| pair.contains(key));
        OTHER_MEANING.iter().any(allowed)
    };
    let named = |names: Vec<(&str, &str)>| {
        let names: Vec<String> = names
            .iter()
            .map(|(set, key)| format!("{set}: {key}"))
            .collect();
        names.join(", ")
    };
    let twice = same.into_values().filter(|names| names.len() > 1);
    twice.filter(|names| !other(names)).map(named).collect()
}

/// Çeviri dosyasındaki sözler: anahtar ve yazı. Alt satırlara yayılan yazı tek parça okunur.
/// The words of a translation file: the key and the text. A text that runs over several lines is
/// read as one piece.
fn entries(text: &str) -> Vec<(&str, String)> {
    let mut entries: Vec<(&str, String)> = Vec::new();
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        if line.starts_with(' ') {
            if let Some((_, value)) = entries.last_mut() {
                value.push('\n');
                value.push_str(line.trim());
            }
        } else if let Some((key, value)) = line.split_once('=') {
            entries.push((key.trim(), value.trim().to_owned()));
        }
    }
    entries
}

/// Kod açıklaması tek başına okunur; belge adı geçmez.
/// A code comment is read on its own; it names no document.
fn mentions_document(ending: &str, line: &str) -> bool {
    let comment = if SLASH.contains(&ending) {
        line.split_once("//").map(|(_, comment)| comment)
    } else if HASH.contains(&ending) {
        line.trim_start().strip_prefix('#')
    } else {
        None
    };
    comment.is_some_and(|comment| {
        DOCUMENTS.iter().any(|name| {
            let mut ends = comment.match_indices(name).map(|(at, _)| at + name.len());
            ends.any(|end| !comment[end..].starts_with(|next: char| next.is_ascii_alphabetic()))
        })
    })
}

fn is_emoji(letter: char) -> bool {
    matches!(letter, '\u{1F000}'..='\u{1FFFF}' | '\u{2600}'..='\u{27BF}' | '\u{FE0F}')
}

/// Türkçe harf geçen bir açıklamanın altında İngilizcesi de bulunur. Bitişik açıklama satırlarının
/// hepsinde Türkçe harf varsa İngilizcesi unutulmuştur; ilk satırı ve numarası verilir.
/// A comment with Turkish letters also has its English below it. If every adjoining comment line
/// has Turkish letters, the English was forgotten; its first line and number are given.
fn one_language<'a>(ending: &str, text: &'a str) -> impl Iterator<Item = (usize, &'a str)> {
    let words = |line: &'a str| {
        if HASH.contains(&ending) {
            line.trim_start().strip_prefix('#').map(str::trim)
        } else if SLASH.contains(&ending) || ending == "xml" {
            slash_words(line)
        } else {
            None
        }
    };
    let mut wrong = Vec::new();
    let mut first = None;
    let mut english = false;
    // Sondaki boş satır son açıklamayı da kapatır.
    // The empty line at the end closes the last comment too.
    for (number, line) in (1..).zip(text.lines().chain([""])) {
        match words(line).filter(|words| !words.is_empty()) {
            None => {
                wrong.extend(first.take().filter(|_| !english));
                english = false;
            }
            Some(words) if words.replace("Türkiye", "").contains(is_turkish) => {
                first.get_or_insert((number, words));
            }
            Some(_) => english = true,
        }
    }
    wrong.into_iter()
}

fn is_turkish(letter: char) -> bool {
    "çğıöşüÇĞİÖŞÜ".contains(letter)
}

/// Satır bir açıklamaysa işaretlerinden arınmış sözleri.
/// The words of a line without its signs, if the line is a comment.
fn slash_words(line: &str) -> Option<&str> {
    let line = line.trim();
    let words = if let Some(words) = line.strip_prefix("//") {
        words.strip_prefix(['/', '!']).unwrap_or(words)
    } else if line.starts_with("/*") {
        line[1..].trim_start_matches('*')
    } else if let Some(words) = line.strip_prefix("<!--") {
        words
    } else {
        let words = line.strip_prefix('*')?;
        if !words.is_empty() && !words.starts_with([' ', '\t', '/']) {
            return None;
        }
        words.strip_prefix('/').unwrap_or(words)
    };
    Some(words.trim())
}

/// Üç dilin kitabında aynı sayfalar ve aynı kod bulunur, içindekiler bütün sayfaları aynı sırayla
/// verir; çevirisi veya içindekilere yazılması unutulan sayfa burada görünür. Koddaki açıklamalar
/// sayfanın dilindedir, karşılaştırmaya girmez.
/// The book has the same pages and the same code in all three languages, and the contents list all
/// pages in the same order; a page left untranslated or out of the contents shows up here. The
/// comments in the code are in the language of the page and are left out of the comparison.
pub fn book() -> Outcome {
    println!("> üç dilin kitabı");
    let turkish = pages("tr")?;
    let order = contents(&turkish);
    let mut listed = order.clone();
    listed.push(CONTENTS);
    listed.sort_unstable();
    if !turkish.iter().map(|(name, _)| name).eq(&listed) {
        return Err(format!(
            "doc/userbook/tr/{CONTENTS} kitabın bütün sayfalarını bir kez yazmıyor"
        ));
    }
    for language in LANGUAGES {
        let book = pages(language)?;
        let names = |pages: &[(String, String)]| -> Vec<String> {
            pages.iter().map(|(name, _)| name.clone()).collect()
        };
        if names(&book) != names(&turkish) {
            return Err(format!(
                "doc/userbook/{language} sayfaları Türkçe kitapla aynı değil"
            ));
        }
        if contents(&book) != order {
            return Err(format!(
                "doc/userbook/{language}/{CONTENTS} sırası Türkçe kitapla aynı değil"
            ));
        }
        for ((name, text), (_, original)) in book.iter().zip(&turkish) {
            if code(text) != code(original) {
                return Err(format!(
                    "doc/userbook/{language}/{name} örnekleri Türkçe kitapla aynı değil"
                ));
            }
        }
    }
    Ok(())
}

const CONTENTS: &str = "SUMMARY.md";

/// İçindekilerdeki sayfalar, sırasıyla.
/// The pages in the contents, in order.
fn contents(book: &[(String, String)]) -> Vec<&str> {
    let page = book.iter().find(|(name, _)| name == CONTENTS);
    let links = page.map_or("", |(_, text)| text).split("](").skip(1);
    links
        .filter_map(|link| Some(link.split_once(')')?.0))
        .collect()
}

const LANGUAGE_TAGS: [&str; 4] = ["rust", "kotlin", "swift", "js"];

/// Kitabın bir dildeki sayfaları, adı ve yazısıyla.
/// The pages of the book in one language, with name and text.
pub fn pages(language: &str) -> Result<Vec<(String, String)>, String> {
    let folder = root().join("doc/userbook").join(language);
    let problem = |error| format!("{} okunamadı: {error}", folder.display());
    let mut pages = Vec::new();
    for page in fs::read_dir(&folder).map_err(problem)? {
        let page = page.map_err(problem)?;
        let name = page.file_name().to_string_lossy().into_owned();
        pages.push((name, fs::read_to_string(page.path()).map_err(problem)?));
    }
    pages.sort();
    Ok(pages)
}

/// Sayfadaki kod örnekleri; dili ve kodu birlikte.
/// The code examples of a page; the language together with the code.
pub fn blocks<'a>(page: &'a str, languages: &'a [&str]) -> impl Iterator<Item = &'a str> {
    page.split("\n```").skip(1).step_by(2).filter(|block| {
        let tag = block.lines().next().unwrap_or_default();
        languages.iter().any(|language| tag.starts_with(language))
    })
}

/// Sayfadaki kodun satırları, açıklama satırları olmadan.
/// The lines of the code on a page, without the comment lines.
fn code(page: &str) -> Vec<&str> {
    blocks(page, &LANGUAGE_TAGS)
        .flat_map(str::lines)
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn forgotten(ending: &str, text: &str) -> Vec<usize> {
        one_language(ending, text)
            .map(|(number, _)| number)
            .collect()
    }

    /// Neyi: İngilizcesi yazılmamış açıklamanın bulunması. Niçin: iki dil kuralı gözle denetlenirse
    /// unutulur. Nasıl: her dosya türünün açıklama biçimi, eşli ve eşsiz örneklerle verilir.
    /// What: a comment without its English is found. Why: a rule about two languages is forgotten
    /// if it is checked by eye. How: the comment form of every file kind is given with and without
    /// its pair.
    #[test]
    fn a_comment_without_its_english_is_found() {
        assert!(forgotten("rs", "// Önce açılır.\n// Opened first.\nlet a = 1;").is_empty());
        assert_eq!(
            forgotten("rs", "let a = 1;\n    /// Önce açılır.\nfn b() {}"),
            [2]
        );
        assert_eq!(
            forgotten("css", "/* Köşe */\n.a {}\n/* Köşe\n * Corner\n */"),
            [1]
        );
        assert_eq!(forgotten("toml", "# Köşe\n#\n# Corner"), [1]);
        assert_eq!(forgotten("xml", "<!-- Köşe -->"), [1]);
        assert!(forgotten("rs", "// Türkiye\nlet köşe = 1;").is_empty());
        assert!(forgotten("md", "# Köşe").is_empty());
    }

    /// Neyi: iki kez çevrilmiş sözün bulunması. Niçin: aynı söz iki dosyada durursa çevirileri
    /// zamanla ayrışır. Nasıl: bütün dillerde aynı yazılan, bir dilde ayrılan ve anlamı ayrı sayılan
    /// sözler verilir.
    /// What: a word translated twice is found. Why: when the same word stands in two files, its
    /// translations drift apart over time. How: words written the same in every language, words
    /// that differ in one language and words counted as another meaning are given.
    #[test]
    fn a_word_translated_twice_is_found() {
        let rows = [
            "{ $n ->\n   *[other] { $n } satır\n}",
            "{ $n ->\n   *[other] { $n } rows\n}",
        ];
        let ready = [
            format!(
                "# Sözler\nsave = Kaydet\nflow_people = Kişiler\ncount = {}",
                rows[0]
            ),
            format!(
                "# Words\nsave = Save\nflow_people = People\ncount = {}",
                rows[1]
            ),
        ];
        let app = [
            format!(
                "keep = Kaydet\nopen = Aç\npeople = Kişiler\nrows = {}",
                rows[0]
            ),
            format!(
                "keep = Save\nopen = Open\npeople = People\nrows = {}",
                rows[1]
            ),
        ];
        let files = [
            ("ready/tr.ftl", ready[0].as_str()),
            ("ready/en.ftl", ready[1].as_str()),
            ("app/tr.ftl", app[0].as_str()),
            ("app/en.ftl", app[1].as_str()),
        ];
        assert_eq!(
            repeated(files.into_iter()),
            ["app: keep, ready: save", "app: rows, ready: count"]
        );
        let apart = [
            ("ready/tr.ftl", "save = Kaydet"),
            ("ready/en.ftl", "save = Save"),
            ("app/tr.ftl", "keep = Kaydet"),
            ("app/en.ftl", "keep = Keep"),
        ];
        assert!(repeated(apart.into_iter()).is_empty());
    }

    /// Neyi: açıklamada anılan belgenin bulunması. Niçin: belge taşınınca koddaki gönderme sessizce
    /// eskir. Nasıl: belge adı olan ve yalnız benzeyen satırlar verilir.
    /// What: a document named in a comment is found. Why: when the document moves, the mention in
    /// the code grows old silently. How: lines with a document name and lines that only look like
    /// one are given.
    #[test]
    fn a_document_named_in_a_comment_is_found() {
        // İşaret burada birleşir; yoksa kural bu dosyanın kendisinde yanlış bulurdu.
        // The sign is joined here; otherwise the rule would find a fault in this very file.
        let comment = |words: &str| format!("let a = 1; /{} {words}", '/');
        assert!(mentions_document("rs", &comment("README anlatır")));
        assert!(mentions_document("toml", "# doc/devbook/a.md"));
        assert!(!mentions_document("toml", "readme = \"README.md\""));
        assert!(!mentions_document("rs", &comment("PLANET, a.mdx")));
    }

    /// Neyi: emojinin ok, para işareti ve harflerden ayrılması. Niçin: kural geniş tutulursa
    /// kullanılması gereken işaretleri de yasaklar. Nasıl: üç emoji ve izin verilen işaretler ayrı
    /// ayrı denenir.
    /// What: emoji are told from arrows, money signs and letters. Why: a rule that is too wide
    /// would also forbid signs that are needed. How: three emoji and the allowed signs are tried
    /// separately.
    #[test]
    fn emoji_are_told_from_arrows_and_letters() {
        assert!("\u{1F600}\u{2705}\u{2600}".chars().all(is_emoji));
        assert!(!"→ ₺ ş ع · —".contains(is_emoji));
    }

    /// Neyi: belgedeki kod örneklerinin dile göre ayrılması. Niçin: düz yazı kod sanılırsa denetim
    /// boşuna hata verir, kod atlanırsa hata gizlenir. Nasıl: üç dilde örnek taşıyan bir sayfadan
    /// ikisi istenir.
    /// What: code examples of a document are picked by language. Why: if plain text is taken for
    /// code the check fails for nothing, and if code is skipped a fault stays hidden. How: two
    /// languages are asked for from a page that holds three.
    #[test]
    fn code_examples_are_picked_by_language() {
        let page =
            "a\n\n```rust\nlet a = 1;\n```\n\n```text\nb\n```\n\n```kotlin\nval c = 1\n```\n";
        let found: Vec<_> = blocks(page, &["rust", "kotlin"]).collect();
        assert_eq!(found, ["rust\nlet a = 1;", "kotlin\nval c = 1"]);
    }

    /// Neyi: açıklaması çevrilen kodun aynı, kendisi değişen kodun ayrı sayılması. Niçin: her dilin
    /// sayfası açıklamayı kendi dilinde verir, kod ise ayrışmamalıdır. Nasıl: yalnız açıklaması ve
    /// yalnız kodu değişen iki sayfa verilir.
    /// What: code with a translated comment counts as the same, changed code as different. Why: the
    /// page of each language comments in its own language, but the code must not drift apart. How:
    /// one page with only the comment changed and one with only the code changed are given.
    #[test]
    fn comments_are_left_out_when_code_is_compared() {
        let turkish = "a\n\n```rust\n    // Sayı.\nlet a = 1;\n```\n";
        assert_eq!(code(turkish), code(&turkish.replace("Sayı", "Number")));
        assert_ne!(code(turkish), code(&turkish.replace("= 1", "= 2")));
    }
}
