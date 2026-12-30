//! Üç dildeki kullanım kitabını mdBook ile derler.
//! Builds the user book in three languages with mdBook.

use crate::process::{Outcome, command, root, run, tool};

/// Kitabın dilleri ve her birindeki başlığı.
/// The languages of the book and its title in each.
const BOOKS: [(&str, &str); 3] = [
    ("tr", "Turevia kullanım kitabı"),
    ("en", "Turevia user guide"),
    ("ar", "دليل استخدام Turevia"),
];

pub fn is_language(name: &str) -> bool {
    BOOKS.iter().any(|(language, _)| *language == name)
}

/// Üç dili derler, `shown` dilini tarayıcıda açar. Diller yan yana durur; sayfadaki dil
/// bağlantıları böylece çalışır.
/// Builds the three languages and opens `shown` in the browser. The languages stand side by side,
/// so the language links on the page work.
pub fn build(shown: &str) -> Outcome {
    let program = tool("mdbook")?;
    let (book, out) = (
        root().join("doc/userbook"),
        root().join("src/target/userbook"),
    );
    // Açılacak dil en sona kalır; sayfasındaki bağlantılar o anda hazırdır.
    // The language to open comes last; the links on its page are ready by then.
    let mut books = BOOKS;
    books.sort_by_key(|(language, _)| *language == shown);
    for (language, title) in books {
        let mut build = command(&program);
        build.arg("build").arg(&book);
        build.arg("--dest-dir").arg(out.join(language));
        build.env("MDBOOK_BOOK__SRC", language);
        build.env("MDBOOK_BOOK__LANGUAGE", language);
        build.env("MDBOOK_BOOK__TITLE", title);
        if language == shown {
            build.arg("--open");
        }
        run(&mut build)?;
    }
    Ok(())
}
