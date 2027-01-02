//! Giriş adımlarının formları ve yazıları.\
//! The forms and the texts of the steps of signing in.

use turevia_form::{Field, Form};
use turevia_locale::{Locale, fill};
use turevia_messages::Words;
use turevia_validation::{OneTimeCodeRule, TextRule};

use crate::{CodeWay, SignedDevice};

/// Yeni parolanın en az karakter sayısı. Sunucunun kuralı daha uzunsa hatayı o söyler.\
/// The least number of characters in a new password. If the rule of the server is longer, the server tells the
/// error.
pub const LEAST_PASSWORD: usize = 12;

fn password() -> Field {
    Field::password("password", TextRule::new().min(LEAST_PASSWORD).max(128)).required()
}

/// Giriş formu: `email`, `password` ve oturumun açık kalıp kalmayacağını soran `stay`.\
/// The sign-in form: `email`, `password` and `stay`, which asks if the session should stay open.
#[must_use]
pub fn sign_in_form(locale: Locale) -> Form {
    let email = Field::email("email").required();
    let password = Field::password("password", TextRule::new()).required();
    Form::new(locale, [email, password, Field::checkbox("stay")])
}

/// Doğrulama kodunun formu: `code`.\
/// The form of the verification code: `code`.
///
/// ```
/// use turevia_form::Submit;
/// use turevia_locale::Locale;
/// use turevia_screens::code_form;
///
/// let mut form = code_form(Locale::ENGLISH);
/// form.write("code", "123 456");
/// let Submit::Ready(values) = form.submit() else { panic!() };
/// assert_eq!(values.text("code"), Some("123456"));
/// ```
#[must_use]
pub fn code_form(locale: Locale) -> Form {
    let code = Field::one_time_code("code", OneTimeCodeRule::new());
    Form::new(locale, [code.required()])
}

/// Parola yenileme bağlantısı isteyen form: `email`.\
/// The form that asks for a link to reset the password: `email`.
#[must_use]
pub fn reset_form(locale: Locale) -> Form {
    Form::new(locale, [Field::email("email").required()])
}

/// Yeni parolanın formu: `password`.\
/// The form of the new password: `password`.
#[must_use]
pub fn new_password_form(locale: Locale) -> Form {
    Form::new(locale, [password()])
}

/// Davetin formu: `name` ve `password`. Hesabı olan kişi için boştur, yalnız kabul edilir.\
/// The form of an invitation: `name` and `password`. It is empty for a person who has an account; it is only
/// accepted.
#[must_use]
pub fn invitation_form(locale: Locale, has_account: bool) -> Form {
    let fields = (!has_account).then(|| {
        let name = Field::text_with("name", TextRule::new().max(100));
        [name.required(), password()]
    });
    Form::new(locale, fields.into_iter().flatten())
}

/// Parolanın en az uzunluğunu söyleyen yazı.\
/// The text that tells the least length of the password.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_screens::password_help;
///
/// assert_eq!(password_help(&Locale::TURKISH), "En az 12 karakter.");
/// ```
#[must_use]
pub fn password_help(locale: &Locale) -> String {
    let count = i64::try_from(LEAST_PASSWORD).unwrap_or(i64::MAX);
    let text = Words::of(locale).password_length;
    fill(text, locale, &[("count", count.into())])
}

/// Davet kartının açıklaması: kimin davet ettiği ve kişinin hesabı varsa ne olacağı.\
/// The explanation of the invitation card: who invites and, if the person has an account, what will happen.
#[must_use]
pub fn invitation_detail(tenant: Option<&str>, has_account: bool, locale: &Locale) -> String {
    let words = Words::of(locale);
    let invited = tenant.map(|tenant| {
        let tenant = [("tenant", tenant.into())];
        fill(words.invited_by, locale, &tenant)
    });
    let known = has_account.then(|| words.invite_has_account.to_owned());
    let parts = [invited, known].into_iter().flatten();
    parts.collect::<Vec<_>>().join(" ")
}

/// Kurulum anahtarını okurken karışmasın diye dörderli kümelere ayırır.\
/// Splits the setup key into groups of four so that it is not mixed up while reading.
///
/// ```
/// use turevia_screens::spaced_key;
///
/// assert_eq!(spaced_key("JBSWY3DPEH"), "JBSW Y3DP EH");
/// ```
#[must_use]
pub fn spaced_key(key: &str) -> String {
    let letters: Vec<char> = key.chars().filter(|one| !one.is_whitespace()).collect();
    let groups = letters
        .chunks(4)
        .map(|four| four.iter().collect::<String>());
    groups.collect::<Vec<_>>().join(" ")
}

impl CodeWay {
    /// Kodun nerede olduğunu söyleyen cümle.\
    /// The sentence that tells where the code is.
    #[must_use]
    pub fn detail(self, locale: &Locale) -> &'static str {
        let words = Words::of(locale);
        match self {
            Self::App => words.code_from_app,
            Self::Sms => words.code_from_sms,
            Self::Email => words.code_from_email,
        }
    }

    /// Bu yola geçiren düğmenin yazısı.\
    /// The text of the button that goes to this way.
    #[must_use]
    pub fn switch(self, locale: &Locale) -> &'static str {
        let words = Words::of(locale);
        match self {
            Self::App => words.use_app,
            Self::Sms => words.use_sms,
            Self::Email => words.use_email,
        }
    }
}

impl SignedDevice {
    /// Satırın başlığı: cihazın adı, bilinmiyorsa “Tanınmayan cihaz”.\
    /// The title of the row: the name of the device, or “Unknown device” if it is not known.
    #[must_use]
    pub fn title(&self, locale: &Locale) -> String {
        if self.name.is_empty() {
            Words::of(locale).unknown_device.to_owned()
        } else {
            self.name.clone()
        }
    }

    /// Son kullanımın yazısı.\
    /// The text of when it was last used.
    #[must_use]
    pub fn last_used(&self, locale: &Locale) -> Option<String> {
        let seen = locale.format_date_time(self.seen?);
        let seen = [("when", seen.as_str().into())];
        Some(fill(Words::of(locale).last_used, locale, &seen))
    }

    /// Oturumu kapatan düğmenin adı.\
    /// The name of the button that closes the session.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_screens::SignedDevice;
    ///
    /// let device = SignedDevice {
    ///     id: "1".to_owned(),
    ///     name: "Firefox, Linux".to_owned(),
    ///     is_phone: false,
    ///     address: String::new(),
    ///     seen: None,
    ///     is_own: false,
    /// };
    /// assert_eq!(device.close(&Locale::ENGLISH), "Close the session: Firefox, Linux");
    /// ```
    #[must_use]
    pub fn close(&self, locale: &Locale) -> String {
        let name = self.title(locale);
        let device = [("device", name.as_str().into())];
        fill(Words::of(locale).close_session, locale, &device)
    }
}
