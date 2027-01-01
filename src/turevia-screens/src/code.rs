//! Kodun renklenen parçaları.\
//! The colored parts of code.

use std::ops::Range;

/// Kodun dili.\
/// The language of the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    /// Renklenmeyen yazı.\
    /// Text that is not colored.
    #[default]
    Plain,
    /// SQL.
    Sql,
    /// JSON.
    Json,
    /// Rust.
    Rust,
}

/// Renklenen parçanın türü.\
/// The kind of a colored part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodePart {
    /// Dilin kendi sözcüğü.\
    /// A word of the language itself.
    Keyword,
    /// Tırnak içindeki yazı.\
    /// A text in quotes.
    Text,
    /// Sayı.\
    /// A number.
    Number,
    /// Açıklama.\
    /// A comment.
    Comment,
}

/// Dilin parçalarını ayıran kurallar. Sözcükler sıralıdır.\
/// The rules that split the parts of a language. The words are sorted.
struct Rules {
    words: &'static [&'static str],
    any_case: bool,
    line: Option<&'static str>,
    block: Option<(&'static str, &'static str)>,
    quote: char,
    /// Tırnağın önünde ters çizgi varsa metin sürer mi?\
    /// Does the text go on if there is a backslash before the quote?
    escapes: bool,
    /// Metin satır sonunu aşar mı?\
    /// Does a text go past the end of the line?
    long: bool,
    /// Bu tırnağın içi, renklenmeyen bir addır.\
    /// Between these quotes is a name that is not colored.
    name: Option<char>,
}

const SQL: Rules = Rules {
    words: &[
        "add",
        "all",
        "alter",
        "and",
        "any",
        "as",
        "asc",
        "begin",
        "between",
        "by",
        "case",
        "cast",
        "check",
        "column",
        "commit",
        "constraint",
        "create",
        "cross",
        "default",
        "delete",
        "desc",
        "distinct",
        "drop",
        "else",
        "end",
        "except",
        "exists",
        "false",
        "fetch",
        "first",
        "for",
        "foreign",
        "from",
        "full",
        "function",
        "grant",
        "group",
        "having",
        "if",
        "in",
        "index",
        "inner",
        "insert",
        "intersect",
        "into",
        "is",
        "join",
        "key",
        "last",
        "left",
        "like",
        "limit",
        "not",
        "null",
        "offset",
        "on",
        "or",
        "order",
        "outer",
        "over",
        "partition",
        "primary",
        "references",
        "returning",
        "revoke",
        "right",
        "rollback",
        "row",
        "rows",
        "select",
        "set",
        "table",
        "then",
        "to",
        "trigger",
        "true",
        "truncate",
        "union",
        "unique",
        "update",
        "using",
        "values",
        "view",
        "when",
        "where",
        "with",
    ],
    any_case: true,
    line: Some("--"),
    block: Some(("/*", "*/")),
    quote: '\'',
    escapes: false,
    long: true,
    name: Some('"'),
};

const JSON: Rules = Rules {
    words: &["false", "null", "true"],
    any_case: false,
    line: None,
    block: None,
    quote: '"',
    escapes: true,
    long: false,
    name: None,
};

const RUST: Rules = Rules {
    words: &[
        "Self", "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else",
        "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
        "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait",
        "true", "type", "unsafe", "use", "where", "while",
    ],
    any_case: false,
    line: Some("//"),
    block: Some(("/*", "*/")),
    quote: '"',
    escapes: true,
    long: true,
    name: None,
};

impl Language {
    const fn rules(self) -> Option<&'static Rules> {
        match self {
            Self::Plain => None,
            Self::Sql => Some(&SQL),
            Self::Json => Some(&JSON),
            Self::Rust => Some(&RUST),
        }
    }
}

/// Satır başında süren parça.\
/// The part that goes on at the start of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Inside {
    Nothing,
    Comment,
    Text,
}

/// Satırları sırayla parçalara ayırır; önceki satırdan süren metni ve açıklamayı unutmaz.\
/// Splits the lines into parts one after another; it remembers a text or a comment that goes on
/// from the line before.
///
/// ```
/// use turevia_screens::{CodeLines, CodePart, Language};
///
/// let mut lines = CodeLines::new(Language::Sql);
/// assert_eq!(lines.next("select 1"), [(0..6, CodePart::Keyword), (7..8, CodePart::Number)]);
/// ```
#[derive(Debug, Clone)]
pub struct CodeLines {
    language: Language,
    /// Her satırın başında süren parça; sonuncusu sıradaki satırındır.\
    /// What goes on at the start of every line; the last one is of the next line.
    starts: Vec<Inside>,
}

impl CodeLines {
    /// İlk satırdan başlar.\
    /// Starts from the first line.
    #[must_use]
    pub fn new(language: Language) -> Self {
        Self {
            language,
            starts: vec![Inside::Nothing],
        }
    }

    /// Sıradaki satırın numarası, sıfırdan başlayarak.\
    /// The number of the next line, starting from zero.
    #[must_use]
    pub fn at(&self) -> usize {
        self.starts.len() - 1
    }

    /// Değişen satıra döner; ondan öncekiler yeniden ayrılmaz.\
    /// Goes back to a changed line; those before it are not split again.
    pub fn back_to(&mut self, line: usize) {
        self.starts.truncate(line + 1);
    }

    /// Sıradaki satırın renklenen parçaları, bayt olarak yerleriyle.\
    /// The colored parts of the next line with their places in bytes.
    pub fn next(&mut self, line: &str) -> Vec<(Range<usize>, CodePart)> {
        let inside = self.starts.last().copied().unwrap_or(Inside::Nothing);
        let (parts, inside) = match self.language.rules() {
            Some(rules) => rules.split(line, inside),
            None => (Vec::new(), inside),
        };
        self.starts.push(inside);
        parts
    }
}

impl Rules {
    fn split(&self, line: &str, mut inside: Inside) -> (Vec<(Range<usize>, CodePart)>, Inside) {
        let mut parts: Vec<(Range<usize>, CodePart)> = Vec::new();
        let mut at = 0;
        while at < line.len() {
            let (length, part) = self.next(&line[at..], &mut inside);
            if let Some(part) = part {
                match parts.last_mut() {
                    Some((range, last)) if *last == part && range.end == at => {
                        range.end = at + length;
                    }
                    _ => parts.push((at..at + length, part)),
                }
            }
            at += length;
        }
        if inside == Inside::Text && !self.long {
            inside = Inside::Nothing;
        }
        (parts, inside)
    }

    /// Baştaki parçanın boyu ve türü.\
    /// The length and the kind of the part at the start.
    fn next(&self, rest: &str, inside: &mut Inside) -> (usize, Option<CodePart>) {
        match inside {
            Inside::Comment => {
                let end = self.block.and_then(|(_, close)| {
                    let end = rest.find(close)?;
                    Some(end + close.len())
                });
                if end.is_some() {
                    *inside = Inside::Nothing;
                }
                return (end.unwrap_or(rest.len()), Some(CodePart::Comment));
            }
            Inside::Text => {
                let end = self.text_end(rest);
                if end.is_some() {
                    *inside = Inside::Nothing;
                }
                return (end.unwrap_or(rest.len()), Some(CodePart::Text));
            }
            Inside::Nothing => {}
        }
        let next = rest.chars().next().unwrap_or(' ');
        let is_word = |letter: char| letter.is_alphanumeric() || letter == '_';
        let run = |keep: &dyn Fn(char) -> bool| {
            let end = rest.find(|letter| !keep(letter));
            end.unwrap_or(rest.len())
        };
        if self.line.is_some_and(|line| rest.starts_with(line)) {
            return (rest.len(), Some(CodePart::Comment));
        }
        if let Some((open, _)) = self.block.filter(|(open, _)| rest.starts_with(open)) {
            *inside = Inside::Comment;
            return (open.len(), Some(CodePart::Comment));
        }
        if next == self.quote {
            *inside = Inside::Text;
            return (next.len_utf8(), Some(CodePart::Text));
        }
        if self.name == Some(next) {
            let end = rest[1..].find(next);
            return (end.map_or(rest.len(), |end| end + 2), None);
        }
        if next.is_ascii_digit() {
            let number = |letter: char| is_word(letter) || letter == '.';
            return (run(&number), Some(CodePart::Number));
        }
        if is_word(next) {
            let length = run(&is_word);
            let word = &rest[..length];
            let known = if self.any_case {
                let word = word.to_ascii_lowercase();
                self.words.binary_search(&&*word).is_ok()
            } else {
                self.words.binary_search(&word).is_ok()
            };
            return (length, known.then_some(CodePart::Keyword));
        }
        (next.len_utf8(), None)
    }

    /// Metni bitiren tırnağın sonu. SQL'de yan yana iki tırnak metni bitirmez; metin hemen yeniden
    /// başladığı için aynı renkte sürer.\
    /// The end of the quote that ends the text. In SQL two quotes side by side do not end it; the
    /// text begins again at once, so it goes on in the same color.
    fn text_end(&self, rest: &str) -> Option<usize> {
        let mut escaped = false;
        for (at, letter) in rest.char_indices() {
            if escaped {
                escaped = false;
            } else if self.escapes && letter == '\\' {
                escaped = true;
            } else if letter == self.quote {
                return Some(at + letter.len_utf8());
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::CodePart::{Comment, Keyword, Number, Text};
    use super::*;

    fn parts<'a>(lines: &mut CodeLines, line: &'a str) -> Vec<(&'a str, CodePart)> {
        let parts = lines.next(line).into_iter();
        parts.map(|(range, part)| (&line[range], part)).collect()
    }

    /// Sözcük listeleri ikili aramayla bakıldığı için sırasız bir sözcük hiç renklenmezdi;
    /// listelerin sıralı olduğunu doğrular.
    /// The word lists are looked up with a binary search, so a word out of order would never be
    /// colored; checks that the lists are sorted.
    #[test]
    fn words_are_sorted() {
        for rules in [SQL, JSON, RUST] {
            assert!(rules.words.is_sorted());
        }
    }

    /// Kullanıcı kodu renginden okur. Her dilde sözcüğün, metnin, sayının ve açıklamanın
    /// ayrıldığını, tırnak içindeki adın renklenmediğini örnek satırlarla sınar.
    /// The user reads code by its colors. Tries with sample lines that words, texts, numbers and
    /// comments are told apart in every language and that a name in quotes is not colored.
    #[test]
    fn every_language_is_split_by_its_own_rules() {
        let mut sql = CodeLines::new(Language::Sql);
        assert_eq!(
            parts(&mut sql, "SELECT ad, 12.5 FROM kişi -- hepsi"),
            [
                ("SELECT", Keyword),
                ("12.5", Number),
                ("FROM", Keyword),
                ("-- hepsi", Comment)
            ]
        );
        assert_eq!(
            parts(&mut sql, "'Ali''nin' \"select\" a1"),
            [("'Ali''nin'", Text)]
        );
        let mut json = CodeLines::new(Language::Json);
        assert_eq!(
            parts(&mut json, r#"{"a\"b": null, "c": 2}"#),
            [
                (r#""a\"b""#, Text),
                ("null", Keyword),
                ("\"c\"", Text),
                ("2", Number)
            ]
        );
        let mut rust = CodeLines::new(Language::Rust);
        assert_eq!(
            parts(&mut rust, "let selfish = Self; // son"),
            [("let", Keyword), ("Self", Keyword), ("// son", Comment)]
        );
        assert_eq!(parts(&mut CodeLines::new(Language::Plain), "let 1"), []);
    }

    /// Birkaç satır süren açıklama ve metin her satırında renkli olmalı, kapanınca bitmelidir.
    /// JSON'da kapanmamış tırnak alttaki satırları boyamamalıdır. Satırları sırayla verip bakar.
    /// A comment or a text over several lines has to be colored on every line and end when it is
    /// closed. In JSON a quote left open must not paint the lines below. Gives the lines in order
    /// and looks.
    #[test]
    fn a_part_goes_on_to_the_next_line_only_where_the_language_allows() {
        let mut sql = CodeLines::new(Language::Sql);
        assert_eq!(
            parts(&mut sql, "1 /* uzun"),
            [("1", Number), ("/* uzun", Comment)]
        );
        assert_eq!(
            parts(&mut sql, "not */ not 'açık"),
            [("not */", Comment), ("not", Keyword), ("'açık", Text)]
        );
        assert_eq!(parts(&mut sql, "select"), [("select", Text)]);
        let mut json = CodeLines::new(Language::Json);
        json.next("\"açık");
        assert_eq!(parts(&mut json, "true"), [("true", Keyword)]);
    }

    /// Değişen satıra dönülünce ondan sonrakiler yeni duruma göre ayrılmalıdır: açıklamanın başı
    /// silinince alttaki sözcük yeniden renklenir.
    /// After going back to a changed line, those after it have to be split by the new state: when
    /// the start of a comment is deleted, the word below is colored again.
    #[test]
    fn going_back_forgets_what_the_changed_line_began() {
        let mut lines = CodeLines::new(Language::Sql);
        lines.next("/* a");
        assert_eq!(parts(&mut lines, "select"), [("select", Comment)]);
        assert_eq!(lines.at(), 2);
        lines.back_to(0);
        assert_eq!(lines.at(), 0);
        lines.next("a");
        assert_eq!(parts(&mut lines, "select"), [("select", Keyword)]);
    }
}
