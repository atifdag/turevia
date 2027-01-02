//! Giriş kuralları.\
//! The rules of signing in.

use turevia_audit::Who;
use turevia_db::{Column, Error, Id, Result, Table};
use turevia_validation::Kind;

use crate::{Accounts, session};

/// `system` veya kurumun numarası.\
/// `system` or the number of the tenant.
const PLACE: Column<String> = Column::text("place", 36);
const METHODS: Column<Option<String>> = Column::text("methods", 1000);
const TWO_STEPS: Column<bool> = Column::new("two_steps");
const EMAIL_CODE: Column<bool> = Column::new("email_code");
pub(crate) const RULES: Table = Table::new(
    "turevia_sign_in_rules",
    &[&PLACE, &METHODS, &TWO_STEPS, &EMAIL_CODE],
)
.key(&["place"]);

const SYSTEM: &str = "system";

/// Hangi yöntemlerle ve kaç adımda girileceği. Sistem kuralı koyar, kurum onu yalnız sıkılaştırır.\
/// With which methods and in how many steps people sign in. The system sets the rule and a tenant can only make
/// it tighter.
///
/// ```
/// use turevia_account::Rules;
///
/// // Yalnız parolayla, iki adımda; e-postaya gelen kod ikinci adım sayılmaz.
/// // Only with a password, in two steps; a code that comes by e-mail does not count as the second step.
/// let rules = Rules::new().only(["password"]).two_steps().without_email_code();
/// # let _ = rules;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct Rules {
    /// `None` bütün yöntemlerdir.\
    /// `None` is all methods.
    methods: Option<Vec<String>>,
    two_steps: bool,
    email_code: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Self::new()
    }
}

impl Rules {
    /// Bütün yöntemler açık, ikinci adım kişinin seçimine bağlı.\
    /// All methods are open and the second step is the person's choice.
    pub const fn new() -> Self {
        Self {
            methods: None,
            two_steps: false,
            email_code: true,
        }
    }

    /// Yalnız adları verilen yöntemler.\
    /// Only the methods with the given names.
    pub fn only<T: Into<String>>(mut self, methods: impl IntoIterator<Item = T>) -> Self {
        let mut methods: Vec<String> = methods.into_iter().map(Into::into).collect();
        methods.sort();
        methods.dedup();
        self.methods = Some(methods);
        self
    }

    /// Herkes iki adımda girer.\
    /// Everyone signs in with two steps.
    pub const fn two_steps(mut self) -> Self {
        self.two_steps = true;
        self
    }

    /// E-postaya gelen kod ikinci adım sayılmaz; kişi doğrulama uygulaması veya telefon ekler.\
    /// A code that comes by e-mail does not count as the second step; the person adds an authenticator app or a
    /// phone.
    pub const fn without_email_code(mut self) -> Self {
        self.email_code = false;
        self
    }

    /// Bu yöntemle girilebilir mi?\
    /// Can a person sign in with this method?
    #[must_use]
    pub fn allows(&self, method: &str) -> bool {
        let all = self.methods.as_ref();
        all.is_none_or(|all| all.iter().any(|one| one == method))
    }

    /// İki adım zorunlu mu?\
    /// Are two steps required?
    #[must_use]
    pub const fn needs_two(&self) -> bool {
        self.two_steps
    }

    /// E-postaya gelen kod ikinci adım sayılır mı?\
    /// Does a code that comes by e-mail count as the second step?
    #[must_use]
    pub const fn takes_email_code(&self) -> bool {
        self.email_code
    }

    /// Adları verilen yöntemler; `None` hepsidir.\
    /// The methods that were given; `None` is all of them.
    #[must_use]
    pub fn methods(&self) -> Option<&[String]> {
        self.methods.as_deref()
    }

    /// İki kuralın sıkı olanları birlikte.\
    /// The tighter parts of the two rules together.
    fn with(self, own: Self) -> Self {
        let methods = match (self.methods, own.methods) {
            (Some(mut all), Some(own)) => {
                all.retain(|one| own.contains(one));
                Some(all)
            }
            (all, own) => all.or(own),
        };
        Self {
            methods,
            two_steps: self.two_steps || own.two_steps,
            email_code: self.email_code && own.email_code,
        }
    }
}

impl Accounts {
    async fn rules_at(&self, place: &str) -> Result<Rules> {
        let own = RULES.select().filter(PLACE.is(place));
        let Some(row) = self.db.first(&own).await? else {
            return Ok(Rules::new());
        };
        let methods = row.get(&METHODS).map(|all| {
            let names = all.split(' ').filter(|name| !name.is_empty());
            names.map(str::to_owned).collect()
        });
        Ok(Rules {
            methods,
            two_steps: row.get(&TWO_STEPS),
            email_code: row.get(&EMAIL_CODE),
        })
    }

    /// Geçerli kurallar: kurum verilirse sistemin ve kurumun kurallarından sıkı olanlar, verilmezse
    /// sistemin.\
    /// The rules that hold: with a tenant the tighter of those of the system and the tenant, without one those
    /// of the system.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn rules(&self, tenant: Option<Id>) -> Result<Rules> {
        let system = self.rules_at(SYSTEM).await?;
        let Some(tenant) = tenant else {
            return Ok(system);
        };
        Ok(system.with(self.rules_at(&tenant.to_string()).await?))
    }

    /// Sistemin kurallarını yazar. Yeni kurala uymayan oturumlar kapanır.\
    /// Writes the rules of the system. The sessions that do not fit the new rule are closed.
    ///
    /// # Errors
    ///
    /// Hiçbir yöntem kalmıyorsa veya veritabanına ulaşılamazsa.\
    /// If no method is left or the database cannot be reached.
    pub async fn set_system_rules(&self, who: &Who, rules: &Rules) -> Result<()> {
        self.set_rules(who, None, rules).await
    }

    /// Kurumun kurallarını yazar. Kurum yalnız sıkılaştırabilir; sistemin kapattığı yöntemi açamaz. Yeni
    /// kurala uymayan oturumlar kapanır.\
    /// Writes the rules of a tenant. A tenant can only make them tighter; it cannot open a method the system
    /// closed. The sessions that do not fit the new rule are closed.
    ///
    /// # Errors
    ///
    /// Kural sistemin kapattığı bir yöntemi açıyorsa veya hiçbir yöntem kalmıyorsa `methods` alanının
    /// hatası; veritabanına ulaşılamazsa da hata.\
    /// An error of the field `methods` if the rule opens a method the system closed or no method is left; also
    /// an error if the database cannot be reached.
    pub async fn set_tenant_rules(&self, who: &Who, tenant: Id, rules: &Rules) -> Result<()> {
        self.set_rules(who, Some(tenant), rules).await
    }

    async fn set_rules(&self, who: &Who, tenant: Option<Id>, rules: &Rules) -> Result<()> {
        let methods = rules.methods.clone().unwrap_or_default();
        let system = self.rules(None).await?;
        let open = tenant.is_none() || methods.iter().all(|one| system.allows(one));
        let valid = methods.iter().all(|one| is_name(one));
        if !open || !valid || rules.methods.as_ref().is_some_and(Vec::is_empty) {
            let error = turevia_validation::Error::new(turevia_validation::Code::NotAccepted);
            return Err(Error::refused("methods", error));
        }
        let place = tenant.map_or_else(|| SYSTEM.to_owned(), |tenant| tenant.to_string());
        let mut work = self.trail.begin(&self.db, who).await?;
        let set = |write: turevia_db::Write| {
            let all = rules.methods.as_ref().map(|all| all.join(" "));
            let write = write.set(&METHODS, all).set(&TWO_STEPS, rules.two_steps);
            write.set(&EMAIL_CODE, rules.email_code)
        };
        let change = set(RULES.update(PLACE.is(place.as_str())));
        match work.run(&change).await {
            Err(error) if error.kind() == Kind::NotFound => {
                work.run(&set(RULES.insert()).set(&PLACE, place)).await?;
            }
            done => {
                done?;
            }
        }
        let within = |filter| match tenant {
            Some(tenant) => session::TENANT.is(tenant).and(filter),
            None => filter,
        };
        if !methods.is_empty() {
            let other = session::METHOD.is_one_of(methods.iter().map(String::as_str));
            self.close_in(&mut work, within(other.not()), "rules_changed")
                .await?;
        }
        if rules.two_steps {
            let few = session::STEPS.less(2);
            self.close_in(&mut work, within(few), "rules_changed")
                .await?;
        }
        work.commit().await
    }
}

/// Yöntem adında boşluk bulunmaz; adlar tabloda boşlukla ayrılır.\
/// The name of a method has no space; the names are separated by spaces in the table.
pub(crate) fn is_name(name: &str) -> bool {
    let letter = |one: u8| one.is_ascii_lowercase() || one.is_ascii_digit() || one == b'_';
    !name.is_empty() && name.len() <= 40 && name.bytes().all(letter)
}
