//! Bütün platformların okuduğu ortak örnekleri çalıştırır.
//! Runs the shared examples that every platform reads.

use std::fmt::Display;

use turevia_locale::{Currency, Locale};
use turevia_validation::{
    CardNumberRule, Code, ColorRule, DateRule, DateTimeRule, EmailRule, Error, IbanRule,
    IdentityNumberRule, MoneyRule, NumberRule, OneTimeCodeRule, PhoneRule, PlateRule,
    PostalCodeRule, Rule, TaxNumberRule, TextRule, TimeRule, require,
};

const CASES: &str = include_str!("cases.tsv");

struct Case<'a> {
    line: usize,
    rule: &'a str,
    locale: &'a str,
    options: &'a str,
    text: String,
    expected: &'a str,
}

/// Bozuk satır atlanmaz; atlanan satır çalıştığı sanılan bir örnek bırakırdı.
/// A broken line is not skipped; a skipped line would leave an example that only seems to run.
fn cases() -> Vec<Case<'static>> {
    CASES
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .map(|(index, line)| {
            let columns: Vec<&str> = line.split('\t').collect();
            let [rule, locale, options, text, expected] = columns[..] else {
                panic!("{}. satırda beş sütun yok", index + 1);
            };
            let text = text
                .strip_prefix('"')
                .and_then(|text| text.strip_suffix('"'))
                .unwrap_or_else(|| panic!("{}. satırda yazı tırnak içinde değil", index + 1));
            Case {
                line: index + 1,
                rule,
                locale,
                options,
                text: unescape(text),
                expected,
            }
        })
        .collect()
}

fn unescape(text: &str) -> String {
    let mut parts = text.split(r"\u{");
    let mut plain = parts.next().unwrap().to_owned();
    for part in parts {
        let (code, rest) = part.split_once('}').expect("kapanmayan karakter");
        let code = u32::from_str_radix(code, 16).expect("onaltılık karakter numarası");
        plain.push(char::from_u32(code).expect("geçerli karakter"));
        plain.push_str(rest);
    }
    plain
}

impl Case<'_> {
    fn locale(&self) -> &'static Locale {
        match self.locale {
            "tr" => &Locale::TURKISH,
            "en" => &Locale::ENGLISH,
            "ar" => &Locale::ARABIC,
            other => panic!("{}. satırda bilinmeyen dil: {other}", self.line),
        }
    }

    fn options(&self) -> impl Iterator<Item = (&str, &str)> {
        self.options
            .split(';')
            .filter(|option| !option.is_empty() && *option != "required")
            .map(|option| option.split_once('=').expect("ad=değer"))
    }

    fn unknown(&self, option: &str) -> ! {
        panic!("{}. satırda bilinmeyen seçenek: {option}", self.line)
    }

    fn result(&self) -> String {
        match self.rule {
            "text" => {
                let mut rule = TextRule::new();
                for (name, value) in self.options() {
                    let value = value.parse().unwrap();
                    rule = match name {
                        "min" => rule.min(value),
                        "max" => rule.max(value),
                        _ => self.unknown(name),
                    };
                }
                self.read(&rule)
            }
            "number" => {
                let decimals = self.options().find(|(name, _)| *name == "decimals");
                let mut rule =
                    NumberRule::new(decimals.map_or(0, |(_, value)| value.parse().unwrap()));
                for (name, value) in self.options() {
                    rule = match name {
                        "decimals" => rule,
                        "min" => rule.min(value.parse().unwrap()),
                        "max" => rule.max(value.parse().unwrap()),
                        _ => self.unknown(name),
                    };
                }
                self.read(&rule)
            }
            "date" => {
                let mut rule = DateRule::new();
                for (name, value) in self.options() {
                    let value = value.parse().unwrap();
                    rule = match name {
                        "first" => rule.first(value),
                        "last" => rule.last(value),
                        _ => self.unknown(name),
                    };
                }
                self.read(&rule)
            }
            "time" => self.read(&TimeRule::new()),
            "date_time" => self.read(&DateTimeRule::new()),
            "money" => self.read(&MoneyRule::new(Currency::LIRA)),
            "color" => self.read(&ColorRule),
            "email" => self.read(&EmailRule),
            "phone" => self.read(&PhoneRule),
            "iban" => self.read(&IbanRule),
            "tax_number" => self.read(&TaxNumberRule::new()),
            "plate" => self.read(&PlateRule),
            "postal_code" => self.read(&PostalCodeRule),
            "card_number" => self.read(&CardNumberRule),
            "one_time_code" => self.read(&OneTimeCodeRule::new()),
            "identity_number" => self.read(&IdentityNumberRule),
            other => panic!("{}. satırda bilinmeyen kural: {other}", self.line),
        }
    }

    fn read<R: Rule>(&self, rule: &R) -> String
    where
        R::Value: Display,
    {
        let is_required = self.options.split(';').any(|option| option == "required");
        let result = rule.read(self.locale(), &self.text).and_then(|value| {
            if is_required {
                require(value).map(Some)
            } else {
                Ok(value)
            }
        });
        match result {
            Ok(Some(value)) => format!("={value}"),
            Ok(None) => "-".to_owned(),
            Err(Error { code, .. }) => format!("!{}", code.id()),
        }
    }
}

/// Dört platform aynı yazıya aynı yanıtı vermeli; hepsi bu ortak örnek dosyasını okur. Her satır
/// kendi kuralıyla okunur ve yazılan sonuçla karşılaştırılır.
/// All four platforms must answer the same text the same way; they all read this shared file of
/// cases. Every line is read with its rule and compared with the written result.
#[test]
fn every_case_gives_the_expected_result() {
    let wrong: Vec<String> = cases()
        .iter()
        .filter_map(|case| {
            let result = case.result();
            (result != case.expected).then(|| {
                format!(
                    "{}. satır: {:?} için {} bekleniyordu, {result} geldi",
                    case.line, case.text, case.expected
                )
            })
        })
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Ortak dosyada örneği olmayan hata öteki platformlarda hiç sınanmamış olur. Bütün hata kodları
/// gezilir ve dosyada beklenen sonuç olarak geçtiğine bakılır.
/// An error without a case in the shared file is never tested on the other platforms. All error
/// codes are visited and seen to appear in the file as an expected result.
#[test]
fn every_code_has_a_case() {
    let cases = cases();
    // Seçimler ve dosyalar yazı değildir; onları kendi testleri dener.
    // Choices and files are not text; their own tests cover them.
    let chosen = [
        Code::TooFew,
        Code::TooMany,
        Code::FileTooLarge,
        Code::WrongFileType,
        // Yalnız sunucunun yanıtı okunurken oluşur.
        // It arises only while reading the response of a server.
        Code::NotAccepted,
        // Parola listesi yalnız sunucuda bulunur.
        // The list of passwords is only on the server.
        Code::LeakedPassword,
        // Kodun doğru olup olmadığını yalnız sunucu bilir.
        // Only the server knows whether the code is right.
        Code::WrongOneTimeCode,
    ];
    for code in Code::ALL.iter().filter(|code| !chosen.contains(code)) {
        let expected = format!("!{}", code.id());
        assert!(
            cases.iter().any(|case| case.expected == expected),
            "{} kodunun örneği yok",
            code.id()
        );
    }
}
