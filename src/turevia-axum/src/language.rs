use std::convert::Infallible;

use axum::extract::FromRequestParts;
use axum::http::header::ACCEPT_LANGUAGE;
use axum::http::request::Parts;
use turevia_locale::Locale;

/// Kullanıcının dili; tarayıcının gönderdiği dil listesinden, uygulamanın sundukları arasından
/// seçilir.\
/// The language of the user; chosen from the language list the browser sends, among those the app
/// offers.
///
/// ```
/// use turevia_axum::Language;
/// use turevia_messages::Words;
///
/// async fn hello(Language(locale): Language) -> &'static str {
///     Words::of(&locale).loading
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Language(pub Locale);

impl<S: Sync> FromRequestParts<S> for Language {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        let languages = parts.headers.get(ACCEPT_LANGUAGE);
        let languages = languages.and_then(|one| one.to_str().ok());
        Ok(Self(Locale::choose(languages.unwrap_or_default())))
    }
}
