//! Yönetim ekranlarının formları ve yazıları. Ekran ile sunucu aynı formu kurar.\
//! The forms and the texts of the management screens. The screen and the server build the same form.

use std::collections::BTreeSet;
use std::sync::Mutex;

use turevia_audit::Told as Kept;
use turevia_data::TreeItem;
use turevia_form::{Field, Form, Value, Values};
use turevia_locale::{Locale, fill};
use turevia_messages::Words;
use turevia_screens::{SettingGroup, SettingLine};
use turevia_validation::{CountRule, NumberRule, TextRule};

use crate::{Book, BookMember, BookUnit, Extent, MANAGE, MenuChange, Role, manage};

/// Sıranın tutulduğu, ekranda görünmeyen alan.\
/// The field that keeps the order; it is not seen on the screen.
const ORDER: &str = "order";
/// Seçeneklerde “izin yok”, “uygulamadaki gibi” ve “gizli”. İzin adlarına benzemesinler diye `=` ile başlar.\
/// “Not allowed”, “as in the app” and “hidden” among the options. They start with `=` so that they do not look
/// like the name of a permission.
const NONE: &str = "=none";
const READY: &str = "=ready";
const HIDDEN: &str = "=hidden";

/// Ekranda adı yazılacak şey; okunur yazıyı uygulama verir.\
/// Something whose name is written on the screen; the app gives the readable text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Told<'a> {
    /// Modül.\
    /// A module.
    Module(&'a str),
    /// Modülün açıklaması; istenmiyorsa `None` verilir.\
    /// The explanation of a module; `None` is given if it is not wanted.
    ModuleHelp(&'a str),
    /// İzin.\
    /// A permission.
    Permission(&'a str),
    /// İznin açıklaması; istenmiyorsa `None` verilir.\
    /// The explanation of a permission; `None` is given if it is not wanted.
    PermissionHelp(&'a str),
    /// Hazır rol.\
    /// A ready role.
    Role(&'a str),
    /// Menü satırı.\
    /// A row of the menu.
    MenuRow(&'a str),
    /// Davet iletisinin dili, kısaltmasıyla: `tr`.\
    /// The language of the invitation message with its short name: `tr`.
    Language(&'a str),
}

/// Yazıyı uygulamadan alır; bilmiyorsa hazır yönetim modülünün yazısını, o da yoksa kısa adı verir.\
/// Takes the text from the app; if the app does not know it gives the text of the ready management module, and if
/// there is none, the short name.
fn named(told: Told<'_>, locale: &Locale, tell: &impl Fn(Told<'_>) -> Option<String>) -> String {
    if let Some(text) = tell(told) {
        return text;
    }
    let words = Words::of(locale);
    let id = match told {
        Told::Module(id) | Told::ModuleHelp(id) | Told::Permission(id) => id,
        Told::PermissionHelp(id) | Told::Role(id) => id,
        Told::MenuRow(id) | Told::Language(id) => id,
    };
    let ready = [
        (MANAGE.name(), words.management),
        ("manage.administrator", words.administrator),
        (manage::ROLES.name(), words.manage_roles),
        (manage::MEMBERS.name(), words.manage_members),
        (manage::UNITS.name(), words.manage_units),
        (manage::MENU.name(), words.manage_menu),
        (manage::MODULES.name(), words.manage_modules),
    ];
    let ready = ready.iter().find(|(one, _)| *one == id);
    ready.map_or(id, |(_, text)| text).to_owned()
}

/// Formun alan adları program boyunca durur. Sunucudan gelen adlar kodda tanımlı olduğu için sayıları azdır;
/// her ad bir kez saklanır.\
/// The field names of a form stay for the whole run. The names that come from the server are defined in its code,
/// so there are few of them; each name is kept once.
fn kept(name: &str) -> &'static str {
    static NAMES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let mut names = NAMES.lock().unwrap_or_else(|broken| broken.into_inner());
    if let Some(name) = names.get(name) {
        return name;
    }
    let name: &'static str = Box::leak(name.to_owned().into_boxed_str());
    names.insert(name);
    name
}

/// İznin formdaki alanı; rolün öteki alanlarıyla karışmaz.\
/// The field of a permission in the form; it is not mixed up with the other fields of the role.
fn field_of(permission: &str) -> &'static str {
    kept(&format!("permission:{permission}"))
}

const fn extent_text(extent: Extent, words: &Words) -> &'static str {
    match extent {
        Extent::Own => words.extent_own,
        Extent::Unit => words.extent_unit,
        Extent::All => words.extent_all,
    }
}

/// Bir yönetim ekranı: değerleri tutan form ve ayar ekranıyla çizilen bölümler.\
/// A management screen: the form that holds the values and the parts that are drawn with the settings screen.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Screen {
    /// Değerler.\
    /// The values.
    pub form: Form,
    /// Bölümler ve satırları.\
    /// The parts and their rows.
    pub groups: Vec<SettingGroup>,
}

/// Ekrana alanları ve satırlarını birlikte ekler.\
/// Adds the fields and their rows to a screen together.
#[derive(Default)]
struct Draft {
    fields: Vec<Field>,
    values: Vec<(&'static str, Value)>,
    groups: Vec<SettingGroup>,
}

impl Draft {
    fn group(&mut self, title: impl Into<String>) {
        self.groups.push(SettingGroup {
            title: title.into(),
            settings: Vec::new(),
        });
    }

    fn line(&mut self, field: Field, value: Option<Value>, line: SettingLine) {
        self.values.extend(value.map(|value| (line.name, value)));
        self.fields.push(field);
        if let Some(group) = self.groups.last_mut() {
            group.settings.push(line);
        }
    }

    fn done(self, locale: &Locale) -> Screen {
        let mut form = Form::new(*locale, self.fields);
        for (name, value) in self.values {
            form.set(name, value);
        }
        Screen {
            form,
            groups: self.groups,
        }
    }
}

impl Book {
    /// Modüller ekranı: her modülün açma düğmesi. Kapatılamayan modül kilitli yazılır ve değişmez.\
    /// The modules screen: a switch for each module. A module that cannot be closed has a note and does not change.
    ///
    /// ```
    /// use turevia_access::{Book, Told};
    /// use turevia_locale::Locale;
    ///
    /// let text = r#"{"modules":[{"name":"sales","is_open":true,"is_fixed":false}]}"#;
    /// let book = Book::read(text).unwrap();
    /// let screen = book.module_screen(&Locale::ENGLISH, |told| match told {
    ///     Told::Module("sales") => Some("Sales".to_owned()),
    ///     _ => None,
    /// });
    /// assert!(screen.form.is_on("sales"));
    /// assert_eq!(screen.groups[0].settings[0].label, "Sales");
    /// ```
    #[must_use]
    pub fn module_screen(
        &self,
        locale: &Locale,
        tell: impl Fn(Told<'_>) -> Option<String>,
    ) -> Screen {
        let words = Words::of(locale);
        let mut draft = Draft::default();
        draft.group(words.modules);
        for module in &self.modules {
            let name = kept(&module.name);
            let mut line = SettingLine::new(name, named(Told::Module(name), locale, &tell));
            line.help = tell(Told::ModuleHelp(name));
            if module.is_fixed {
                line.source = words.always_open.to_owned();
            }
            let on = Value::Flag(module.is_open || module.is_fixed);
            draft.line(Field::checkbox(name), Some(on), line);
        }
        draft.done(locale)
    }

    /// Modüller ekranından gelen değerler.\
    /// The values that came from the modules screen.
    #[must_use]
    pub fn modules_in(&self, values: &Values) -> Vec<(String, bool)> {
        let open = self.modules.iter().filter(|one| !one.is_fixed);
        open.map(|one| (one.name.clone(), values.flag(&one.name)))
            .collect()
    }

    /// Rol ekranı: rolün adı, düzeyi ve modül modül izinleri. `role` verilmezse yeni rol eklenir. Kişinin
    /// veremeyeceği izin yalnız rolde zaten varsa görünür; kaldırılabilir ama genişletilemez.\
    /// The role screen: the name of the role, its level and its permissions module by module. A new role is added if
    /// `role` is not given. A permission the person cannot give is seen only if it is already in the role; it can be
    /// taken out but not widened.
    #[must_use]
    pub fn role_screen(
        &self,
        role: Option<&Role>,
        locale: &Locale,
        tell: impl Fn(Told<'_>) -> Option<String>,
    ) -> Screen {
        let words = Words::of(locale);
        let mut draft = Draft::default();
        draft.group(words.role);
        let name = Field::text_with("name", TextRule::new().max(120)).required();
        let value = role.and_then(|one| one.name.clone()).map(Value::Text);
        draft.line(name, value, SettingLine::new("name", words.role_name));
        let rule = NumberRule::new(0).min(1).max(i64::from(self.highest));
        let value = role.map(|one| Value::Number(i64::from(one.level)));
        let line = SettingLine::new("level", words.role_level).help(words.role_level_help);
        draft.line(Field::number("level", rule).required(), value, line);
        let mut module = None;
        for offer in &self.offers {
            let held = role.and_then(|role| {
                let held = role.gives.iter().find(|(name, _)| *name == offer.name);
                held.map(|(_, extent)| *extent)
            });
            let mut extents = offer.extents.clone();
            extents.extend(held);
            extents.sort_unstable();
            extents.dedup();
            if extents.is_empty() {
                continue;
            }
            if module != Some(&offer.module) {
                module = Some(&offer.module);
                draft.group(named(Told::Module(&offer.module), locale, &tell));
            }
            let field = field_of(&offer.name);
            let label = named(Told::Permission(&offer.name), locale, &tell);
            let mut line = SettingLine::new(field, label);
            line.help = tell(Told::PermissionHelp(&offer.name));
            let options = extents.iter();
            let options = options.map(|one| (one.id().to_owned(), extent_text(*one, words)));
            let options = [(NONE.to_owned(), words.extent_none)]
                .into_iter()
                .chain(options);
            line.options = options.map(|(id, text)| (id, text.to_owned())).collect();
            let value = held.map_or(NONE, Extent::id).to_owned();
            let value = Some(Value::Choice(value));
            draft.line(Field::choice(field).required(), value, line);
        }
        draft.done(locale)
    }

    /// Rol ekranından gelen izinler.\
    /// The permissions that came from the role screen.
    #[must_use]
    pub fn gives_in(&self, values: &Values) -> Vec<(String, Extent)> {
        let all = self.offers.iter().filter_map(|offer| {
            let extent = values.choice(field_of(&offer.name))?.parse().ok()?;
            Some((offer.name.clone(), extent))
        });
        all.collect()
    }

    /// Rolün görünen adı.\
    /// The visible name of a role.
    #[must_use]
    pub fn role_name(
        &self,
        key: &str,
        locale: &Locale,
        tell: impl Fn(Told<'_>) -> Option<String>,
    ) -> String {
        let own = self.roles.iter().find(|one| one.key == key);
        let own = own.and_then(|one| one.name.clone());
        own.unwrap_or_else(|| named(Told::Role(key), locale, &tell))
    }

    /// Birimin görünen adı; üst birimleriyle birlikte yazar: “Satış / Batı”.\
    /// The visible name of a unit; it is written with the units above it: “Sales / West”.
    #[must_use]
    pub fn unit_name(&self, id: &str) -> String {
        let mut names = Vec::new();
        let mut at = self.units.iter().find(|one| one.id == id);
        while let Some(unit) = at.filter(|_| names.len() < self.units.len()) {
            names.push(unit.name.as_str());
            let above = unit.parent.as_ref();
            at = above.and_then(|above| self.units.iter().find(|one| one.id == *above));
        }
        names.reverse();
        names.join(" / ")
    }

    /// Üye ekranı: kişinin rolleri ve birimi. `member` verilmezse davet ekranıdır ve e-posta ile iletinin dilini
    /// de sorar. Kişinin veremeyeceği rol yalnız üyede zaten varsa görünür.\
    /// The member screen: the roles and the unit of a person. If `member` is not given it is the invitation screen
    /// and asks for the email and the language of the message too. A role the person cannot give is seen only if the
    /// member already has it.
    #[must_use]
    pub fn member_screen(
        &self,
        member: Option<&BookMember>,
        locale: &Locale,
        tell: impl Fn(Told<'_>) -> Option<String>,
    ) -> Screen {
        let words = Words::of(locale);
        let mut draft = Draft::default();
        draft.group(member.map_or(words.invite, |_| words.members));
        if member.is_none() {
            let line = SettingLine::new("email", words.email);
            draft.line(Field::email("email").required(), None, line);
            let all = Locale::offered().iter().map(|one| one.id);
            let all = all.map(|id| (id.to_owned(), named(Told::Language(id), locale, &tell)));
            let line = SettingLine::new("language", words.language).options(all.collect());
            let value = Value::Choice(locale.id.to_owned());
            draft.line(Field::choice("language").required(), Some(value), line);
        }
        let held = member.map_or(&[][..], |one| one.roles.as_slice());
        let open = self.roles.iter().map(|one| &one.key);
        let open = open.filter(|key| self.givable.contains(key) || held.contains(key));
        let options = open.map(|key| (key.clone(), self.role_name(key, locale, &tell)));
        let line = SettingLine::new("roles", words.roles).options(options.collect());
        // Rolsüz üye olmaz; üyelik ayrı bir düğmeyle biter.
        // There is no member without a role; the membership ends with a button of its own.
        let field = Field::choices("roles", CountRule::new().min(1)).required();
        draft.line(field, Some(Value::Choices(held.to_vec())), line);
        if !self.units.is_empty() {
            let line = SettingLine::new("unit", words.unit).options(self.unit_options(None));
            let value = member.and_then(|one| one.unit.clone()).map(Value::Choice);
            draft.line(Field::choice("unit"), value, line);
        }
        draft.done(locale)
    }

    /// Birim ekranı: adı ve üst birimi. `unit` verilmezse yeni birim eklenir. Birim kendi altına
    /// taşınamayacağı için altındakiler seçeneklerde bulunmaz.\
    /// The unit screen: its name and the unit above it. A new unit is added if `unit` is not given. A unit cannot be
    /// moved below itself, so those below it are not among the options.
    #[must_use]
    pub fn unit_screen(&self, unit: Option<&BookUnit>, locale: &Locale) -> Screen {
        let words = Words::of(locale);
        let mut draft = Draft::default();
        draft.group(words.unit);
        let name = Field::text_with("name", TextRule::new().max(120)).required();
        let value = unit.map(|one| Value::Text(one.name.clone()));
        draft.line(name, value, SettingLine::new("name", words.unit_name));
        let options = self.unit_options(unit.map(|one| one.id.as_str()));
        let line = SettingLine::new("parent", words.unit_above).options(options);
        let value = unit.and_then(|one| one.parent.clone()).map(Value::Choice);
        draft.line(Field::choice("parent"), value, line);
        draft.done(locale)
    }

    /// Seçilebilecek birimler; `without` verilirse o birim ve altındakiler dışarıda kalır.\
    /// The units that can be chosen; if `without` is given that unit and those below it are left out.
    fn unit_options(&self, without: Option<&str>) -> Vec<(String, String)> {
        let mut all = Vec::new();
        let mut waiting = self.below(None);
        waiting.reverse();
        while let Some(unit) = waiting.pop() {
            if Some(unit.id.as_str()) == without || all.len() > self.units.len() {
                continue;
            }
            all.push((unit.id.clone(), self.unit_name(&unit.id)));
            waiting.extend(self.below(Some(&unit.id)).into_iter().rev());
        }
        all
    }

    fn below(&self, above: Option<&str>) -> Vec<&BookUnit> {
        let all = self.units.iter();
        all.filter(|one| one.parent.as_deref() == above).collect()
    }

    /// Birimlerin ağacı; dört ortamın ağaç parçası çizer.\
    /// The tree of the units; the tree part of the four environments draws it.
    #[must_use]
    pub fn unit_tree(&self) -> Vec<TreeItem> {
        fn items(book: &Book, above: Option<&str>, depth: usize) -> Vec<TreeItem> {
            if depth > book.units.len() {
                return Vec::new();
            }
            let item = |unit: &BookUnit| {
                let below = items(book, Some(&unit.id), depth + 1);
                if below.is_empty() {
                    TreeItem::leaf(&unit.id, &unit.name)
                } else {
                    TreeItem::branch(&unit.id, &unit.name, below)
                }
            };
            book.below(above).into_iter().map(item).collect()
        }
        items(self, None, 0)
    }

    /// Menü ekranı: her satır uygulamadaki gibi kalır, gizlenir veya başka bir izne bağlanır. Satırların
    /// yanındaki taşıma düğmeleri [`move_row`](Self::move_row) çağırır.\
    /// The menu screen: each row stays as in the app, is hidden or is tied to another permission. The buttons next to
    /// the rows that move them call [`move_row`](Self::move_row).
    #[must_use]
    pub fn menu_screen(
        &self,
        locale: &Locale,
        tell: impl Fn(Told<'_>) -> Option<String>,
    ) -> Screen {
        let words = Words::of(locale);
        let mut draft = Draft::default();
        draft.group(words.menu);
        let permissions = self.offers.iter().map(|one| {
            let name = named(Told::Permission(&one.name), locale, &tell);
            let text = fill(words.menu_needs, locale, &[("name", name.as_str().into())]);
            (one.name.clone(), text)
        });
        let ready = [
            (READY.to_owned(), words.menu_as_ready.to_owned()),
            (HIDDEN.to_owned(), words.hidden_value.to_owned()),
        ];
        let options: Vec<_> = ready.into_iter().chain(permissions).collect();
        for row in &self.menu {
            let name = kept(&row.name);
            let mut line = SettingLine::new(name, named(Told::MenuRow(name), locale, &tell));
            line = line.options(options.clone());
            if let Some(section) = &row.section {
                line.source = named(Told::MenuRow(section), locale, &tell);
            }
            line.moves = Some((
                self.beside(name, true).is_some(),
                self.beside(name, false).is_some(),
            ));
            let value = match (&row.needs, row.is_open) {
                (_, false) => HIDDEN,
                (Some(needs), _) => needs,
                _ => READY,
            };
            let value = Some(Value::Choice(value.to_owned()));
            draft.line(Field::choice(name).required(), value, line);
        }
        draft.fields.push(Field::long_text(ORDER, TextRule::new()));
        let order = self.menu.iter().map(|one| one.name.as_str());
        let order = order.collect::<Vec<_>>().join("\n");
        draft.values.push((ORDER, Value::Text(order)));
        draft.done(locale)
    }

    /// Aynı bölümde satırın bir öncesi veya sonrası.\
    /// The row before or after a row in the same section.
    fn beside(&self, name: &str, up: bool) -> Option<usize> {
        let at = self.menu.iter().position(|one| one.name == name)?;
        let section = &self.menu[at].section;
        let same = |one: &usize| self.menu[*one].section == *section;
        if up {
            (0..at).rev().find(same)
        } else {
            (at + 1..self.menu.len()).find(same)
        }
    }

    /// Menü satırını kendi bölümünde bir yukarı veya aşağı taşır ve ekranı yeniden hazırlar; formda seçilmiş
    /// değerler durur.\
    /// Moves a menu row up or down by one within its own section and prepares the screen again; the values chosen in
    /// the form stay.
    pub fn move_row(
        &mut self,
        screen: &mut Screen,
        name: &str,
        up: bool,
        tell: impl Fn(Told<'_>) -> Option<String>,
    ) {
        let at = self.menu.iter().position(|one| one.name == name);
        let (Some(at), Some(beside)) = (at, self.beside(name, up)) else {
            return;
        };
        self.menu.swap(at, beside);
        let new = self.menu_screen(screen.form.locale(), tell);
        screen.form.set(ORDER, new.form.text(ORDER));
        screen.groups = new.groups;
    }

    /// Menü ekranından gelen satırlar, yeni sıralarıyla.\
    /// The rows that came from the menu screen, in their new order.
    #[must_use]
    pub fn menu_in(&self, values: &Values) -> Vec<MenuChange> {
        let order = values.text(ORDER).unwrap_or_default();
        let change = |name: &str| {
            let change = MenuChange::new(name);
            match values.choice(name) {
                Some(HIDDEN) => change.closed(),
                Some(READY) | None => change,
                Some(needs) => change.needs(needs),
            }
        };
        order.lines().map(change).collect()
    }
}

/// Yetki değişikliklerinin iz listesindeki yazıları: bölümün, alanın, modülün, iznin ve hazır rolün adı.
/// Yetkiyle ilgisi olmayan için `None` verir; uygulama kendi yazısını arar.\
/// The texts of the changes of roles and permissions in the list of the record of changes: the names of the section,
/// the field, the module, the permission and the ready role. It gives `None` for what has nothing to do with them,
/// and the app looks for its own text.
///
/// ```
/// use turevia_access::history_text;
/// use turevia_audit::Told as Kept;
/// use turevia_locale::Locale;
///
/// let text = |told| history_text(told, &Locale::ENGLISH, |_| None);
/// assert_eq!(text(Kept::Subject("turevia_tenant_units")).as_deref(), Some("Units"));
/// assert_eq!(text(Kept::Subject("customers")), None);
/// ```
#[must_use]
pub fn history_text(
    told: Kept<'_>,
    locale: &Locale,
    tell: impl Fn(Told<'_>) -> Option<String>,
) -> Option<String> {
    let words = Words::of(locale);
    let section = |subject: &str| {
        let name = subject.strip_prefix("turevia_")?;
        Some(match name.strip_prefix("tenant_").unwrap_or(name) {
            "modules" => words.modules,
            "roles" => words.roles,
            "role_permissions" => words.role_permissions,
            "given_roles" => words.member_roles,
            "units" => words.units,
            "unit_members" => words.member_units,
            "shares" => words.shared_records,
            "menu" => words.menu,
            "invited_roles" => words.invite_roles,
            _ => return None,
        })
    };
    let text = match told {
        Kept::Subject(subject) => section(subject)?.to_owned(),
        Kept::Record { subject, id } => {
            section(subject)?;
            match subject.rsplit('_').next() {
                Some("modules") => named(Told::Module(id), locale, &tell),
                Some("menu") => named(Told::MenuRow(id), locale, &tell),
                _ => return None,
            }
        }
        Kept::Field { subject, name } => {
            section(subject)?;
            let text = match name {
                "module" => words.modules,
                "is_open" => words.is_open,
                "name" if subject.ends_with("roles") => words.role_name,
                "name" if subject.ends_with("units") => words.unit_name,
                "level" => words.role_level,
                "permission" | "needs" => words.permission,
                "extent" => words.extent,
                "account" => words.who,
                "role" => words.role,
                "roles" => words.roles,
                "unit" => words.unit,
                "parent" => words.unit_above,
                "place" => words.order,
                _ => return None,
            };
            text.to_owned()
        }
        Kept::Value {
            subject,
            name,
            value,
            ..
        } => {
            section(subject)?;
            match name {
                "module" => named(Told::Module(value), locale, &tell),
                "permission" | "needs" => named(Told::Permission(value), locale, &tell),
                "role" => named(Told::Role(value), locale, &tell),
                "extent" => extent_text(value.parse().ok()?, words).to_owned(),
                _ => return None,
            }
        }
        _ => return None,
    };
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MenuLine, Offer};

    fn silent(_: Told<'_>) -> Option<String> {
        None
    }

    fn offer(name: &str, extents: &[Extent]) -> Offer {
        Offer {
            module: "sales".to_owned(),
            name: name.to_owned(),
            extents: extents.to_vec(),
        }
    }

    fn row(name: &str, section: Option<&str>) -> MenuLine {
        MenuLine {
            name: name.to_owned(),
            section: section.map(str::to_owned),
            is_open: true,
            needs: None,
        }
    }

    /// Neden: kişinin veremediği izin ekranda hiç görünmezse kaydedince rolden sessizce silinir. Nasıl: kendinde
    /// olmayan ama rolde duran izin, kendinde olmayan başka izin ve verebildiği izin yan yana konur.\
    /// Why: if a permission the person cannot give is not seen on the screen at all, it is silently taken out of the
    /// role when saved. How: a permission that is in the role though they do not have it, another they do not have
    /// and one they can give are put side by side.
    #[test]
    fn a_held_permission_is_not_lost() {
        let book = Book {
            offers: vec![
                offer("held", &[]),
                offer("closed", &[]),
                offer("open", &[Extent::Own, Extent::Unit]),
            ],
            highest: 9,
            ..Book::default()
        };
        let role = Role {
            key: "1".to_owned(),
            name: Some("Clerk".to_owned()),
            level: 5,
            gives: vec![("held".to_owned(), Extent::All)],
        };
        let mut screen = book.role_screen(Some(&role), &Locale::ENGLISH, silent);
        let names: Vec<_> = screen.form.fields().map(Field::name).collect();
        let all = ["name", "level", "permission:held", "permission:open"];
        assert_eq!(names, all);
        screen.form.choose("permission:open", Some("unit"));
        let gives = book.gives_in(&screen.form.values());
        let expected = [
            ("held".to_owned(), Extent::All),
            ("open".to_owned(), Extent::Unit),
        ];
        assert_eq!(gives, expected);
        screen.form.write("level", "10");
        screen.form.leave("level");
        assert!(screen.form.error("level").is_some());
    }

    /// Neden: satır başka bölüme kayarsa veya taşırken seçimler silinirse yönetici işini baştan yapar. Nasıl:
    /// bir satır gizlenir, yanındaki taşınır; sıraya, düğmelere ve seçime bakılır.\
    /// Why: if a row slides into another section or the choices are lost while moving, the administrator does the work
    /// again. How: a row is hidden and the one next to it is moved; the order, the buttons and the choice are looked
    /// at.
    #[test]
    fn a_menu_row_moves_within_its_section() {
        let mut book = Book {
            menu: vec![
                row("sales", None),
                row("/a", Some("sales")),
                row("/b", Some("sales")),
                row("/help", None),
            ],
            ..Book::default()
        };
        let mut screen = book.menu_screen(&Locale::ENGLISH, silent);
        let moves = |screen: &Screen| -> Vec<_> {
            let rows = screen.groups[0].settings.iter();
            rows.map(|one| one.moves.expect("taşınır")).collect()
        };
        let all = [(false, true), (false, true), (true, false), (true, false)];
        assert_eq!(moves(&screen), all);
        screen.form.choose("/a", Some(HIDDEN));
        book.move_row(&mut screen, "/b", true, silent);
        book.move_row(&mut screen, "/b", true, silent);
        book.move_row(&mut screen, "/help", true, silent);
        let changes = book.menu_in(&screen.form.values());
        let expected = [
            MenuChange::new("/help"),
            MenuChange::new("/b"),
            MenuChange::new("/a").closed(),
            MenuChange::new("sales"),
        ];
        assert_eq!(changes, expected);
    }

    /// Neden: birim kendi altına taşınabilirse ağaçta halka oluşur; adı aynı iki birim de ayırt edilmelidir.
    /// Nasıl: üç katlı ağaçta ortadaki birimin seçeneklerine bakılır.\
    /// Why: if a unit can be moved below itself a ring comes about in the tree; two units with the same name must be
    /// told apart too. How: the options of the middle unit in a tree of three levels are looked at.
    #[test]
    fn a_unit_is_not_offered_below_itself() {
        let unit = |id: &str, parent: Option<&str>| BookUnit {
            id: id.to_owned(),
            parent: parent.map(str::to_owned),
            name: format!("U{id}"),
        };
        let units = vec![unit("1", None), unit("2", Some("1")), unit("3", Some("2"))];
        let book = Book {
            units,
            ..Book::default()
        };
        let options = |one: Option<&BookUnit>| {
            let screen = book.unit_screen(one, &Locale::ENGLISH);
            let all = screen.groups[0].settings[1].options.iter();
            all.map(|(_, text)| text.clone()).collect::<Vec<_>>()
        };
        assert_eq!(options(Some(&book.units[1])), ["U1"]);
        assert_eq!(options(None), ["U1", "U1 / U2", "U1 / U2 / U3"]);
        assert!(book.unit_tree()[0].is_branch());
    }
}
