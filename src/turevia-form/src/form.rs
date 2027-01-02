//! Formun durumu.\
//! The state of the form.

use std::{fmt, mem};

use turevia_locale::{Date, DateTime, Locale, Time};
use turevia_validation::{Code, Error, Fault, Input, Kind as Cause, Limit};

use crate::draft::Draft;
use crate::{Field, File, FileState, Kind, Value, Values};

type Reading = Result<Option<Value>, Error>;
type FormCheck = fn(&Values) -> Option<Code>;

/// Kutunun içi. Kişisel bilgi olabilir; hata ayıklama çıktısında görünmez.\
/// The content of the box. It may be personal; it does not appear in debug output.
#[derive(Clone)]
pub(crate) enum Content {
    Text(Input),
    Flag(bool),
    Choice(Option<String>),
    Choices(Vec<String>),
    Files(Vec<File>),
    Slider(i64),
}

impl fmt::Debug for Content {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Content(..)")
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Slot {
    pub(crate) field: Field,
    pub(crate) content: Content,
    /// Son kaydedilen değer; kaydedilmemiş değişiklik bununla bulunur.\
    /// The last value saved; unsaved changes are found with it.
    saved: Reading,
    /// Alanın hatası görünür mü?\
    /// Is the error of the field visible?
    shown: bool,
    /// Kullanıcı alanı değiştirene kadar kalan hata: sunucudan dönen veya eski dilde okunamayan.\
    /// An error that stays until the user changes the field: one from the server, or one that could
    /// not be read in the old language.
    fixed: Option<Error>,
    /// Listeye alınmayan son dosyanın nedeni; göndermeyi engellemez.\
    /// Why the last file was not taken into the list; it does not stop submitting.
    refused: Option<Error>,
}

impl Slot {
    fn read(&self, locale: &Locale) -> Reading {
        let some = |value, empty: bool| Ok((!empty).then_some(value));
        match (&self.content, &self.field.kind) {
            (Content::Text(input), kind) => match kind.rule() {
                Some(rule) => rule.read(locale, &input.text),
                None => Ok(None),
            },
            (Content::Flag(on), _) => Ok(Some(Value::Flag(*on))),
            (Content::Choice(one), _) => Ok(one.clone().map(Value::Choice)),
            (Content::Choices(all), Kind::Choices(count)) => {
                count.check(all.len())?;
                some(Value::Choices(all.clone()), all.is_empty())
            }
            (Content::Files(all), Kind::Files(_, count)) => {
                count.check(all.len())?;
                some(Value::Files(all.clone()), all.is_empty())
            }
            (Content::Slider(value), _) => Ok(Some(Value::Number(*value))),
            (Content::Choices(_) | Content::Files(_), _) => Ok(None),
        }
    }

    /// Alanın kendi hatası; birkaç alana bakan kurallar bunun dışındadır.\
    /// The field's own error; the rules that look at several fields are not part of it.
    fn problem(&self, locale: &Locale) -> Option<Error> {
        if self.fixed.is_some() {
            return self.fixed;
        }
        let value = match self.read(locale) {
            Ok(value) => value,
            Err(error) => return Some(error),
        };
        match value {
            None | Some(Value::Flag(false)) if self.field.required => {
                Some(Error::new(Code::Required))
            }
            None => None,
            Some(value) => {
                let code = self.field.checks.iter().find_map(|check| check(&value));
                code.map(Error::new)
            }
        }
    }

    fn changed(&mut self) {
        self.fixed = None;
        self.refused = None;
    }
}

/// Gönderme isteğinin sonucu.\
/// The result of asking to submit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Submit {
    /// Form doğru; değerler kaydedilir ve sonucu [`Form::finish`] ile bildirilir.\
    /// The form is right; the values are saved and the result is told with [`Form::finish`].
    Ready(Values),
    /// Hata var; odak bu alana gider.\
    /// There is an error; the focus goes to this field.
    Wrong(&'static str),
    /// Önceki gönderim sürüyor.\
    /// The previous submission is still going on.
    Busy,
}

/// Alanlar, yazılanlar, görünen hatalar ve gönderme durumu.\
/// The fields, what was written, the errors shown and the state of submitting.
///
/// Uzun bir form [`steps`](Self::steps) ile adımlara bölünür. [`next_step`](Self::next_step)
/// yalnız açık adımın alanlarını denetler; yanlış alan varsa adını verir:\
/// A long form is divided into steps with [`steps`](Self::steps). [`next_step`](Self::next_step)
/// checks only the fields of the open step; if one is wrong it gives its name:
///
/// ```
/// use turevia_form::{Field, Form};
/// use turevia_locale::Locale;
///
/// let fields = [Field::text("name").required(), Field::email("email").required()];
/// let mut form = Form::new(Locale::ENGLISH, fields).steps([["name"], ["email"]]);
/// assert_eq!(form.next_step(), Err("name"));
///
/// form.write("name", "Ada");
/// assert_eq!(form.next_step(), Ok(()));
/// assert!(form.is_last_step());
/// ```
#[derive(Debug, Clone)]
pub struct Form {
    locale: Locale,
    slots: Vec<Slot>,
    checks: Vec<(&'static str, FormCheck)>,
    steps: Vec<Vec<&'static str>>,
    step: usize,
    sending: bool,
    next_file: u64,
    /// Kullanıcının daha karar vermediği, önceki açılıştan kalan taslak.\
    /// The draft left from the last time, about which the user has not decided yet.
    offered: Option<Draft>,
}

impl Form {
    /// Alanları boş, tek adımlı form.\
    /// A form of one step with empty fields.
    ///
    /// # Panics
    ///
    /// İki alanın adı aynıysa durur.\
    /// Stops if two fields have the same name.
    #[must_use]
    pub fn new(locale: Locale, fields: impl IntoIterator<Item = Field>) -> Self {
        let mut slots: Vec<Slot> = Vec::new();
        for field in fields {
            assert!(
                slots.iter().all(|slot| slot.field.name != field.name),
                "formda iki `{}` alanı var",
                field.name
            );
            let content = match &field.kind {
                Kind::Checkbox => Content::Flag(false),
                Kind::Choice => Content::Choice(None),
                Kind::Choices(_) => Content::Choices(Vec::new()),
                Kind::Files(..) => Content::Files(Vec::new()),
                Kind::Slider(slider) => Content::Slider(slider.min),
                _ => Content::Text(Input::default()),
            };
            let mut slot = Slot {
                field,
                content,
                saved: Ok(None),
                shown: false,
                fixed: None,
                refused: None,
            };
            slot.saved = slot.read(&locale);
            slots.push(slot);
        }
        Self {
            locale,
            slots,
            checks: Vec::new(),
            steps: Vec::new(),
            step: 0,
            sending: false,
            next_file: 0,
            offered: None,
        }
    }

    /// Birkaç alana birden bakan kural ekler; hatası adı verilen alanda görünür.\
    /// Adds a rule that looks at several fields; its error appears on the named field.
    ///
    /// # Panics
    ///
    /// Formda bu adda bir alan yoksa durur.\
    /// Stops if the form has no field with this name.
    #[must_use]
    pub fn check(mut self, name: &'static str, rule: fn(&Values) -> Option<Code>) -> Self {
        let _ = self.slot(name);
        self.checks.push((name, rule));
        self
    }

    /// Formu adımlara böler.\
    /// Divides the form into steps.
    ///
    /// # Panics
    ///
    /// Bir alan hiçbir adımda değilse veya iki kez geçiyorsa durur.\
    /// Stops if a field is in no step or appears twice.
    #[must_use]
    pub fn steps<S>(mut self, steps: impl IntoIterator<Item = S>) -> Self
    where
        S: IntoIterator<Item = &'static str>,
    {
        self.steps = steps
            .into_iter()
            .map(|step| step.into_iter().collect())
            .collect();
        let names: Vec<_> = self.steps.iter().flatten().collect();
        for slot in &self.slots {
            let count = names.iter().filter(|name| **name == &slot.field.name);
            assert!(
                count.count() == 1,
                "`{}` alanı tek bir adımda olmalı",
                slot.field.name
            );
        }
        for name in names {
            let _ = self.slot(name);
        }
        self
    }

    fn slot(&self, name: &str) -> &Slot {
        let mut slots = self.slots.iter();
        slots
            .find(|slot| slot.field.name == name)
            .unwrap_or_else(|| panic!("formda `{name}` alanı yok"))
    }

    fn slot_mut(&mut self, name: &str) -> &mut Slot {
        let mut slots = self.slots.iter_mut();
        slots
            .find(|slot| slot.field.name == name)
            .unwrap_or_else(|| panic!("formda `{name}` alanı yok"))
    }

    /// Formun dili.\
    /// The language of the form.
    #[must_use]
    pub const fn locale(&self) -> &Locale {
        &self.locale
    }

    /// Alanlar, verildikleri sırayla.\
    /// The fields, in the order given.
    pub fn fields(&self) -> impl Iterator<Item = &Field> {
        self.slots.iter().map(|slot| &slot.field)
    }

    /// Alanın tanımı.\
    /// The description of the field.
    ///
    /// # Panics
    ///
    /// Formda bu adda bir alan yoksa durur; alan adı alan öteki işlevler de böyledir.\
    /// Stops if the form has no field with this name; so do the other functions that take a name.
    #[must_use]
    pub fn field(&self, name: &str) -> &Field {
        &self.slot(name).field
    }

    /// Kutudaki yazı; seçilen alanlarda boştur.\
    /// The text in the box; empty for fields that are chosen from.
    #[must_use]
    pub fn text(&self, name: &str) -> &str {
        match &self.slot(name).content {
            Content::Text(input) => &input.text,
            _ => "",
        }
    }

    /// Kutudaki yazı ve imlecin yeri; seçilen alanlarda boştur.\
    /// The text in the box and the place of the caret; empty for fields that are chosen from.
    #[must_use]
    pub fn input(&self, name: &str) -> Input {
        match &self.slot(name).content {
            Content::Text(input) => input.clone(),
            _ => Input::default(),
        }
    }

    /// Alanın değeri. Boşsa veya yazılan kabul edilmiyorsa `None`.\
    /// The value of the field. `None` if it is empty or the text is not accepted.
    #[must_use]
    pub fn value(&self, name: &str) -> Option<Value> {
        let slot = self.slot(name);
        if slot.fixed.is_some() {
            return None;
        }
        slot.read(&self.locale).ok().flatten()
    }

    /// Onay kutusu işaretli mi?\
    /// Is the checkbox ticked?
    #[must_use]
    pub fn is_on(&self, name: &str) -> bool {
        matches!(self.slot(name).content, Content::Flag(true))
    }

    /// Tek veya çoklu seçimde bu seçenek seçili mi?\
    /// Is this option chosen in a single or multiple choice?
    #[must_use]
    pub fn is_chosen(&self, name: &str, option: &str) -> bool {
        self.chosen(name).iter().any(|one| one == option)
    }

    /// Seçilen seçenekler; tek seçimde en çok bir tane. Sayı sınırı aşılmış olsa da hepsi döner.\
    /// The chosen options; at most one in a single choice. All are given even if there are too many.
    #[must_use]
    pub fn chosen(&self, name: &str) -> &[String] {
        match &self.slot(name).content {
            Content::Choice(one) => one.as_slice(),
            Content::Choices(all) => all,
            _ => &[],
        }
    }

    /// Seçilen dosyalar.\
    /// The chosen files.
    #[must_use]
    pub fn files(&self, name: &str) -> &[File] {
        match &self.slot(name).content {
            Content::Files(all) => all,
            _ => &[],
        }
    }

    /// Sürgünün değeri; başka alanda 0.\
    /// The value of the slider; 0 for another field.
    #[must_use]
    pub fn position(&self, name: &str) -> i64 {
        match self.slot(name).content {
            Content::Slider(value) => value,
            _ => 0,
        }
    }

    /// Alanda görünecek hata.\
    /// The error to show on the field.
    #[must_use]
    pub fn error(&self, name: &str) -> Option<Error> {
        let slot = self.slot(name);
        slot.refused
            .or_else(|| slot.shown.then(|| self.problem(slot)).flatten())
    }

    fn problem(&self, slot: &Slot) -> Option<Error> {
        let own = slot.problem(&self.locale);
        let mut checks = self.checks.iter();
        if own.is_some() || !checks.any(|(name, _)| *name == slot.field.name) {
            return own;
        }
        let values = self.values();
        let checks = self.checks.iter();
        let mut checks = checks.filter(|(name, _)| *name == slot.field.name);
        checks.find_map(|(_, check)| check(&values)).map(Error::new)
    }

    /// Okunabilen değerler; kabul edilmeyen alan boş sayılır.\
    /// The values that can be read; a field that is not accepted counts as empty.
    #[must_use]
    pub fn values(&self) -> Values {
        let slots = self.slots.iter();
        Values(
            slots
                .map(|slot| (slot.field.name, self.value(slot.field.name)))
                .collect(),
        )
    }

    /// Yarım kalan formun saklanacak yazısı; saklanacak değişiklik yoksa `None`. Form değişince ve
    /// kayıt bitince alınıp saklama yerine yazılır.\
    /// The text to keep for an unfinished form; `None` if there is no change to keep. It is taken
    /// and written to the store when the form changes and when saving ends.
    ///
    /// Yalnız değişen alanlar yazılır. Parola, tek kullanımlık kod, kart numarası, dosyalar ve
    /// [`Field::private`] ile işaretlenen alanlar yazılmaz. Kullanıcı sunulan taslağa daha karar
    /// vermediyse o taslak geri verilir, böylece üstüne yazılmaz.\
    /// Only the changed fields are in it. A password, a one-time code, a card number, files and the
    /// fields marked with [`Field::private`] are not. If the user has not decided yet about the
    /// draft that was offered, that draft is given back, so it is not written over.
    ///
    /// ```
    /// use turevia_form::{Field, Form};
    /// use turevia_locale::Locale;
    ///
    /// let new = || Form::new(Locale::ENGLISH, [Field::text("name"), Field::text("note")]);
    /// let mut form = new();
    /// assert_eq!(form.draft(), None);
    /// form.write("name", "Ada");
    /// let kept = form.draft();
    ///
    /// // Uygulama yeniden açıldı: taslak sunulur, kullanıcı sürdürür.
    /// // The app was opened again: the draft is offered and the user continues.
    /// let mut form = new();
    /// form.offer_draft(kept.as_deref());
    /// assert!(form.has_draft());
    /// form.continue_draft();
    /// assert_eq!(form.text("name"), "Ada");
    /// ```
    #[must_use]
    pub fn draft(&self) -> Option<String> {
        if let Some(draft) = &self.offered {
            return Some(draft.text());
        }
        let slots = self.slots.iter();
        let changed =
            slots.filter(|slot| !slot.field.is_private() && slot.read(&self.locale) != slot.saved);
        Draft::of(self.locale.id, self.step, changed).map(|draft| draft.text())
    }

    /// Önceki açılıştan kalan taslağı kullanıcıya sunar; alanlara daha yazmaz. Okunamayan veya bu
    /// forma uymayan taslak yok sayılır.\
    /// Offers the user the draft left from the last time; it does not write it into the fields yet.
    /// A draft that cannot be read or does not fit this form is ignored.
    pub fn offer_draft(&mut self, text: Option<&str>) {
        let draft = text.and_then(Draft::read);
        self.offered = draft.filter(|draft| {
            let mut slots = self.slots.iter();
            slots.any(|slot| draft.content(slot).is_some())
        });
    }

    /// Kullanıcının karar vermesini bekleyen bir taslak var mı?\
    /// Is there a draft waiting for the user to decide?
    #[must_use]
    pub const fn has_draft(&self) -> bool {
        self.offered.is_some()
    }

    /// Sunulan taslağı alanlara yazar ve kalınan adıma gider.\
    /// Writes the offered draft into the fields and goes to the step where it was left.
    pub fn continue_draft(&mut self) {
        let Some(draft) = self.offered.take() else {
            return;
        };
        let Some(old) = Locale::from_id(&draft.locale) else {
            return;
        };
        // Sayı ve tarih, yazıldıkları dille okunup bugünkü dile çevrilir.
        // Numbers and dates are read in the language they were written in and turned into today's.
        let now = self.locale;
        self.change_locale(old);
        for slot in &mut self.slots {
            if let Some(content) = draft.content(slot) {
                slot.content = content;
                slot.changed();
            }
        }
        self.change_locale(now);
        self.step = draft.step.min(self.step_count() - 1);
    }

    /// Sunulan taslaktan vazgeçer; form olduğu gibi kalır.\
    /// Gives up the offered draft; the form stays as it is.
    pub fn drop_draft(&mut self) {
        self.offered = None;
    }

    /// Kaydedilmemiş değişiklik var mı?\
    /// Are there unsaved changes?
    #[must_use]
    pub fn is_changed(&self) -> bool {
        let mut slots = self.slots.iter();
        slots.any(|slot| slot.read(&self.locale) != slot.saved)
    }

    /// Uygulamanın bildiği değeri kutuya koyar. Değişiklik sayılmaz, hata göstermez.\
    /// Puts a value the app knows into the box. It does not count as a change and shows no error.
    ///
    /// # Panics
    ///
    /// Değerin türü alana uymuyorsa durur.\
    /// Stops if the type of the value does not fit the field.
    pub fn set(&mut self, name: &str, value: impl Into<Value>) {
        self.put(name, Some(value.into()));
    }

    /// Alanı boşaltır. Değişiklik sayılmaz, hata göstermez.\
    /// Empties the field. It does not count as a change and shows no error.
    pub fn clear(&mut self, name: &str) {
        self.put(name, None);
    }

    fn put(&mut self, name: &str, value: Option<Value>) {
        let locale = self.locale;
        let slot = self.slot_mut(name);
        slot.content = content(&slot.field, value, &locale);
        slot.changed();
        slot.shown = false;
        slot.saved = slot.read(&locale);
    }

    /// Kullanıcı alana girdi: sayının binlik işaretleri kalkar.\
    /// The user entered the field: the thousands marks of a number go away.
    pub fn enter(&mut self, name: &str) {
        self.retype(name, |field, locale, text| {
            let rule = field.kind.rule();
            rule.map(|rule| rule.focus(locale, text))
        });
    }

    /// Kullanıcı alandan çıktı: yazı düzene girer ve alan denetlenir.\
    /// The user left the field: the text is tidied and the field is checked.
    pub fn leave(&mut self, name: &str) {
        self.retype(name, |field, locale, text| {
            let rule = field.kind.rule();
            rule.map(|rule| rule.tidy(locale, text))
        });
        self.slot_mut(name).shown = true;
    }

    fn retype(&mut self, name: &str, write: fn(&Field, &Locale, &str) -> Option<String>) {
        let locale = self.locale;
        let slot = self.slot_mut(name);
        // Eski dilin yazısı yeni dile göre düzeltilmez; `1.234` sessizce başka sayı olurdu.
        // Text of the old language is not tidied by the new one; `1.234` would silently become
        // another number.
        if slot.fixed.is_some() {
            return;
        }
        if let Content::Text(input) = &mut slot.content
            && let Some(text) = write(&slot.field, &locale, &input.text)
            && text != input.text
        {
            *input = Input::at_end(text);
        }
    }

    /// Kullanıcı yazdı; imleç yazının sonundadır.\
    /// The user typed; the caret is at the end of the text.
    pub fn write(&mut self, name: &str, text: impl Into<String>) {
        self.edit(name, Input::at_end(text));
    }

    /// Kullanıcı yazdı; kutunun yeni hali ve imleci verilir. Kutuda gösterilecek düzeltilmiş hali
    /// döner.\
    /// The user typed; the new state of the box and its caret are given. The corrected state to show
    /// in the box comes back.
    pub fn edit(&mut self, name: &str, after: Input) -> Input {
        let (locale, sending) = (self.locale, self.sending);
        let slot = self.slot_mut(name);
        let Content::Text(before) = &mut slot.content else {
            return Input::default();
        };
        if sending || *before == after {
            return before.clone();
        }
        let old = before.text.clone();
        if let Some(rule) = slot.field.kind.rule() {
            *before = rule.edit(&locale, before, after);
        }
        let now = before.clone();
        if now.text != old {
            slot.changed();
        }
        now
    }

    /// Alandaki gün; okunamıyorsa veya alan tarih değilse `None`.\
    /// The day in the field; `None` if it cannot be read or the field is not a date.
    #[must_use]
    pub fn day(&self, name: &str) -> Option<Date> {
        match self.value(name) {
            Some(Value::Date(date)) => Some(date),
            Some(Value::DateTime(moment)) => Some(moment.date),
            // Günü seçilmiş, saati daha yazılmamış.
            // The day is chosen and the time is not written yet.
            None if matches!(self.field(name).kind, Kind::DateTime(_)) => {
                self.locale.dates.parse(self.text(name).trim())
            }
            _ => None,
        }
    }

    /// Alandaki saat; okunamıyorsa veya alanda saat yoksa `None`.\
    /// The time in the field; `None` if it cannot be read or the field has no time.
    #[must_use]
    pub fn time(&self, name: &str) -> Option<Time> {
        match self.value(name)? {
            Value::Time(time) => Some(time),
            Value::DateTime(moment) => Some(moment.time),
            _ => None,
        }
    }

    /// Takvimden seçilen günü kutuya yazar. Yazılmış saat korunur; saat yoksa uydurulmaz, kutuda
    /// yeri açılır.\
    /// Writes the day chosen from the calendar into the box. A time already written is kept; if
    /// there is none it is not made up, its place is opened in the box.
    pub fn pick_day(&mut self, name: &str, day: Date) {
        let locale = self.locale;
        let mut text = locale.dates.format(day);
        if matches!(self.field(name).kind, Kind::DateTime(_)) {
            text.push(' ');
            if let Some(moment) = locale.parse_date_time(self.text(name)) {
                text += &locale.times.format(moment.time);
            }
        }
        self.write(name, text);
    }

    /// Listeden seçilen saati kutuya yazar. Tarih ve saat alanında gün yazılmamışsa saat yalnız
    /// başına yazılmaz.\
    /// Writes the time chosen from the list into the box. In a date and time field the time is not
    /// written by itself when there is no day.
    pub fn pick_time(&mut self, name: &str, time: Time) {
        let locale = self.locale;
        let mut text = locale.times.format(time);
        if matches!(self.field(name).kind, Kind::DateTime(_)) {
            let Some(day) = self.day(name) else { return };
            text = locale.format_date_time(DateTime::new(day, time));
        }
        self.write(name, text);
    }

    fn choose_in(&mut self, name: &str, change: impl FnOnce(&mut Content)) {
        if self.sending {
            return;
        }
        let slot = self.slot_mut(name);
        change(&mut slot.content);
        slot.changed();
    }

    /// Onay kutusunu değiştirir.\
    /// Changes the checkbox.
    pub fn tick(&mut self, name: &str, on: bool) {
        self.choose_in(name, |content| {
            if let Content::Flag(now) = content {
                *now = on;
            }
        });
    }

    /// Tek seçimde bir seçeneği seçer; `None` seçimi kaldırır.\
    /// Chooses an option in a single choice; `None` removes the choice.
    pub fn choose(&mut self, name: &str, option: Option<&str>) {
        self.choose_in(name, |content| {
            if let Content::Choice(now) = content {
                *now = option.map(str::to_owned);
            }
        });
    }

    /// Çoklu seçimde bir seçeneği ekler veya çıkarır.\
    /// Adds or removes an option in a multiple choice.
    pub fn toggle(&mut self, name: &str, option: &str) {
        self.choose_in(name, |content| {
            if let Content::Choices(all) = content {
                match all.iter().position(|one| one == option) {
                    Some(at) => {
                        all.remove(at);
                    }
                    None => all.push(option.to_owned()),
                }
            }
        });
    }

    /// Çoklu seçimin hepsini birden değiştirir.\
    /// Changes the whole multiple choice at once.
    pub fn choose_all<S: Into<String>>(
        &mut self,
        name: &str,
        options: impl IntoIterator<Item = S>,
    ) {
        self.choose_in(name, |content| {
            if let Content::Choices(all) = content {
                *all = options.into_iter().map(Into::into).collect();
            }
        });
    }

    /// Sürgüyü verilen değere götürür; uçları aşan değer uçta kalır.\
    /// Moves the slider to the given value; a value past the ends stays at the end.
    pub fn slide(&mut self, name: &str, value: i64) {
        let Kind::Slider(slider) = self.field(name).kind else {
            return;
        };
        self.choose_in(name, |content| {
            *content = Content::Slider(value.clamp(slider.min, slider.max));
        });
    }

    /// Dosyayı listeye ekler ve sırasını verir. Boyutu veya türü uygun değilse eklemez, nedeni
    /// alanda görünür. Tek dosya alan alanda eskisinin yerine geçer.\
    /// Adds the file to the list and gives its number. If its size or kind does not fit it is not
    /// added and the reason appears on the field. In a field that takes one file it replaces the old
    /// one.
    pub fn add_file(&mut self, name: &str, file: impl Into<String>, size: u64) -> Option<u64> {
        let (id, file, sending) = (self.next_file, file.into(), self.sending);
        let slot = self.slot_mut(name);
        let (Content::Files(all), Kind::Files(rule, count)) = (&mut slot.content, &slot.field.kind)
        else {
            return None;
        };
        if sending {
            return None;
        }
        if let Err(error) = rule.check(&file, size) {
            slot.refused = Some(error);
            return None;
        }
        if count.largest() == Some(1) {
            all.clear();
        }
        all.push(File {
            id,
            name: file,
            size,
            state: FileState::Waiting,
        });
        // Fazla dosya hemen söylenir; az dosya kullanıcı seçmeyi sürdürebileceği için söylenmez.
        // Too many files are told at once; too few are not, since the user may go on choosing.
        slot.shown |= count.largest().is_some_and(|most| all.len() > most);
        slot.fixed = None;
        self.next_file += 1;
        Some(id)
    }

    /// Yeni dosyalar seçilirken önceki seçimin kalan hatasını siler.\
    /// Clears the error left from the previous choice when new files are being chosen.
    pub fn clear_refused(&mut self, name: &str) {
        self.slot_mut(name).refused = None;
    }

    /// Dosyayı listeden çıkarır.\
    /// Removes the file from the list.
    pub fn remove_file(&mut self, name: &str, id: u64) {
        self.choose_in(name, |content| {
            if let Content::Files(all) = content {
                all.retain(|file| file.id != id);
            }
        });
    }

    /// Dosyanın gönderilme durumunu yazar. Kayıt sürerken de çalışır.\
    /// Writes how far the file has been sent. It works while saving too.
    pub fn set_file(&mut self, name: &str, id: u64, state: FileState) {
        if let Content::Files(all) = &mut self.slot_mut(name).content
            && let Some(file) = all.iter_mut().find(|file| file.id == id)
        {
            file.state = state;
        }
    }

    /// Adımların sayısı; bölünmemiş formda 1.\
    /// The number of steps; 1 for a form that is not divided.
    #[must_use]
    pub fn step_count(&self) -> usize {
        self.steps.len().max(1)
    }

    /// Bulunulan adım, 0'dan başlar.\
    /// The current step, starting from 0.
    #[must_use]
    pub const fn step(&self) -> usize {
        self.step
    }

    /// Son adımda mı?\
    /// Is it on the last step?
    #[must_use]
    pub fn is_last_step(&self) -> bool {
        self.step + 1 == self.step_count()
    }

    /// Bulunulan adımın alanlarını denetler ve sonrakine geçer.\
    /// Checks the fields of the current step and goes to the next.
    ///
    /// # Errors
    ///
    /// Adımda hata varsa ilk hatalı alanın adını verir ve adım değişmez.\
    /// If the step has an error it gives the name of the first wrong field and the step stays.
    pub fn next_step(&mut self) -> Result<(), &'static str> {
        let names = self.steps.get(self.step).cloned().unwrap_or_default();
        self.show(&names)?;
        if !self.sending && !self.is_last_step() {
            self.step += 1;
        }
        Ok(())
    }

    /// Önceki adıma döner; yazılanlar durur.\
    /// Goes back to the previous step; what was written stays.
    pub fn back(&mut self) {
        if !self.sending {
            self.step = self.step.saturating_sub(1);
        }
    }

    /// Alanların hatalarını görünür yapar; ilk hatalı alanı verir.\
    /// Makes the errors of the fields visible; gives the first wrong field.
    fn show(&mut self, names: &[&'static str]) -> Result<(), &'static str> {
        for name in names {
            let slot = self.slot_mut(name);
            slot.shown = true;
            slot.refused = None;
        }
        let mut names = names.iter();
        match names.find(|name| self.problem(self.slot(name)).is_some()) {
            Some(name) => Err(name),
            None => Ok(()),
        }
    }

    fn go_to(&mut self, name: &str) {
        let mut steps = self.steps.iter();
        if let Some(step) = steps.position(|names| names.contains(&name)) {
            self.step = step;
        }
    }

    /// Bütün alanları denetler. Hata yoksa değerleri verir ve [`finish`](Self::finish) çağrılana
    /// kadar formu kilitler.\
    /// Checks all fields. If there is no error it gives the values and locks the form until
    /// [`finish`](Self::finish) is called.
    pub fn submit(&mut self) -> Submit {
        if self.sending {
            return Submit::Busy;
        }
        let names: Vec<_> = if self.steps.is_empty() {
            self.slots.iter().map(|slot| slot.field.name).collect()
        } else {
            self.steps.concat()
        };
        if let Err(name) = self.show(&names) {
            self.go_to(name);
            return Submit::Wrong(name);
        }
        // Gönderilen form, bekleyen eski taslağın yerine geçer.
        // A form that is sent takes the place of the old draft that is waiting.
        self.offered = None;
        self.sending = true;
        Submit::Ready(self.values())
    }

    /// Kayıt sürüyor mu?\
    /// Is it being saved?
    #[must_use]
    pub const fn is_sending(&self) -> bool {
        self.sending
    }

    /// Kaydın bittiğini bildirir. Yazılanlar her durumda korunur.\
    /// Tells that saving has finished. What was written is kept either way.
    pub fn finish(&mut self, saved: bool) {
        if mem::take(&mut self.sending) && saved {
            for slot in &mut self.slots {
                slot.saved = slot.read(&self.locale);
            }
        }
    }

    /// Sunucunun kabul etmediği alana hata yazar; kullanıcı alanı değiştirince kalkar. Adımlı form,
    /// ilk hatalı alanın adımına döner.\
    /// Writes an error on a field the server did not accept; it goes away when the user changes the
    /// field. A form with steps returns to the step of the first wrong field.
    pub fn reject(&mut self, name: &str, code: Code) {
        self.refuse(name, Error::new(code));
    }

    fn refuse(&mut self, name: &str, error: Error) {
        let slot = self.slot_mut(name);
        slot.fixed = Some(error);
        slot.shown = true;
        let mut steps = self.steps.iter();
        let first = steps.position(|names| names.iter().any(|one| self.slot(one).fixed.is_some()));
        self.step = first.unwrap_or(self.step);
    }

    /// Sunucunun yapamadığı kaydı bildirir: gönderme biter ve kabul edilmeyen alanların hatası
    /// yazılır. Formda olmayan alan atlanır. Yazılacak başka bir şey kalmadıysa `true` döner;
    /// `false` dönerse hatanın cümlesi ayrıca gösterilir.\
    /// Tells that the server could not save: sending ends and the errors of the fields that were not
    /// accepted are written. A field that is not in the form is skipped. It returns `true` if there is
    /// nothing else to write; if it returns `false` the sentence of the fault is shown as well.
    ///
    /// ```
    /// use turevia_form::{Field, Form};
    /// use turevia_locale::Locale;
    /// use turevia_validation::{Code, Error, Fault, Kind};
    ///
    /// let mut form = Form::new(Locale::ENGLISH, [Field::email("email")]);
    /// let taken = Error::new(Code::Custom("email_taken"));
    /// assert!(form.receive(&Fault::new(Kind::InvalidInput).field("email", taken)));
    /// assert_eq!(form.error("email"), Some(taken));
    /// assert!(!form.receive(&Fault::new(Kind::Temporary)));
    /// ```
    pub fn receive(&mut self, fault: &Fault) -> bool {
        self.finish(false);
        let mut all = !fault.fields.is_empty();
        for (name, error) in &fault.fields {
            if self.slots.iter().any(|slot| slot.field.name == name) {
                self.refuse(name, *error);
            } else {
                all = false;
            }
        }
        all
    }

    /// Sunucuda kullanılır: gelen değerleri forma koyar ve ekranda çalışan bütün kuralları çalıştırır.
    /// Ekranı atlayan istek de böylece denetlenir. Formda olmayan ad atlanır; `None`, değerin
    /// okunamadığını bildirir.\
    /// Used on the server: puts the values that came into the form and runs all the rules that run on
    /// the screen, so that a request that skips the screen is checked too. A name that is not in the
    /// form is skipped; `None` tells that the value could not be read.
    ///
    /// Form, seçim alanının seçeneklerini bilmez. Gelen seçeneğin listede bulunduğunu
    /// [`Field::check`] ile veya kaydederken denetleyin.\
    /// The form does not know the options of a choice field. Check that the option that came is in the
    /// list with [`Field::check`] or while saving.
    ///
    /// # Errors
    ///
    /// Kabul edilmeyen bütün alanları birlikte verir; ekran onları
    /// [`receive`](Self::receive) ile alanların altına yazar.\
    /// Gives all the fields that were not accepted together; the screen writes them below the fields
    /// with [`receive`](Self::receive).
    ///
    /// ```
    /// use turevia_form::{Field, Form, Value};
    /// use turevia_locale::Locale;
    /// use turevia_validation::Code;
    ///
    /// let new = || Form::new(Locale::ENGLISH, [Field::text("name").required(), Field::email("email")]);
    /// let email = |text: &str| [("email".to_owned(), Some(Value::from(text)))];
    /// let fault = new().take(email("ada")).unwrap_err();
    /// assert_eq!(fault.fields[0].1.code, Code::Required);
    /// assert_eq!(fault.fields[1].1.code, Code::InvalidEmail);
    /// ```
    pub fn take(
        &mut self,
        values: impl IntoIterator<Item = (String, Option<Value>)>,
    ) -> Result<Values, Fault> {
        let mut wrong: Vec<(String, Error)> = Vec::new();
        for (name, value) in values {
            let Some(slot) = self.slots.iter().find(|slot| slot.field.name == name) else {
                continue;
            };
            let error = match value {
                Some(Value::Files(files)) if matches!(slot.field.kind, Kind::Files(..)) => {
                    self.take_files(&name, files)
                }
                Some(value) => match refusal(&slot.field.kind, &value) {
                    Some(error) => Some(error),
                    None => {
                        self.put(&name, Some(value));
                        None
                    }
                },
                None => Some(Error::new(Code::NotAccepted)),
            };
            wrong.extend(error.map(|error| (name, error)));
        }
        let mut fault = Fault::new(Cause::InvalidInput);
        for slot in &self.slots {
            let name = slot.field.name;
            let found = wrong.iter().find(|(one, _)| one == name);
            let error = found.map(|(_, error)| *error);
            if let Some(error) = error.or_else(|| self.problem(slot)) {
                fault = fault.field(name, error);
            }
        }
        if fault.fields.is_empty() {
            Ok(self.values())
        } else {
            Err(fault)
        }
    }

    fn take_files(&mut self, name: &str, files: Vec<File>) -> Option<Error> {
        self.clear(name);
        let taken = |file: File| self.add_file(name, file.name, file.size).is_some();
        if files.into_iter().all(taken) {
            return None;
        }
        self.slot(name).refused
    }

    /// Dili değiştirir. Okunabilen yazı yeni dilin yazımına çevrilir; okunamayan yazının hatası
    /// kullanıcı alanı değiştirene kadar kalır.\
    /// Changes the language. Text that can be read is rewritten for the new language; the error of
    /// text that cannot be read stays until the user changes the field.
    pub fn change_locale(&mut self, locale: Locale) {
        let old = mem::replace(&mut self.locale, locale);
        if old == locale {
            return;
        }
        for slot in &mut self.slots {
            if slot.fixed.is_some_and(is_unreadable) {
                continue;
            }
            let unreadable = slot.read(&old).err().filter(|error| is_unreadable(*error));
            if let Content::Text(input) = &mut slot.content
                && let Some(rule) = slot.field.kind.rule()
            {
                match unreadable {
                    Some(error) => slot.fixed = Some(error),
                    None => *input = Input::at_end(rule.rewrite(&input.text, &old, &locale)),
                }
            }
        }
    }
}

/// Yazının okunması dile bağlı olan hatalar.\
/// The errors of text whose reading depends on the language.
fn is_unreadable(error: Error) -> bool {
    matches!(
        error.code,
        Code::InvalidNumber | Code::InvalidDate | Code::InvalidTime | Code::InvalidDateTime
    )
}

/// Dışarıdan gelen değerin türü veya sınırı alana uymuyorsa hatası.\
/// The error of a value from outside whose type or limit does not fit the field.
fn refusal(kind: &Kind, value: &Value) -> Option<Error> {
    let fits = match (kind, value) {
        (Kind::Slider(slider), Value::Number(value)) => {
            let limit = |value| Limit::Number { value, decimals: 0 };
            return if *value < slider.min {
                Some(Error::with_limit(Code::TooSmall, limit(slider.min)))
            } else if *value > slider.max {
                Some(Error::with_limit(Code::TooLarge, limit(slider.max)))
            } else {
                None
            };
        }
        (Kind::Checkbox, Value::Flag(_))
        | (Kind::Choice, Value::Choice(_))
        | (Kind::Choices(_), Value::Choices(_))
        | (Kind::Number(_) | Kind::Money(_), Value::Number(_))
        | (Kind::Date(_), Value::Date(_))
        | (Kind::Time(_), Value::Time(_))
        | (Kind::DateTime(_), Value::DateTime(_)) => true,
        (kind, Value::Text(_)) => {
            let other = matches!(
                kind,
                Kind::Number(_)
                    | Kind::Money(_)
                    | Kind::Date(_)
                    | Kind::Time(_)
                    | Kind::DateTime(_)
            );
            kind.rule().is_some() && !other
        }
        _ => false,
    };
    (!fits).then(|| Error::new(Code::NotAccepted))
}

/// Uygulamanın verdiği değerin kutudaki hali.\
/// How a value given by the app stands in the box.
fn content(field: &Field, value: Option<Value>, locale: &Locale) -> Content {
    let text = |text: String| Content::Text(Input::at_end(text));
    match (&field.kind, value) {
        (Kind::Checkbox, None) => Content::Flag(false),
        (Kind::Checkbox, Some(Value::Flag(on))) => Content::Flag(on),
        (Kind::Choice, None) => Content::Choice(None),
        (Kind::Choice, Some(Value::Choice(one) | Value::Text(one))) => Content::Choice(Some(one)),
        (Kind::Choices(_), None) => Content::Choices(Vec::new()),
        (Kind::Choices(_), Some(Value::Choices(all))) => Content::Choices(all),
        (Kind::Files(..), None) => Content::Files(Vec::new()),
        (Kind::Slider(slider), None) => Content::Slider(slider.min),
        (Kind::Slider(slider), Some(Value::Number(value))) => {
            Content::Slider(value.clamp(slider.min, slider.max))
        }
        (_, None) => text(String::new()),
        (Kind::Number(rule), Some(Value::Number(value))) => {
            text(locale.numbers.format(value, rule.decimals()))
        }
        (Kind::Money(rule), Some(Value::Number(value))) => {
            text(locale.numbers.format(value, rule.currency().decimals))
        }
        (Kind::Date(_), Some(Value::Date(date))) => text(locale.dates.format(date)),
        (Kind::Time(_), Some(Value::Time(time))) => text(locale.times.format(time)),
        (Kind::DateTime(_), Some(Value::DateTime(moment))) => text(locale.format_date_time(moment)),
        (
            Kind::Text(_)
            | Kind::LongText(_)
            | Kind::Password(_)
            | Kind::Email
            | Kind::Phone
            | Kind::IdentityNumber
            | Kind::Iban
            | Kind::TaxNumber(_)
            | Kind::Plate
            | Kind::PostalCode
            | Kind::CardNumber
            | Kind::OneTimeCode(_)
            | Kind::Color
            | Kind::Own(_),
            Some(Value::Text(value)),
        ) => {
            let tidied = field.kind.rule().map(|rule| rule.tidy(locale, &value));
            text(tidied.unwrap_or(value))
        }
        (_, Some(value)) => panic!("`{}` alanı {value:?} türünde değer almaz", field.name),
    }
}
