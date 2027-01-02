//! Dış hizmetin belgeleri ve kimlik yazısının denetimi (OpenID Connect).\
//! The documents of an external service and the check of the identity text (OpenID Connect).

use aws_lc_rs::signature::{
    ECDSA_P256_SHA256_FIXED, ECDSA_P384_SHA384_FIXED, ED25519, RSA_PKCS1_2048_8192_SHA256,
    RSA_PSS_2048_8192_SHA256, RsaPublicKeyComponents, UnparsedPublicKey,
};
use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use serde_json::Value as Json;
use turevia_db::Error;
use turevia_validation::Kind;

/// Saatler arasında hoş görülen fark, saniyeyle.\
/// The difference between clocks that is accepted, in seconds.
const APART: i64 = 120;

/// Hizmetin adresleri ve imza anahtarları.\
/// The addresses and the signing keys of a service.
#[derive(Debug, Clone)]
pub(crate) struct Document {
    pub enter: String,
    pub token: String,
    pub keys_at: String,
    /// Hizmet gizli bilgiyi formda kabul ediyor mu?\
    /// Does the service accept the secret in the form?
    pub in_form: bool,
    pub keys: Vec<Json>,
}

/// Denetlenmiş kimlik yazısından okunanlar.\
/// What was read from a checked identity text.
#[derive(Clone)]
pub(crate) struct Claims {
    pub subject: String,
    pub email: Option<String>,
    pub name: Option<String>,
}

/// Kimlik yazısında aranacaklar.\
/// What is looked for in the identity text.
pub(crate) struct Expected<'a> {
    pub issuer: &'a str,
    pub client: &'a str,
    pub nonce: &'a str,
    /// Şimdi, saniyeyle.\
    /// Now, in seconds.
    pub now: i64,
}

pub(crate) fn wide(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

/// Doğrulama yazısının hizmete giden özeti (PKCE).\
/// The digest of the verifier that goes to the service (PKCE).
pub(crate) fn challenge(verifier: &str) -> String {
    let digest = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

fn text(json: &Json, name: &str) -> Option<String> {
    json.get(name)?.as_str().map(str::to_owned)
}

fn strange(text: &'static str) -> Error {
    Error::new(Kind::Unexpected, text)
}

/// Hizmetin tanıtım belgesi. Belgedeki ad tanımdakiyle aynı olmalıdır; yoksa bir hizmet başkasının adına
/// konuşabilirdi.\
/// The document in which a service describes itself. The name in it must be the one in the definition;
/// otherwise a service could speak for another one.
pub(crate) fn document(body: &str, issuer: &str) -> Result<Document, Error> {
    let json: Json = serde_json::from_str(body)
        .map_err(|_| strange("the document of the service cannot be read"))?;
    if text(&json, "issuer").as_deref() != Some(issuer) {
        return Err(strange("the service gives another name for itself"));
    }
    let address = |name| {
        let found = text(&json, name).filter(|one| one.starts_with("https://"));
        found.ok_or_else(|| strange("an address is missing in the document of the service"))
    };
    let ways = json.get("token_endpoint_auth_methods_supported");
    let ways = ways.and_then(Json::as_array);
    Ok(Document {
        enter: address("authorization_endpoint")?,
        token: address("token_endpoint")?,
        keys_at: address("jwks_uri")?,
        in_form: ways.is_some_and(|all| all.iter().any(|one| one == "client_secret_post")),
        keys: Vec::new(),
    })
}

pub(crate) fn keys(body: &str) -> Result<Vec<Json>, Error> {
    let json: Option<Json> = serde_json::from_str(body).ok();
    let keys = json.and_then(|json| json.get("keys")?.as_array().cloned());
    keys.ok_or_else(|| strange("the keys of the service cannot be read"))
}

/// Hizmetin kimlik yazısını taşıyan yanıtı.\
/// The answer of the service that holds the identity text.
pub(crate) fn token(body: &str) -> Option<String> {
    text(&serde_json::from_str(body).ok()?, "id_token")
}

fn part(text: &str) -> Option<Json> {
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(text).ok()?).ok()
}

/// Kimlik yazısını imzalayan anahtar elde mi? Hizmetler anahtarlarını değiştirir; yoksa yeniden istenir.\
/// Is the key that signed the identity text at hand? Services change their keys; if not they are asked for
/// again.
pub(crate) fn is_known(token: &str, keys: &[Json]) -> bool {
    let head = token.split('.').next().and_then(part);
    let id = head.as_ref().and_then(|head| head.get("kid"));
    id.is_none() || keys.iter().any(|key| key.get("kid") == id)
}

/// Kimlik yazısını denetler: imza, kimin verdiği, kime verildiği, süresi ve bu giriş için istendiği. Biri
/// tutmazsa `None`.\
/// Checks an identity text: the signature, who gave it, whom it was given to, its time and that it was asked
/// for by this sign-in. `None` if one of them does not hold.
pub(crate) fn check(token: &str, keys: &[Json], expected: &Expected<'_>) -> Option<Claims> {
    let (signed, signature) = token.rsplit_once('.')?;
    let (head, body) = signed.split_once('.')?;
    let head = part(head)?;
    // Anlamı bilinmeyen zorunlu bir başlık varsa yazı kabul edilmez.
    // A text with a required header of unknown meaning is not accepted.
    if head.get("crit").is_some() {
        return None;
    }
    let way = head.get("alg")?.as_str()?;
    let signature = URL_SAFE_NO_PAD.decode(signature).ok()?;
    let id = head.get("kid");
    let mut fitting = keys.iter().filter(|key| {
        let same = id.is_none() || key.get("kid") == id;
        let signs = key.get("use").is_none_or(|one| one == "sig");
        let fits = key.get("alg").is_none_or(|one| one == way);
        same && signs && fits
    });
    if !fitting.any(|key| signs(way, key, signed.as_bytes(), &signature).is_some()) {
        return None;
    }

    let body = part(body)?;
    let named = text(&body, "iss")? == expected.issuer;
    let (to, several) = match body.get("aud")? {
        Json::String(one) => (one == expected.client, false),
        Json::Array(all) => (all.iter().any(|one| one == expected.client), all.len() > 1),
        _ => return None,
    };
    let by = text(&body, "azp");
    let by = match by {
        Some(by) => by == expected.client,
        None => !several,
    };
    let seconds = |name| {
        let value: &Json = body.get(name)?;
        #[allow(clippy::cast_possible_truncation)]
        value
            .as_i64()
            .or_else(|| value.as_f64().map(|one| one as i64))
    };
    let live = seconds("exp")?.saturating_add(APART) > expected.now;
    let begun = ["iat", "nbf"].into_iter().filter_map(seconds);
    let begun = begun
        .max()
        .is_none_or(|at| at <= expected.now.saturating_add(APART));
    let asked = text(&body, "nonce")? == expected.nonce;
    let subject = text(&body, "sub").filter(|one| !one.is_empty() && one.len() <= 255)?;
    (named && to && by && live && begun && asked).then(|| Claims {
        subject,
        email: text(&body, "email"),
        name: text(&body, "name"),
    })
}

/// İmza bu anahtarın mı? Yol yalnız anahtarın türüne uyuyorsa denenir; `none` ve paylaşılan gizli bilgiyle
/// imza hiç kabul edilmez.\
/// Is the signature of this key? A way is tried only if it fits the type of the key; `none` and signatures
/// with a shared secret are never accepted.
fn signs(way: &str, key: &Json, signed: &[u8], signature: &[u8]) -> Option<()> {
    let number = |name| URL_SAFE_NO_PAD.decode(key.get(name)?.as_str()?).ok();
    let is = |name: &str, value: &str| key.get(name).is_some_and(|one| one == value);
    let point = || {
        let mut point = vec![4];
        point.extend(number("x")?);
        point.extend(number("y")?);
        Some(point)
    };
    match way {
        "RS256" | "PS256" if is("kty", "RSA") => {
            let (n, e) = (number("n")?, number("e")?);
            let way = if way == "RS256" {
                &RSA_PKCS1_2048_8192_SHA256
            } else {
                &RSA_PSS_2048_8192_SHA256
            };
            let key = RsaPublicKeyComponents { n: &n, e: &e };
            key.verify(way, signed, signature).ok()
        }
        "ES256" if is("crv", "P-256") => {
            let key = UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, point()?);
            key.verify(signed, signature).ok()
        }
        "ES384" if is("crv", "P-384") => {
            let key = UnparsedPublicKey::new(&ECDSA_P384_SHA384_FIXED, point()?);
            key.verify(signed, signature).ok()
        }
        "EdDSA" if is("crv", "Ed25519") => {
            let key = UnparsedPublicKey::new(&ED25519, number("x")?);
            key.verify(signed, signature).ok()
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use aws_lc_rs::rand::SystemRandom;
    use aws_lc_rs::rsa::{KeyPair, KeySize};
    use aws_lc_rs::signature::{KeyPair as _, RSA_PKCS1_SHA256, RSA_PSS_SHA256, RsaEncoding};
    use serde_json::json;

    use super::*;

    /// Neden: Google ve Microsoft RSA ile imzalar; o yol bozulursa yalnız gerçek hizmette fark edilir. Nasıl:
    /// üretilen bir anahtarla iki RSA yolunda imza atılır, doğrusu kabul edilir, yolu değiştirilmiş yazı
    /// edilmez.\
    /// Why: Google and Microsoft sign with RSA; if that way breaks it is noticed only with the real service.
    /// How: a generated key signs in both RSA ways; the right one is accepted and a text whose way was changed
    /// is not.
    #[test]
    fn rsa_signatures_are_checked() {
        let pair = KeyPair::generate(KeySize::Rsa2048).expect("anahtar");
        // Anahtarın yazımı: 9 bayt başlık, 256 bayt `n`, 2 bayt başlık, 3 bayt `e`.
        // How the key is written: 9 bytes of heading, 256 bytes of `n`, 2 bytes of heading, 3 bytes of `e`.
        let public = pair.public_key().as_ref();
        assert_eq!(public.len(), 270);
        let part = |bytes: &[u8]| URL_SAFE_NO_PAD.encode(bytes);
        let key = json!({
            "kty": "RSA",
            "n": part(&public[9..265]),
            "e": part(&public[267..]),
        });
        let sign = |way: &str, by: &'static dyn RsaEncoding| {
            let body = json!({
                "iss": "i", "aud": "c", "nonce": "n", "sub": "s", "iat": 1000, "exp": 1300,
            });
            let head = json!({ "alg": way }).to_string();
            let text = format!(
                "{}.{}",
                part(head.as_bytes()),
                part(body.to_string().as_bytes())
            );
            let mut signature = vec![0; pair.public_modulus_len()];
            pair.sign(by, &SystemRandom::new(), text.as_bytes(), &mut signature)
                .expect("imza");
            format!("{text}.{}", part(&signature))
        };
        let expected = Expected {
            issuer: "i",
            client: "c",
            nonce: "n",
            now: 1000,
        };
        let is_right = |token: &str| check(token, std::slice::from_ref(&key), &expected).is_some();
        assert!(is_right(&sign("RS256", &RSA_PKCS1_SHA256)));
        assert!(is_right(&sign("PS256", &RSA_PSS_SHA256)));
        assert!(!is_right(&sign("PS256", &RSA_PKCS1_SHA256)));
        assert!(!is_right(&sign("ES256", &RSA_PKCS1_SHA256)));
    }
}
