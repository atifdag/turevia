//! Alanın türü ve kuralı.\
//! The kind of a field and its rule.

use std::fmt;
use std::sync::Arc;

use turevia_locale::{Date, Locale};
use turevia_validation::{
    CardNumberRule, Code, ColorRule, CountRule, DateRule, DateTimeRule, EmailRule, Error, FileRule,
    IbanRule, IdentityNumberRule, Input, MoneyRule, NumberRule, OneTimeCodeRule, PhoneRule,
    PlateRule, PostalCodeRule, Rule, TaxNumberRule, TextRule, TimeRule,
};

use crate::{Slider, Value};

/// Değer türü ne olursa olsun aynı çağrılan kural.\
/// A rule that is called the same way whatever its value type is.
pub(crate) trait AnyRule {
    fn focus(&self, locale: &Locale, text: &str) -> String;
    fn edit(&self, locale: &Locale, before: &Input, after: Input) -> Input;
    fn read(&self, locale: &Locale, text: &str) -> Result<Option<Value>, Error>;
    fn tidy(&self, locale: &Locale, text: &str) -> String;
    fn rewrite(&self, text: &str, from: &Locale, to: &Locale) -> String;
}

impl<R: Rule> AnyRule for R
where
    R::Value: Into<Value>,
{
    fn focus(&self, locale: &Locale, text: &str) -> String {
        Rule::focus(self, locale, text)
    }

    fn edit(&self, locale: &Locale, before: &Input, after: Input) -> Input {
        Rule::edit(self, locale, before, after)
    }

    fn read(&self, locale: &Locale, text: &str) -> Result<Option<Value>, Error> {
        Ok(Rule::read(self, locale, text)?.map(Into::into))
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        Rule::tidy(self, locale, text)
    }

    fn rewrite(&self, text: &str, from: &Locale, to: &Locale) -> String {
        Rule::rewrite(self, text, from, to)
    }
}

/// Uygulamanın kendi kuralı.\
/// The app's own rule.
#[derive(Clone)]
pub struct OwnRule(Arc<dyn AnyRule + Send + Sync>);

impl fmt::Debug for OwnRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OwnRule")
    }
}

/// Alanın türü; doğrulama kuralını ve ekranda çizilecek kutuyu belirler.\
/// The kind of a field; it decides the validation rule and the box drawn on the screen.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Kind {
    /// Tek satırlık metin.\
    /// Text on one line.
    Text(TextRule),
    /// Çok satırlı metin.\
    /// Text on several lines.
    LongText(TextRule),
    /// Parola.\
    /// Password.
    Password(TextRule),
    /// E-posta adresi.\
    /// Email address.
    Email,
    /// Telefon numarası.\
    /// Phone number.
    Phone,
    /// T.C. kimlik numarası.\
    /// Turkish ID number.
    IdentityNumber,
    /// IBAN.\
    /// IBAN.
    Iban,
    /// Vergi numarası.\
    /// Tax number.
    TaxNumber(TaxNumberRule),
    /// Araç plakası.\
    /// Vehicle number plate.
    Plate,
    /// Posta kodu.\
    /// Postal code.
    PostalCode,
    /// Banka veya kredi kartı numarası.\
    /// Bank or credit card number.
    CardNumber,
    /// SMS'le, e-postayla veya doğrulama uygulamasından gelen tek kullanımlık kod.\
    /// A one-time code that comes by SMS, by email or from an authenticator app.
    OneTimeCode(OneTimeCodeRule),
    /// Sayı.\
    /// Number.
    Number(NumberRule),
    /// Para.\
    /// Money.
    Money(MoneyRule),
    /// Gün.\
    /// Day.
    Date(DateRule),
    /// Saat.\
    /// Time.
    Time(TimeRule),
    /// Tarih ve saat.\
    /// Date with time.
    DateTime(DateTimeRule),
    /// Renk.\
    /// Color.
    Color,
    /// Uygulamanın kendi kuralıyla okunan yazı.\
    /// Text read with the app's own rule.
    Own(OwnRule),
    /// Onay kutusu veya açma kapama.\
    /// Checkbox or switch.
    Checkbox,
    /// Tek seçim.\
    /// Single choice.
    Choice,
    /// Çoklu seçim.\
    /// Multiple choice.
    Choices(CountRule),
    /// Dosyalar: tek dosyanın kuralı ve kaç dosya seçilebileceği.\
    /// Files: the rule of a single file and how many can be chosen.
    Files(FileRule, CountRule),
    /// Sürgü.\
    /// Slider.
    Slider(Slider),
}

impl Kind {
    /// Yazılan alanın kuralı; seçilen alanda `None`.\
    /// The rule of a field that is typed into; `None` for a field that is chosen from.
    pub(crate) fn rule(&self) -> Option<&dyn AnyRule> {
        Some(match self {
            Self::Text(rule) | Self::LongText(rule) | Self::Password(rule) => rule,
            Self::Email => &EmailRule,
            Self::Phone => &PhoneRule,
            Self::IdentityNumber => &IdentityNumberRule,
            Self::Iban => &IbanRule,
            Self::TaxNumber(rule) => rule,
            Self::Plate => &PlateRule,
            Self::PostalCode => &PostalCodeRule,
            Self::CardNumber => &CardNumberRule,
            Self::OneTimeCode(rule) => rule,
            Self::Number(rule) => rule,
            Self::Money(rule) => rule,
            Self::Date(rule) => rule,
            Self::Time(rule) => rule,
            Self::DateTime(rule) => rule,
            Self::Color => &ColorRule,
            Self::Own(rule) => &*rule.0,
            Self::Checkbox
            | Self::Choice
            | Self::Choices(_)
            | Self::Files(..)
            | Self::Slider(_) => return None,
        })
    }

    /// Kutuya uygun ekran klavyesi.\
    /// The on-screen keyboard that fits the box.
    #[must_use]
    pub fn keyboard(&self) -> Keyboard {
        match self {
            Self::Email => Keyboard::Email,
            Self::Phone => Keyboard::Phone,
            Self::IdentityNumber | Self::TaxNumber(_) | Self::PostalCode | Self::CardNumber => {
                Keyboard::Digits
            }
            Self::Iban | Self::Plate => Keyboard::Capitals,
            Self::OneTimeCode(_) => Keyboard::Code,
            Self::Number(rule) if rule.allows_negative() => Keyboard::Text,
            Self::Number(rule) if rule.decimals() == 0 => Keyboard::Digits,
            Self::Money(rule) if rule.allows_negative() => Keyboard::Text,
            Self::Money(rule) if rule.currency().decimals == 0 => Keyboard::Digits,
            Self::Number(_) | Self::Money(_) => Keyboard::Decimal,
            _ => Keyboard::Text,
        }
    }

    /// Yazı her dilde soldan sağa mı durur? E-posta, telefon, parola, renk ve kimlik, hesap veya kart
    /// gibi numaralar için evet.\
    /// Does the text run left to right in every language? Yes for email, phone, password, color and
    /// numbers such as those of an identity, an account or a card.
    #[must_use]
    pub const fn is_left_to_right(&self) -> bool {
        matches!(
            self,
            Self::Email
                | Self::Phone
                | Self::IdentityNumber
                | Self::Iban
                | Self::TaxNumber(_)
                | Self::Plate
                | Self::PostalCode
                | Self::CardNumber
                | Self::OneTimeCode(_)
                | Self::Password(_)
                | Self::Color
        )
    }

    /// Alan bütün satırı kaplar mı? Uzun metin, IBAN, dosya ve çoklu seçim için evet; dar sütunda
    /// tamamı görünmezdi.\
    /// Does the field take the whole row? Yes for long text, IBAN, files and a multiple choice; they
    /// would not be seen whole in a narrow column.
    #[must_use]
    pub const fn is_wide(&self) -> bool {
        matches!(
            self,
            Self::LongText(_) | Self::Iban | Self::Files(..) | Self::Choices(_)
        )
    }

    /// Takvimde seçilebilen ilk ve son gün; takvimi olmayan alanda `None`.\
    /// The first and last day that can be chosen in the calendar; `None` for a field without one.
    #[must_use]
    pub fn days(&self) -> Option<(Option<Date>, Option<Date>)> {
        match self {
            Self::Date(rule) => Some(rule.days()),
            Self::DateTime(rule) => Some(rule.days()),
            _ => None,
        }
    }
}

/// Ekran klavyesi.\
/// On-screen keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Keyboard {
    /// Bütün harfler. Eksi sayı da bununla yazılır; bazı telefonların sayı klavyesinde eksi
    /// yoktur.\
    /// All letters. Negative numbers use it too; the number keyboard of some phones has no minus.
    Text,
    /// `@` işareti önde.\
    /// With the `@` sign in front.
    Email,
    /// Telefon tuşları.\
    /// Phone keys.
    Phone,
    /// Yalnız rakam.\
    /// Only digits.
    Digits,
    /// Rakam ve kesir işareti.\
    /// Digits and the decimal mark.
    Decimal,
    /// Büyük harf ve rakam; telefon yazılanı düzeltmez.\
    /// Capital letters and digits; the phone does not correct what is typed.
    Capitals,
    /// Yalnız rakam; telefon, SMS'le gelen kodu önerir.\
    /// Only digits; the phone offers the code that came by SMS.
    Code,
}

/// Formun bir alanı: adı, türü ve zorunlu olup olmadığı.\
/// A field of the form: its name, its kind and whether it is required.
#[derive(Debug, Clone)]
pub struct Field {
    pub(crate) name: &'static str,
    pub(crate) kind: Kind,
    pub(crate) required: bool,
    pub(crate) private: bool,
    pub(crate) checks: Vec<fn(&Value) -> Option<Code>>,
}

macro_rules! fields {
    ($($(#[$doc:meta])* $name:ident($($rule:ident: $type:ty),*) = $kind:expr;)*) => {
        $($(#[$doc])*
        #[must_use]
        pub const fn $name(name: &'static str $(, $rule: $type)*) -> Self {
            Self::new(name, $kind)
        })*
    };
}

impl Field {
    /// Verilen türde bir alan.\
    /// A field of the given kind.
    #[must_use]
    pub const fn new(name: &'static str, kind: Kind) -> Self {
        Self {
            name,
            kind,
            required: false,
            private: false,
            checks: Vec::new(),
        }
    }

    fields! {
        /// Tek satırlık metin; uzunluğu [`text_with`](Self::text_with) ile sınırlanır.\
        /// Text on one line; its length is limited with [`text_with`](Self::text_with).
        text() = Kind::Text(TextRule::new());
        /// Uzunluğu sınırlı, tek satırlık metin.\
        /// Text on one line with a limited length.
        text_with(rule: TextRule) = Kind::Text(rule);
        /// Çok satırlı metin.\
        /// Text on several lines.
        long_text(rule: TextRule) = Kind::LongText(rule);
        /// Parola. Baştaki ve sondaki boşluk da parolanın parçasıdır.\
        /// Password. The spaces at the start and end are part of it too.
        password(rule: TextRule) = Kind::Password(rule.keep_spaces());
        /// E-posta adresi.\
        /// Email address.
        email() = Kind::Email;
        /// Telefon numarası.\
        /// Phone number.
        phone() = Kind::Phone;
        /// T.C. kimlik numarası.\
        /// Turkish ID number.
        identity_number() = Kind::IdentityNumber;
        /// IBAN.\
        /// IBAN.
        iban() = Kind::Iban;
        /// Vergi numarası.\
        /// Tax number.
        tax_number(rule: TaxNumberRule) = Kind::TaxNumber(rule);
        /// Araç plakası.\
        /// Vehicle number plate.
        plate() = Kind::Plate;
        /// Posta kodu.\
        /// Postal code.
        postal_code() = Kind::PostalCode;
        /// Banka veya kredi kartı numarası. Değeri saklamayın.\
        /// Bank or credit card number. Do not store the value.
        card_number() = Kind::CardNumber;
        /// Tek kullanımlık kod.\
        /// One-time code.
        one_time_code(rule: OneTimeCodeRule) = Kind::OneTimeCode(rule);
        /// Sayı.\
        /// Number.
        number(rule: NumberRule) = Kind::Number(rule);
        /// Para.\
        /// Money.
        money(rule: MoneyRule) = Kind::Money(rule);
        /// Gün.\
        /// Day.
        date(rule: DateRule) = Kind::Date(rule);
        /// Saat.\
        /// Time.
        time(rule: TimeRule) = Kind::Time(rule);
        /// Tarih ve saat.\
        /// Date with time.
        date_time(rule: DateTimeRule) = Kind::DateTime(rule);
        /// Renk.\
        /// Color.
        color() = Kind::Color;
        /// Onay kutusu veya açma kapama. Zorunluysa işaretlenmesi gerekir.\
        /// Checkbox or switch. If it is required it must be ticked.
        checkbox() = Kind::Checkbox;
        /// Tek seçim.\
        /// Single choice.
        choice() = Kind::Choice;
        /// Çoklu seçim.\
        /// Multiple choice.
        choices(count: CountRule) = Kind::Choices(count);
        /// Dosyalar.\
        /// Files.
        files(rule: FileRule, count: CountRule) = Kind::Files(rule, count);
        /// Sürgü; en küçük değerinden başlar.\
        /// Slider; it starts from its smallest value.
        slider(slider: Slider) = Kind::Slider(slider);
    }

    /// Uygulamanın kendi kuralıyla okunan yazı.\
    /// Text read with the app's own rule.
    #[must_use]
    pub fn own<R>(name: &'static str, rule: R) -> Self
    where
        R: Rule + Send + Sync + 'static,
        R::Value: Into<Value>,
    {
        Self::new(name, Kind::Own(OwnRule(Arc::new(rule))))
    }

    /// Alanı zorunlu yapar.\
    /// Makes the field required.
    #[must_use]
    pub fn required(self) -> Self {
        Self {
            required: true,
            ..self
        }
    }

    /// Alanı taslağa yazılmaz yapar. Parola, tek kullanımlık kod, kart numarası ve dosya zaten
    /// yazılmaz.\
    /// Keeps the field out of the draft. A password, a one-time code, a card number and files are
    /// left out already.
    #[must_use]
    pub fn private(self) -> Self {
        Self {
            private: true,
            ..self
        }
    }

    /// Alan, formun taslağına yazılmıyor mu?\
    /// Is the field left out of the draft of the form?
    #[must_use]
    pub const fn is_private(&self) -> bool {
        self.private
            || matches!(
                self.kind,
                Kind::Password(_) | Kind::OneTimeCode(_) | Kind::CardNumber | Kind::Files(..)
            )
    }

    /// Okunan değere uygulamanın kuralını ekler. Boş alanda çalışmaz.\
    /// Adds the app's rule to the value read. It does not run on an empty field.
    #[must_use]
    pub fn check(mut self, rule: fn(&Value) -> Option<Code>) -> Self {
        self.checks.push(rule);
        self
    }

    /// Alanın adı.\
    /// The name of the field.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Alanın türü.\
    /// The kind of the field.
    #[must_use]
    pub const fn kind(&self) -> &Kind {
        &self.kind
    }

    /// Alan zorunlu mu?\
    /// Is the field required?
    #[must_use]
    pub const fn is_required(&self) -> bool {
        self.required
    }
}
