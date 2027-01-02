/// Kendiliğinden yıldızlanan adlar. Alt çizgiyle ayrılan parçalar tam olarak aranır: `api_key`
/// yıldızlanır, `keyboard` yıldızlanmaz.\
/// The names that are masked by themselves. The parts separated by underscores are matched as a
/// whole: `api_key` is masked, `keyboard` is not.
const KNOWN: &[&str] = &[
    "authorization",
    "card_number",
    "cookie",
    "credential",
    "credentials",
    "cvc",
    "cvv",
    "iban",
    "identity_number",
    "jwt",
    "key",
    "kimlik_no",
    "one_time_code",
    "otp",
    "parola",
    "passphrase",
    "passwd",
    "password",
    "pin",
    "pwd",
    "secret",
    "sifre",
    "tckn",
    "token",
];

pub(crate) const HIDDEN: &str = "***";

/// Değeri günlüğe yazılmayan adlar.\
/// The names whose values are not written to the log.
#[derive(Debug, Clone, Default)]
pub(crate) struct Masks(Vec<String>);

impl Masks {
    pub(crate) fn add(&mut self, names: impl IntoIterator<Item = String>) {
        let names = names.into_iter().map(|name| plain(&name));
        self.0.extend(names.filter(|name| !name.is_empty()));
    }

    /// Bu addaki değer gizli mi?\
    /// Is the value with this name secret?
    pub(crate) fn hides(&self, name: &str) -> bool {
        let name = format!("_{}_", plain(name));
        let own = self.0.iter().map(String::as_str);
        let mut all = KNOWN.iter().copied().chain(own);
        all.any(|hidden| name.contains(&format!("_{hidden}_")))
    }

    /// Yazının içindeki `password=x`, `"token": "x"` ve `Authorization: Bearer x` gibi değerleri
    /// yıldızlar.\
    /// Masks values inside a text, such as `password=x`, `"token": "x"` and
    /// `Authorization: Bearer x`.
    pub(crate) fn clean(&self, text: &str) -> String {
        let text = address(text);
        let mut out = String::with_capacity(text.len());
        let mut rest = text.as_str();
        while let Some(at) = rest.find(['=', ':']) {
            let (before, after) = rest.split_at(at);
            let name = before.trim_end_matches(['"', '\'', ' ', '\\']);
            let start = name
                .rfind(|sign: char| !sign.is_alphanumeric() && !matches!(sign, '_' | '-'))
                .map_or(0, |at| {
                    at + name[at..].chars().next().map_or(1, char::len_utf8)
                });
            out.push_str(before);
            out.push_str(&after[..1]);
            rest = &after[1..];
            if start < name.len() && self.hides(&name[start..]) {
                let value = value(rest);
                // `::` ile yazılan kod yolunda ve boş değerde gizlenecek bir şey yoktur.
                // There is nothing to hide in a code path written with `::` or in an empty value.
                if !value.is_empty() {
                    let shown = rest.len() - rest.trim_start().len();
                    out.push_str(&rest[..shown]);
                    out.push_str(HIDDEN);
                    rest = &rest[value.len()..];
                }
            }
        }
        out.push_str(rest);
        out
    }
}

/// Adresin içindeki kullanıcı ve parolayı yıldızlar: `postgres://***@host/shop`.\
/// Masks the user and password inside an address: `postgres://***@host/shop`.
fn address(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("://") {
        let (before, after) = rest.split_at(at + 3);
        out.push_str(before);
        rest = after;
        let end = after.find(|sign: char| sign.is_whitespace() || matches!(sign, '/' | '?' | '"'));
        if let Some(at) = after[..end.unwrap_or(after.len())].rfind('@') {
            out.push_str(HIDDEN);
            rest = &after[at..];
        }
    }
    out.push_str(rest);
    out
}

/// Yazının başındaki değer, önündeki boşlukla birlikte.\
/// The value at the start of the text, together with the space before it.
fn value(text: &str) -> &str {
    let inside = text.trim_start();
    let space = text.len() - inside.len();
    // Hata ayıklama yazımında `Some("x")` ve `\"x\"` da geçer.
    // The debug form also has `Some("x")` and `\"x\"`.
    let opened = inside.strip_prefix("Some(").unwrap_or(inside);
    let skipped = inside.len() - opened.len();
    let quoted = opened.trim_start_matches('\\');
    let slashes = opened.len() - quoted.len();
    let quote = quoted
        .chars()
        .next()
        .filter(|sign| matches!(sign, '"' | '\''));
    let length = if let Some(quote) = quote {
        let mut escaped = false;
        let end = quoted[1..].char_indices().find(|(_, sign)| {
            let end = *sign == quote && (slashes > 0 || !escaped);
            escaped = *sign == '\\' && !escaped;
            end
        });
        slashes + end.map_or(quoted.len(), |(at, _)| at + 2)
    } else {
        let end = |text: &str| text.find([' ', ',', ';', '&', '\n', ')', '}', ']']);
        let first = end(opened).unwrap_or(opened.len());
        let scheme = &opened[..first];
        if ["bearer", "basic", "digest"]
            .iter()
            .any(|known| scheme.eq_ignore_ascii_case(known))
        {
            let after = &opened[first..];
            let gap = after.len() - after.trim_start().len();
            let after = after.trim_start();
            first + gap + end(after).unwrap_or(after.len())
        } else {
            first
        }
    };
    &text[..space + skipped + length]
}

/// Adı karşılaştırılacak biçime getirir: `apiKey`, `api-key` ve `API_KEY` aynıdır.\
/// Brings the name to the form that is compared: `apiKey`, `api-key` and `API_KEY` are the same.
fn plain(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 2);
    let mut small = false;
    for sign in name.chars() {
        if sign.is_ascii_uppercase() && small {
            out.push('_');
        }
        small = sign.is_ascii_lowercase() || sign.is_ascii_digit();
        if sign.is_alphanumeric() {
            out.extend(sign.to_lowercase());
        } else {
            out.push('_');
        }
    }
    out.trim_matches('_').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neden: bir kez günlüğe düşen parola geri alınamaz; gereksiz yıldız da hatayı aramayı
    /// zorlaştırır. Nasıl: adın yazılış biçimleri ve benzeyen adlar denenir.\
    /// Why: a password that once falls into the log cannot be taken back, and needless masking makes
    /// it harder to look for a mistake. How: the ways to write a name and similar names are tried.
    #[test]
    fn names_are_matched_in_every_form_but_only_as_a_whole() {
        let mut masks = Masks::default();
        masks.add(["Blood-Type".to_owned()]);
        for name in [
            "password",
            "user.password",
            "apiKey",
            "API-KEY",
            "bloodType",
            "x_token_y",
        ] {
            assert!(masks.hides(name), "{name}");
        }
        for name in ["keyboard", "monkey", "pinned", "blood", "user"] {
            assert!(!masks.hides(name), "{name}");
        }
    }

    /// Neden: geliştirici bir yapıyı veya isteği olduğu gibi yazdırabilir. Nasıl: değerin
    /// karşılaşılan yazımları temizlenir, yanındaki bilgi kalır.\
    /// Why: a developer may print a structure or a request as it is. How: the forms a value is met in
    /// are cleaned, and the information next to it stays.
    #[test]
    fn values_inside_a_text_are_hidden() {
        let masks = Masks::default();
        for (text, clean) in [
            ("password=a1 user=7", "password=*** user=7"),
            (
                "{\"token\": \"a\\\"b\", \"page\": 2}",
                "{\"token\": ***, \"page\": 2}",
            ),
            (
                "User { password: Some(\"a b\"), id: 3 }",
                "User { password: ***), id: 3 }",
            ),
            (
                "Authorization: Bearer abc.def next",
                "Authorization: *** next",
            ),
            ("at postgres://shop:a1@db/shop", "at postgres://***@db/shop"),
            ("?key=abc&page=2", "?key=***&page=2"),
            ("şifre yok, sayfa: 3", "şifre yok, sayfa: 3"),
            ("{\\\"pin\\\":\\\"1234\\\"}", "{\\\"pin\\\":***}"),
        ] {
            assert_eq!(masks.clean(text), clean);
        }
    }
}
