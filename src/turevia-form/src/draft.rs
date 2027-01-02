//! Yarım kalan formun saklanan yazısı.\
//! The kept text of an unfinished form.

use std::fmt;

use turevia_validation::Input;

use crate::Kind;
use crate::form::{Content, Slot};

/// Yazıya çevrilmiş form. İlk satırda dil ve adım, sonraki her satırda bir alanın adı ve değerleri
/// durur; parçalar sekmeyle ayrılır. Kişisel bilgi olabilir; hata ayıklama çıktısında görünmez.\
/// A form turned into text. The first line has the language and the step, every line after it the
/// name and the values of one field; the pieces are separated by tabs. It may be personal; it does
/// not appear in debug output.
#[derive(Clone)]
pub(crate) struct Draft {
    pub(crate) locale: String,
    pub(crate) step: usize,
    fields: Vec<Vec<String>>,
}

impl fmt::Debug for Draft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Draft(..)")
    }
}

impl Draft {
    /// Değişen alanların taslağı; alan yoksa `None`.\
    /// The draft of the changed fields; `None` if there are none.
    pub(crate) fn of<'a>(
        locale: &str,
        step: usize,
        changed: impl Iterator<Item = &'a Slot>,
    ) -> Option<Self> {
        let fields: Vec<_> = changed
            .map(|slot| {
                let mut line = vec![slot.field.name().to_owned()];
                match &slot.content {
                    Content::Text(input) => line.push(input.text.clone()),
                    Content::Flag(on) => line.push(on.to_string()),
                    Content::Choice(one) => line.extend(one.clone()),
                    Content::Choices(all) => line.extend(all.iter().cloned()),
                    Content::Slider(value) => line.push(value.to_string()),
                    // Dosya alanı hiç gelmez.
                    // A file field never comes here.
                    Content::Files(_) => {}
                }
                line
            })
            .collect();
        (!fields.is_empty()).then(|| Self {
            locale: locale.to_owned(),
            step,
            fields,
        })
    }

    /// Saklanan yazıyı okur; biçimi tanınmazsa `None`.\
    /// Reads the kept text; `None` if its form is not known.
    pub(crate) fn read(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        let (locale, step) = lines.next()?.split_once('\t')?;
        Some(Self {
            locale: locale.to_owned(),
            step: step.parse().ok()?,
            fields: lines
                .map(|line| line.split('\t').map(open).collect())
                .collect(),
        })
    }

    /// Saklanacak yazı.\
    /// The text to keep.
    pub(crate) fn text(&self) -> String {
        let fields = self.fields.iter().map(|line| {
            let line: Vec<_> = line.iter().map(|piece| close(piece)).collect();
            format!("\n{}", line.join("\t"))
        });
        format!("{}\t{}", self.locale, self.step) + &fields.collect::<String>()
    }

    /// Alanın taslaktaki içi; alan taslakta yoksa, gizliyse veya türü değişmişse `None`.\
    /// What the field has in the draft; `None` if it is not there, is private or its kind has
    /// changed.
    pub(crate) fn content(&self, slot: &Slot) -> Option<Content> {
        if slot.field.is_private() {
            return None;
        }
        let mut lines = self.fields.iter();
        let line = lines.find(|line| line.first().is_some_and(|name| name == slot.field.name()))?;
        let (values, first) = (&line[1..], line.get(1));
        Some(match &slot.content {
            Content::Text(_) => Content::Text(Input::at_end(first?.clone())),
            Content::Flag(_) => Content::Flag(first?.parse().ok()?),
            Content::Choice(_) => Content::Choice(first.cloned()),
            Content::Choices(_) => Content::Choices(values.to_vec()),
            Content::Slider(_) => {
                let Kind::Slider(slider) = slot.field.kind() else {
                    return None;
                };
                let value: i64 = first?.parse().ok()?;
                Content::Slider(value.clamp(slider.min, slider.max))
            }
            Content::Files(_) => return None,
        })
    }
}

/// Satırı ve parçayı bölen işaretleri yazıya çevirir.\
/// Turns the marks that divide lines and pieces into text.
fn close(piece: &str) -> String {
    piece
        .replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

/// `close` ile yazılanı geri çevirir.\
/// Turns back what `close` has written.
fn open(piece: &str) -> String {
    let mut text = String::new();
    let mut signs = piece.chars();
    while let Some(sign) = signs.next() {
        text.push(match sign {
            '\\' => match signs.next() {
                Some('t') => '\t',
                Some('n') => '\n',
                Some('r') => '\r',
                Some(other) => other,
                None => break,
            },
            other => other,
        });
    }
    text
}

#[cfg(test)]
mod tests {
    use turevia_locale::Locale;
    use turevia_validation::{CountRule, NumberRule, TextRule};

    use crate::{Field, Form, Slider};

    fn form(locale: Locale) -> Form {
        Form::new(
            locale,
            [
                Field::text("name").required(),
                Field::number("price", NumberRule::new(2)),
                Field::password("secret", TextRule::new()),
                Field::card_number("card"),
                Field::text("salary").private(),
                Field::long_text("note", TextRule::new()),
                Field::checkbox("agree"),
                Field::choices("teams", CountRule::new()),
                Field::slider("level", Slider::new(0, 10)),
            ],
        )
    }

    /// Yazılan her şey, satır sonu ve sekme de dahil, geri gelmeli; gizli alanlar yazıda hiç
    /// bulunmamalı. Türkçe yazılan form İngilizce açılır, böylece sayının çevrilmesi de görülür.
    /// Everything written must come back, line ends and tabs included, and private fields must not
    /// be in the text at all. A form written in Turkish is opened in English, which also shows that
    /// the number is turned.
    #[test]
    fn a_draft_comes_back_without_its_secrets() {
        let mut first = form(Locale::TURKISH);
        assert_eq!(first.draft(), None);
        first.write("price", "1234,5");
        first.write("secret", "correct horse");
        first.write("card", "4242424242424242");
        first.write("salary", "90000");
        first.write("note", "a\tb\n\\c");
        first.tick("agree", true);
        first.choose_all("teams", ["x", "y"]);
        first.slide("level", 7);
        let kept = first.draft().expect("taslak");
        for secret in ["correct", "4242", "90000"] {
            assert!(!kept.contains(secret), "{kept}");
        }

        let mut second = form(Locale::ENGLISH);
        second.offer_draft(Some(&kept));
        assert!(second.has_draft());
        // Karar verilmeden yazılan, eski taslağın üstüne geçmez.
        // What is written before the decision does not go over the old draft.
        second.write("name", "Ada");
        assert_eq!(second.draft().as_deref(), Some(kept.as_str()));
        second.continue_draft();
        assert!(!second.has_draft() && second.is_changed());
        assert_eq!(second.value("price"), first.value("price"));
        assert_eq!(second.text("note"), "a\tb\n\\c");
        assert!(second.is_on("agree") && second.is_chosen("teams", "y"));
        assert_eq!((second.position("level"), second.text("salary")), (7, ""));
    }

    /// Kaydedilen formun taslağı kalmamalı, kaydedilemeyeninki kalmalı; vazgeçilen taslak da
    /// gitmeli. Kayıt önce başarısız, sonra başarılı bitirilir.
    /// A saved form must leave no draft and one that could not be saved must; a dropped draft must
    /// go too. Saving ends first without success, then with it.
    #[test]
    fn a_saved_or_dropped_form_leaves_no_draft() {
        let mut form = form(Locale::ENGLISH);
        form.write("name", "Ada");
        let _ = form.submit();
        form.finish(false);
        let kept = form.draft();
        assert!(kept.is_some());
        let _ = form.submit();
        form.finish(true);
        assert_eq!(form.draft(), None);

        form.offer_draft(kept.as_deref());
        form.drop_draft();
        assert_eq!((form.draft(), form.text("name")), (None, "Ada"));
    }

    /// Bozuk kayıt ve eski sürümün taslağı formu durdurmamalı. Okunamayan yazılar ile formda
    /// bulunmayan bir alanın taslağı sunulur.
    /// A broken record and the draft of an old version must not stop the form. Texts that cannot be
    /// read and the draft of a field that is not in the form are offered.
    #[test]
    fn an_unreadable_draft_is_ignored() {
        let mut form = form(Locale::ENGLISH);
        for text in [
            "",
            "?",
            "en\tx\nname\tAda",
            "en\t0\ngone\tAda",
            "en\t0\nlevel\tx",
        ] {
            form.offer_draft(Some(text));
            assert!(!form.has_draft(), "{text}");
        }
    }
}
