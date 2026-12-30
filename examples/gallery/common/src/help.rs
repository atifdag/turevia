//! Yardım sayfasının soruları ve bize yazın formu.
//! The questions of the help page and the form for writing to us.

use turevia_form::{Field, Form};
use turevia_locale::{Locale, search};
use turevia_messages::Words;
use turevia_validation::TextRule;

use crate::GalleryTexts;

/// Aynı konudaki sorular.
/// The questions on the same topic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpTopic {
    /// Konunun adı.
    /// The name of the topic.
    pub title: &'static str,
    /// Sorular ve yanıtları.
    /// The questions and their answers.
    pub questions: Vec<(&'static str, &'static str)>,
}

/// Aranan sözün sorusunda veya yanıtında geçtiği sorular; sorusu kalmayan konu çıkmaz.
/// The questions that have the searched words in the question or in the answer; a topic left without
/// questions does not appear.
#[must_use]
pub fn help_topics(locale: &Locale, sought: &str) -> Vec<HelpTopic> {
    let texts = GalleryTexts::of(locale);
    let topics = [
        (
            texts.help_records,
            vec![
                (texts.ask_undo, texts.ask_undo_answer),
                (texts.ask_export, texts.ask_export_answer),
            ],
        ),
        (
            texts.help_account,
            vec![
                (texts.ask_language, texts.ask_language_answer),
                (texts.ask_password, texts.ask_password_answer),
                (texts.ask_dark, texts.ask_dark_answer),
            ],
        ),
    ];
    let sought = sought.trim();
    let has = |text: &str| sought.is_empty() || search::find(text, sought).is_some();
    let topics = topics.into_iter().map(|(title, mut questions)| {
        questions.retain(|(question, answer)| has(question) || has(answer));
        HelpTopic { title, questions }
    });
    topics.filter(|topic| !topic.questions.is_empty()).collect()
}

/// Bize yazın formu.
/// The form for writing to us.
#[must_use]
pub fn contact_form(locale: Locale) -> Form {
    Form::new(
        locale,
        [
            Field::text_with("name", TextRule::new().min(3).max(60)).required(),
            Field::email("email").required(),
            Field::choice("topic").required(),
            Field::long_text("message", TextRule::new().min(10).max(500)).required(),
            Field::checkbox("agree").required(),
        ],
    )
}

/// Bize yazın formunun etiketi.
/// The label of the form for writing to us.
#[must_use]
pub fn contact_label(name: &str, locale: &Locale) -> &'static str {
    let texts = GalleryTexts::of(locale);
    match name {
        "name" => Words::of(locale).full_name,
        "email" => Words::of(locale).email,
        "topic" => texts.topic,
        "message" => texts.message,
        _ => texts.agree,
    }
}

/// Yazılabilecek konular.
/// The topics one can write about.
#[must_use]
pub fn contact_topics(locale: &Locale) -> Vec<(String, String)> {
    let texts = GalleryTexts::of(locale);
    let topics = [
        ("question", texts.topic_question),
        ("problem", texts.topic_problem),
        ("idea", texts.topic_idea),
    ];
    let owned = |(id, label): (&str, &str)| (id.to_owned(), label.to_owned());
    topics.map(owned).to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: yardımda arama. Niçin: soruda geçmeyen söz yanıtta olabilir; büyük harfle yazan da
    /// aradığını bulmalıdır. Nasıl: yalnız bir yanıtta geçen söz büyük harfle, sonra hiçbir yerde
    /// geçmeyen söz aranır.
    /// What: searching in the help. Why: words that are not in the question may be in the answer, and
    /// someone writing in capitals must find them too. How: words found only in one answer are
    /// searched in capitals, then words found nowhere.
    #[test]
    fn help_is_searched_in_the_answers_too() {
        let found = help_topics(&Locale::TURKISH, " BİLDİRİMDEKİ ");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].questions.len(), 1);
        assert!(help_topics(&Locale::TURKISH, "yokböyle").is_empty());
    }
}
