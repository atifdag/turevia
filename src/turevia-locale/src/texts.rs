//! Çeviri dosyaları.\
//! Translation files.

use std::sync::{PoisonError, RwLock};

use crate::Locale;

/// Çeviri dosyalarından gelen yazılar. [`texts!`](crate::texts!) kurar.\
/// Texts that come from translation files. [`texts!`](crate::texts!) sets them up.
pub trait Texts: Sized + 'static {
    /// Dillerin kısa adları ve yazıları, dosyaların sırasıyla.\
    /// The short names of the languages and their texts, in the order of the files.
    const ALL: &'static [(&'static str, Self)];

    /// Uygulamanın değiştirdiği veya eklediği diller.\
    /// The languages the app has changed or added.
    #[doc(hidden)]
    fn own() -> &'static RwLock<&'static [(&'static str, Self)]>;

    /// Yazıların anahtarları ve kendileri.\
    /// The keys of the texts and the texts themselves.
    fn named(&self) -> Vec<(&'static str, &'static str)>;

    /// Dilin yazıları. O dil yoksa İngilizce, o da yoksa ilk dil kullanılır.\
    /// The texts of the language. If that language is missing English is used, and if that is
    /// missing too, the first language.
    #[must_use]
    fn of(locale: &Locale) -> &'static Self {
        let own: &'static [_] = *Self::own().read().unwrap_or_else(PoisonError::into_inner);
        let find = |id: &str| own.iter().chain(Self::ALL).find(|(one, _)| *one == id);
        let (_, texts) = find(locale.id)
            .or_else(|| find(Locale::ENGLISH.id))
            .unwrap_or(&Self::ALL[0]);
        texts
    }
}

/// Çeviri dosyalarını derlenirken okur ve her yazıyı bir alan yapar.\
/// Reads the translation files at compile time and turns every text into a field.
///
/// Dosyalar Fluent biçimindedir (`.ftl`): `anahtar = yazı`. Yolu paketin klasöründen başlar. Bir
/// dilde eksik veya fazla yazı derlemeyi durdurur. İçinde `{ $ad }` bulunan yazı
/// [`fill`](crate::fill) ile doldurulur.\
/// The files are in Fluent form (`.ftl`): `key = text`. The path starts from the package's folder.
/// A missing or extra text in a language stops the build. A text containing `{ $name }` is filled
/// with [`fill`](crate::fill).
///
/// ```ignore
/// turevia_locale::texts! {
///     /// Uygulamanın yazıları.
///     pub struct ShopTexts { basket, price }
///     "tr" = "texts/tr.ftl",
///     "en" = "texts/en.ftl",
/// }
///
/// let title = ShopTexts::of(&locale).basket;
/// ```
#[macro_export]
macro_rules! texts {
    (
        $(#[$about:meta])*
        $see:vis struct $name:ident { $($(#[$doc:meta])* $key:ident),+ $(,)? }
        $($id:literal = $file:literal),+ $(,)?
    ) => {
        $(#[$about])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $see struct $name {
            $($(#[$doc])* pub $key: &'static str,)+
        }

        #[allow(dead_code)]
        impl $name {
            /// Dilin yazıları. O dil yoksa İngilizce, o da yoksa ilk dil kullanılır.\
            /// The texts of the language. If that language is missing English is used, and if that
            /// is missing too, the first language.
            #[must_use]
            $see fn of(locale: &$crate::Locale) -> &'static Self {
                <Self as $crate::Texts>::of(locale)
            }

            const fn read(file: &'static str, extra: &str) -> Self {
                const COUNT: usize = [$(stringify!($key)),+].len();
                let entries = $crate::read_texts::<COUNT>(file, extra);
                let mut next = 0;
                Self {
                    $($key: $crate::find_text(
                        &entries,
                        &mut next,
                        stringify!($key),
                        concat!("çeviri dosyasında `", stringify!($key), "` yazısı yok veya boş"),
                    ),)+
                }
            }

            /// Yazıları çeviri dosyasındakilerle değiştirir. Dosyada yalnız değişen satırlar
            /// bulunur; bilinmeyen anahtar derlemeyi durdurur.\
            /// Replaces the texts with those in the translation file. The file holds only the lines
            /// that change; an unknown key stops the build.
            #[must_use]
            $see const fn with(self, file: &'static str) -> Self {
                const KEYS: &[&str] = &[$(stringify!($key)),+];
                let entries = $crate::read_texts::<{ KEYS.len() }>(
                    file,
                    "dosyada fazla veya yinelenen yazı var",
                );
                $crate::check_known(&entries, KEYS);
                let mut next = 0;
                Self {
                    $($key: $crate::text_or(&entries, &mut next, stringify!($key), self.$key),)+
                }
            }

            /// Verilen dillerin yazılarını programın her yerinde değiştirir veya ekler. Program
            /// açılırken bir kez çağrılır.\
            /// Replaces or adds the texts of the given languages everywhere in the program. It is
            /// called once, when the program starts.
            $see fn replace(texts: &'static [(&'static str, Self)]) {
                *<Self as $crate::Texts>::own()
                    .write()
                    .unwrap_or_else(|error| error.into_inner()) = texts;
            }
        }

        impl $crate::Texts for $name {
            const ALL: &'static [(&'static str, Self)] = &[$((
                $id,
                // Her dil ayrı hesaplanır; derleyici uzun süren tek bir hesabı durdurur.
                // Every language is computed separately; the compiler stops one long computation.
                const {
                    Self::read(
                        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $file)),
                        concat!($file, " dosyasında fazla veya yinelenen yazı var"),
                    )
                },
            )),+];

            fn own() -> &'static std::sync::RwLock<&'static [(&'static str, Self)]> {
                static OWN: std::sync::RwLock<&[(&str, $name)]> = std::sync::RwLock::new(&[]);
                &OWN
            }

            fn named(&self) -> Vec<(&'static str, &'static str)> {
                vec![$((stringify!($key), self.$key)),+]
            }
        }
    };
}

/// Dosyadaki bir yazının anahtarı ve kendisi.\
/// The key of a text in the file, and the text itself.
type Entry = (&'static str, &'static str);

/// Dosyayı bir kez okur; her anahtar için baştan okumak derlemeyi yavaşlatırdı. Yazılar `N`
/// sayısından çoksa derleme `extra` ile durur, azsa kalan yerler boştur.\
/// Reads the file once; reading it again for every key would slow the build down. If there are more
/// than `N` texts the build stops with `extra`; if there are fewer, the remaining places are empty.
#[doc(hidden)]
#[must_use]
pub const fn read_texts<const N: usize>(file: &'static str, extra: &str) -> [Entry; N] {
    let mut entries = [("", ""); N];
    let (mut rest, mut count) = (file, 0);
    while let Some((name, text, after)) = entry(rest) {
        if count == N {
            panic!("{}", extra)
        }
        entries[count] = (name, text);
        count += 1;
        rest = after;
    }
    entries
}

/// `texts!` için: anahtarın yazısı. Yoksa derleme `missing` ile durur.\
/// For `texts!`: the text of the key. If it is missing, the build stops with `missing`.
#[doc(hidden)]
#[must_use]
pub const fn find_text(
    entries: &[Entry],
    next: &mut usize,
    key: &str,
    missing: &str,
) -> &'static str {
    match lookup(entries, next, key) {
        Some(text) if !text.is_empty() => text,
        _ => panic!("{}", missing),
    }
}

/// `with` için: anahtarın yazısı, dosyada yoksa eskisi.\
/// For `with`: the text of the key, or the old one if the file does not have it.
#[doc(hidden)]
#[must_use]
pub const fn text_or(
    entries: &[Entry],
    next: &mut usize,
    key: &str,
    old: &'static str,
) -> &'static str {
    match lookup(entries, next, key) {
        Some(text) if !text.is_empty() => text,
        _ => old,
    }
}

/// `with` için: dosyada bilinmeyen anahtar varsa derleme onun adıyla durur.\
/// For `with`: if the file has an unknown key, the build stops with its name.
#[doc(hidden)]
pub const fn check_known(entries: &[Entry], keys: &[&str]) {
    let mut index = 0;
    while index < entries.len() && !entries[index].0.is_empty() {
        let mut at = 0;
        while at < keys.len() && !same(entries[index].0, keys[at]) {
            at += 1;
        }
        if at == keys.len() {
            panic!("{}", entries[index].0)
        }
        index += 1;
    }
}

/// Aramaya son bulunandan sonraki yazıdan başlar: dosya alanların sırasındaysa her yazı ilk bakışta
/// bulunur. Dosyanın bittiği yerden sonraki boş yerlere bakmaz; yalnız birkaç yazıyı değiştiren dosyada
/// derleme böylece kısa sürer.\
/// Starts looking at the text after the one found last: if the file is in the order of the fields,
/// every text is found at the first look. It does not look at the empty places after the end of the file,
/// which keeps the build short for a file that changes only a few texts.
const fn lookup(entries: &[Entry], next: &mut usize, key: &str) -> Option<&'static str> {
    let start = *next;
    let mut at = start;
    while at < entries.len() && !entries[at].0.is_empty() {
        if same(entries[at].0, key) {
            *next = at + 1;
            return Some(entries[at].1);
        }
        at += 1;
    }
    at = 0;
    while at < start {
        if same(entries[at].0, key) {
            *next = at + 1;
            return Some(entries[at].1);
        }
        at += 1;
    }
    None
}

/// İlk yazının anahtarı, kendisi ve dosyanın kalanı. Boş satırı ve açıklamayı atlar.\
/// The key of the first text, the text itself and the rest of the file. Skips empty lines and
/// comments.
const fn entry(file: &'static str) -> Option<(&'static str, &'static str, &'static str)> {
    let mut rest = file;
    while !rest.is_empty() {
        let (line, after) = cut(rest, b'\n');
        if line.trim_ascii().is_empty() || line.as_bytes()[0] == b'#' {
            rest = after;
            continue;
        }
        let (name, from) = cut(rest, b'=');
        let name = name.trim_ascii();
        let length = value_length(from);
        let (text, after) = from.split_at(length);
        let text = text.trim_ascii();
        check_value(name, text);
        return Some((name, text, after));
    }
    None
}

/// Yazının dosyadaki uzunluğu: girintili satırlar ve `{ }` içindeki satırlar ona aittir.\
/// The length of the text in the file: indented lines and the lines inside `{ }` belong to it.
const fn value_length(from: &str) -> usize {
    let bytes = from.as_bytes();
    let (mut at, mut depth) = (0, 0);
    while at < bytes.len() {
        match bytes[at] {
            b'{' => depth += 1,
            b'}' if depth > 0 => depth -= 1,
            b'\n' if depth == 0 && at + 1 < bytes.len() && bytes[at + 1] != b' ' => return at,
            _ => {}
        }
        at += 1;
    }
    at
}

/// Okunamayan yazıda derlemeyi anahtarın adıyla durdurur. `{ $ad }` ve sayıya göre seçim
/// okunur; Fluent'in öteki özellikleri ve çok satırlı düz yazı okunmaz.\
/// Stops the build with the name of the key if a text cannot be read. `{ $name }` and selection by
/// number are read; Fluent's other features and plain text over several lines are not.
const fn check_value(name: &str, text: &str) {
    if name.is_empty() || !name.as_bytes()[0].is_ascii_alphabetic() {
        panic!("{}", name)
    }
    let bytes = text.as_bytes();
    let (mut at, mut depth) = (0, 0);
    while at < bytes.len() {
        match bytes[at] {
            b'{' => {
                depth += 1;
                let mut next = at + 1;
                while next < bytes.len() && bytes[next].is_ascii_whitespace() {
                    next += 1;
                }
                if next == bytes.len() || bytes[next] != b'$' {
                    panic!("{}", name)
                }
            }
            b'}' if depth == 0 => panic!("{}", name),
            b'}' => depth -= 1,
            b'\n' if depth == 0 => panic!("{}", name),
            _ => {}
        }
        at += 1;
    }
    if depth != 0 {
        panic!("{}", name)
    }
}

/// Yazıyı ilk `mark` işaretinden böler; işaret yoksa ikinci parça boştur.\
/// Splits the text at the first `mark`; if there is none, the second part is empty.
const fn cut(text: &'static str, mark: u8) -> (&'static str, &'static str) {
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == mark {
            let (before, from) = text.split_at(at);
            return (before, from.split_at(1).1);
        }
        at += 1;
    }
    (text, "")
}

const fn same(one: &str, other: &str) -> bool {
    let (one, other) = (one.as_bytes(), other.as_bytes());
    if one.len() != other.len() {
        return false;
    }
    let mut at = 0;
    while at < one.len() {
        if one[at] != other[at] {
            return false;
        }
        at += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Value, fill};

    const FILE: &str = "# Açıklama = değil\r\n\r\nsave = Kaydet \r\nrate=1 = 100\nempty =\n\
        records = { $count ->\n    [one] { $count } record\n   *[other] { $count } records\n}\nlast = Son\n";
    const ENTRIES: [Entry; 5] = read_texts(FILE, "");

    /// Çeviri dosyası Windows'ta da Linux'ta da aynı okunmalı. Satır sonları karışık bir dosyadan
    /// üç yazı aranır.
    /// A translation file must be read the same on Windows and Linux. Three texts are looked up in
    /// a file with mixed line endings.
    #[test]
    fn texts_are_read_whatever_the_line_ending() {
        assert_eq!(find_text(&ENTRIES, &mut 0, "save", ""), "Kaydet");
        assert_eq!(find_text(&ENTRIES, &mut 0, "rate", ""), "1 = 100");
        assert_eq!(find_text(&ENTRIES, &mut 0, "last", ""), "Son");
    }

    /// Arama kaldığı yerden sürdüğü için dosyadaki sıra değişince yazı kaybolmamalı. Aynı yazılar
    /// dosyadakinin tersi sırayla aranır.
    /// The search goes on from where it stopped, so a text must not be lost when the order in the
    /// file changes. The same texts are looked up in the reverse order of the file.
    #[test]
    fn a_text_is_found_whatever_the_order() {
        let mut next = 0;
        let mut find = |key| find_text(&ENTRIES, &mut next, key, "");
        assert_eq!(
            [find("last"), find("rate"), find("save")],
            ["Son", "1 = 100", "Kaydet"]
        );
    }

    /// Desteklenmeyen çeviri yazımı kullanıcıya bozuk cümle olarak ulaşmamalı. Böyle bir satır
    /// okunur ve hatanın satırın adını söylemesi beklenir.
    /// Unsupported translation syntax must not reach the user as a broken sentence. Such a line is
    /// read and the error is expected to name it.
    #[test]
    #[should_panic(expected = "title")]
    fn unsupported_syntax_is_refused_by_name() {
        let _ = read_texts::<1>("title = { NUMBER($x) }", "");
    }

    /// Arapçada sayıya göre altı ayrı biçim vardır; yanlış biçim dil hatası olarak görünür.
    /// İngilizce ve Arapça cümleler her biçimi seçtiren sayılarla doldurulur.
    /// Arabic has six forms depending on the number; a wrong one is seen as a grammar mistake.
    /// English and Arabic sentences are filled with numbers that choose each form.
    #[test]
    fn numbers_choose_the_form_of_the_language() {
        let records = find_text(&ENTRIES, &mut 0, "records", "");
        let count = |count| {
            fill(
                records,
                &Locale::ENGLISH,
                &[("count", Value::Number(count))],
            )
        };
        assert_eq!([count(1), count(1_200)], ["1 record", "1,200 records"]);

        let arabic = "{ $n ->\n [0] لا شيء\n [one] واحد\n [two] اثنان\n [few] { $n } قليل\n [many] { $n } كثير\n *[other] { $n } آخر\n}";
        let form = |n| fill(arabic, &Locale::ARABIC, &[("n", Value::Number(n))]);
        assert_eq!([form(0), form(1), form(2)], ["لا شيء", "واحد", "اثنان"]);
        assert!(form(3).ends_with("قليل") && form(11).ends_with("كثير"));
        assert!(form(100).ends_with("آخر") && form(103).ends_with("قليل"));
    }

    /// Kullanıcının adı çeviri kalıbı gibi çalıştırılmamalı, Arapça cümlede de sırası karışmamalı.
    /// Kalıba benzeyen bir ad iki dildeki cümleye yerleştirilir.
    /// The name of a user must not be run as a translation pattern, and must not get out of order
    /// in an Arabic sentence. A name that looks like a pattern is put into sentences of two
    /// languages.
    #[test]
    fn a_value_keeps_its_direction_and_is_not_read_as_a_pattern() {
        let own = [("name", Value::Text("{ $name } Ada".to_owned()))];
        assert_eq!(
            fill("Merhaba { $name }!", &Locale::TURKISH, &own),
            "Merhaba { $name } Ada!"
        );
        assert_eq!(
            fill("مرحبا { $name }", &Locale::ARABIC, &own),
            "مرحبا \u{2066}{ $name } Ada\u{2069}"
        );
    }

    /// Boş bırakılan çeviri ekranda boş düğme olur; derlemede yakalanmalı. Karşılığı boş bir yazı
    /// aranır ve durması beklenir.
    /// A translation left empty becomes an empty button on screen; it must be caught while
    /// building. A text with an empty value is looked up and is expected to stop.
    #[test]
    #[should_panic(expected = "boş yazı")]
    fn an_empty_text_is_missing() {
        let _ = find_text(&ENTRIES, &mut 0, "empty", "boş yazı");
    }

    /// Adı yanlış yazılmış çeviri satırı sessizce yok sayılmamalı. Beklenenden bir fazla satırı
    /// olan dosya okunur ve durması beklenir.
    /// A translation line with a misspelled name must not be silently ignored. A file with one more
    /// line than expected is read and is expected to stop.
    #[test]
    #[should_panic(expected = "fazla")]
    fn an_extra_line_is_reported() {
        let _ = read_texts::<4>(FILE, "fazla");
    }
}
