//! Formu telefonun ekranına açar: ekran olayları iletir, alanların durumunu okur.
//! Opens the form to the phone's screen: the screen passes the events on and reads the state of the
//! fields.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use turevia_form::{File, FileState, Form, Kind, Picker, Submit, Value, move_marked, place};
use turevia_locale::{Date, Locale, Time, fill};
use turevia_messages::{Messages, Words};
use turevia_validation::{Error, Input};

use crate::{Language, PhoneFault};

/// Takvimdeki bir gün.
/// A day in the calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Record)]
pub struct Day {
    /// Yıl.
    /// Year.
    pub year: i32,
    /// Ay, 1 ile 12 arası.
    /// Month, 1 to 12.
    pub month: i32,
    /// Ayın günü.
    /// Day of the month.
    pub day: i32,
}

impl From<Date> for Day {
    fn from(date: Date) -> Self {
        Self {
            year: date.year(),
            month: date.month().into(),
            day: date.day().into(),
        }
    }
}

impl Day {
    /// Takvimde olmayan gün `None` olur.
    /// A day that is not in the calendar becomes `None`.
    #[must_use]
    pub fn date(self) -> Option<Date> {
        let (month, day) = (self.month.try_into().ok()?, self.day.try_into().ok()?);
        Date::new(self.year, month, day)
    }
}

/// Günün bir dakikası.
/// A minute of the day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Record)]
pub struct Moment {
    /// Saat, 0 ile 23 arası.
    /// Hour, 0 to 23.
    pub hour: i32,
    /// Dakika.
    /// Minute.
    pub minute: i32,
}

impl From<Time> for Moment {
    fn from(time: Time) -> Self {
        Self {
            hour: time.hour().into(),
            minute: time.minute().into(),
        }
    }
}

impl Moment {
    fn time(self) -> Option<Time> {
        let (hour, minute) = (self.hour.try_into().ok()?, self.minute.try_into().ok()?);
        Time::new(hour, minute)
    }
}

/// Alanın ekranda çizilecek kutusu.
/// The box of the field drawn on the screen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum FieldKind {
    /// Tek satırlık yazı.
    /// Text on a single line.
    Text,
    /// Çok satırlı yazı.
    /// Text on several lines.
    LongText,
    /// Parola.
    /// Password.
    Password,
    /// Sayı; paranın birimi `sign` olur.
    /// Number; the unit of money is `sign`.
    Number {
        /// Paranın birimi.
        /// The unit of the money.
        sign: Option<String>,
    },
    /// Gün, saat veya ikisi.
    /// A day, a time or both.
    Moment {
        /// Gün yazılıyor mu?
        /// Is a day written?
        has_day: bool,
        /// Saat yazılıyor mu?
        /// Is a time written?
        has_time: bool,
        /// Seçilebilen ilk gün.
        /// The first day that can be chosen.
        first: Option<Day>,
        /// Seçilebilen son gün.
        /// The last day that can be chosen.
        last: Option<Day>,
    },
    /// Renk.
    /// Color.
    Color,
    /// Onay kutusu.
    /// Checkbox.
    Checkbox,
    /// Tek seçim.
    /// Single choice.
    Choice,
    /// Çoklu seçim.
    /// Multiple choice.
    Choices,
    /// Dosyalar.
    /// Files.
    Files {
        /// Birden çok dosya seçilir mi?
        /// Can more than one file be chosen?
        many: bool,
        /// Kabul edilen uzantılar; boşsa hepsi.
        /// The extensions accepted; all of them if empty.
        kinds: Vec<String>,
    },
    /// Sürgü.
    /// Slider.
    Slider {
        /// En küçük değer.
        /// The smallest value.
        min: i64,
        /// En büyük değer.
        /// The largest value.
        max: i64,
        /// Adım.
        /// Step.
        step: i64,
    },
}

/// Yazarken açılacak ekran klavyesi.
/// The on-screen keyboard to open while typing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum FieldKeyboard {
    /// Harfler.
    /// Letters.
    Text,
    /// E-posta adresi.
    /// Email address.
    Email,
    /// Telefon numarası.
    /// Phone number.
    Phone,
    /// Yalnız rakam.
    /// Digits only.
    Digits,
    /// Rakam ve ondalık ayırıcı.
    /// Digits and the decimal separator.
    Decimal,
    /// Büyük harf ve rakam; telefon yazılanı düzeltmez.
    /// Capital letters and digits; the phone does not correct what is typed.
    Capitals,
    /// Yalnız rakam; telefon, SMS'le gelen kodu önerir.
    /// Only digits; the phone offers the code that came by SMS.
    Code,
}

/// Dosyanın gönderilme durumu.
/// How far the file has been sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Sending {
    /// Sırada.
    /// Waiting.
    Waiting,
    /// Gönderiliyor.
    /// Being sent.
    Going {
        /// Yüzde kaçı gitti?
        /// What percent has gone?
        percent: i32,
    },
    /// Gitti.
    /// Sent.
    Done,
    /// Gönderilemedi.
    /// Could not be sent.
    Failed,
}

/// Listedeki bir dosya.
/// A file in the list.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ListedFile {
    /// Listedeki numarası.
    /// Its number in the list.
    pub id: i64,
    /// Adı.
    /// Name.
    pub name: String,
    /// Dilin yazımıyla boyutu.
    /// Its size, written the way the language does.
    pub size: String,
    /// Durumu.
    /// State.
    pub state: Sending,
    /// Durumunun yazısı.
    /// The text of its state.
    pub told: String,
}

/// Bir alanın ekranda görünen durumu.
/// The state of a field shown on the screen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FieldState {
    /// Kutunun türü.
    /// The kind of the box.
    pub kind: FieldKind,
    /// Zorunlu mu?
    /// Is it required?
    pub required: bool,
    /// Ekran klavyesi.
    /// The on-screen keyboard.
    pub keyboard: FieldKeyboard,
    /// Her dilde soldan sağa mı yazılır?
    /// Is it written left to right in every language?
    pub left_to_right: bool,
    /// Bütün satırı kaplar mı?
    /// Does it take the whole row?
    pub wide: bool,
    /// Kutudaki yazı.
    /// The text in the box.
    pub text: String,
    /// İmlecin yeri; yazının UTF-16 birimiyle sayılır.
    /// The place of the caret, counted in UTF-16 units of the text.
    pub caret: i32,
    /// Görünecek hatanın cümlesi.
    /// The sentence of the error to show.
    pub error: Option<String>,
    /// İşaretli mi?
    /// Is it ticked?
    pub on: bool,
    /// Seçilenlerin kısa adları.
    /// The short names of the chosen ones.
    pub chosen: Vec<String>,
    /// Dosyalar.
    /// Files.
    pub files: Vec<ListedFile>,
    /// Sürgünün değeri.
    /// The value of the slider.
    pub position: i64,
    /// Yazılı gün.
    /// The day written.
    pub day: Option<Day>,
    /// Yazılı saat.
    /// The time written.
    pub time: Option<Moment>,
    /// Okunabilen renk, `#1F6F5C` biçiminde.
    /// The color, if it can be read, in the form `#1F6F5C`.
    pub color: Option<String>,
}

/// Kutuda duracak yazı ve imlecin yeri.
/// The text that will stay in the box and the place of the caret.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Typed {
    /// Yazı.
    /// Text.
    pub text: String,
    /// İmlecin yeri; yazının UTF-16 birimiyle sayılır.
    /// The place of the caret, counted in UTF-16 units of the text.
    pub caret: i32,
}

/// Gönderme düğmesine basılınca ne oldu?
/// What happened when the submit button was pressed?
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum Pressed {
    /// Bütün alanlar doğru; değerler kaydedilebilir.
    /// All fields are right; the values can be saved.
    Ready,
    /// Sonraki adıma geçildi.
    /// It went to the next step.
    Next,
    /// Odaklanacak hatalı alan.
    /// The wrong field to focus.
    Wrong {
        /// Alanın adı.
        /// The name of the field.
        name: String,
    },
    /// Kayıt sürüyor.
    /// Saving is in progress.
    Busy,
}

/// Alanın saklanacak değeri.
/// The value of a field to be stored.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum FieldValue {
    /// Yazı.
    /// Text.
    Text {
        /// Yazı.
        /// Text.
        text: String,
    },
    /// Tam sayı; para en küçük birimiyledir.
    /// Whole number; money is in its smallest unit.
    Number {
        /// Sayı.
        /// Number.
        number: i64,
    },
    /// Gün.
    /// Day.
    Date {
        /// Gün.
        /// Day.
        day: Day,
    },
    /// Saat.
    /// Time.
    Time {
        /// Saat.
        /// Time.
        time: Moment,
    },
    /// Gün ve saat.
    /// Day and time.
    DateTime {
        /// Gün.
        /// Day.
        day: Day,
        /// Saat.
        /// Time.
        time: Moment,
    },
    /// Evet veya hayır.
    /// Yes or no.
    Flag {
        /// Evet mi?
        /// Is it yes?
        on: bool,
    },
    /// Seçilen seçenekler; tek seçimde bir tanedir.
    /// The chosen options; there is one in a single choice.
    Chosen {
        /// Kısa adları.
        /// Their short names.
        ids: Vec<String>,
    },
    /// Dosyaların listedeki numaraları.
    /// The numbers of the files in the list.
    Files {
        /// Numaralar.
        /// Numbers.
        ids: Vec<i64>,
    },
}

type Explain = fn(Error, &Locale) -> Option<String>;

/// Telefonun ekranına açılan form. Uygulamanın Rust paketi kurar ve telefona verir.
/// The form opened to the phone's screen. The app's Rust package builds it and gives it to the
/// phone.
///
/// ```
/// use std::sync::Arc;
///
/// use turevia_form::{Field, Form};
/// use turevia_mobile::{Language, PhoneForm};
///
/// pub fn join_form(language: &Language) -> Arc<PhoneForm> {
///     let fields = [Field::text("name").required(), Field::email("email").required()];
///     Arc::new(PhoneForm::new(Form::new(language.locale(), fields)))
/// }
/// ```
#[derive(Debug, uniffi::Object)]
pub struct PhoneForm {
    form: Mutex<Form>,
    explain: Option<Explain>,
}

impl PhoneForm {
    /// Formu telefona hazırlar.
    /// Prepares the form for the phone.
    #[must_use]
    pub fn new(form: Form) -> Self {
        Self {
            form: Mutex::new(form),
            explain: None,
        }
    }

    /// Uygulamanın kendi hata kodlarının cümlesini verir.
    /// Gives the sentences for the app's own error codes.
    #[must_use]
    pub fn explain(self, explain: Explain) -> Self {
        Self {
            explain: Some(explain),
            ..self
        }
    }

    /// Rust'ta forma doğrudan ulaşır; değerler burada saklanır veya sunucunun hatası yazılır.
    /// Reaches the form directly in Rust; the values are stored or the server's error is written
    /// here.
    pub fn with<T>(&self, act: impl FnOnce(&mut Form) -> T) -> T {
        act(&mut self.lock())
    }

    fn lock(&self) -> MutexGuard<'_, Form> {
        self.form.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn told(&self, error: Error, locale: &Locale) -> String {
        let own = self.explain.and_then(|explain| explain(error, locale));
        own.or_else(|| Messages::of(locale).text(&error, locale))
            .unwrap_or_else(|| error.code.id().to_owned())
    }
}

#[uniffi::export]
impl PhoneForm {
    /// Alanın ekranda görünen durumu.
    /// The state of the field shown on the screen.
    pub fn field(&self, name: &str) -> FieldState {
        let form = self.lock();
        let (field, locale) = (form.field(name), form.locale());
        let kind = field.kind();
        let input = form.input(name);
        let color = match form.value(name) {
            Some(Value::Text(color)) if matches!(kind, Kind::Color) => Some(color),
            _ => None,
        };
        let is_moment = matches!(kind, Kind::Date(_) | Kind::Time(_) | Kind::DateTime(_));
        let files = match kind {
            Kind::Files(..) => form.files(name),
            _ => &[],
        };
        let chosen = match kind {
            Kind::Choice | Kind::Choices(_) => form.chosen(name).to_vec(),
            _ => Vec::new(),
        };
        FieldState {
            kind: kind_of(kind),
            required: field.is_required(),
            keyboard: keyboard(kind),
            left_to_right: kind.is_left_to_right(),
            wide: kind.is_wide(),
            caret: units(&input),
            text: input.text,
            error: form.error(name).map(|error| self.told(error, locale)),
            on: matches!(kind, Kind::Checkbox) && form.is_on(name),
            chosen,
            files: files.iter().map(|file| listed(file, locale)).collect(),
            position: match kind {
                Kind::Slider(_) => form.position(name),
                _ => 0,
            },
            day: if is_moment {
                form.day(name).map(Day::from)
            } else {
                None
            },
            time: if is_moment {
                form.time(name).map(Moment::from)
            } else {
                None
            },
            color,
        }
    }

    /// Kullanıcı yazdı veya imleci taşıdı; kutuda duracak yazıyı döndürür.
    /// The user typed or moved the caret; returns the text that will stay in the box.
    pub fn edit(&self, name: &str, text: String, caret: i32) -> Typed {
        let caret = letters(&text, caret);
        let now = self.lock().edit(name, Input::new(text, caret));
        Typed {
            caret: units(&now),
            text: now.text,
        }
    }

    /// Kutunun yazısını değiştirir; imleç sona gider.
    /// Changes the text of the box; the caret goes to the end.
    pub fn write(&self, name: &str, text: String) {
        self.lock().write(name, text);
    }

    /// Kullanıcı alana girdi.
    /// The user entered the field.
    pub fn enter(&self, name: &str) {
        self.lock().enter(name);
    }

    /// Kullanıcı alandan çıktı.
    /// The user left the field.
    pub fn leave(&self, name: &str) {
        self.lock().leave(name);
    }

    /// Takvimden gün seçildi; yazılı saat korunur.
    /// A day was chosen from the calendar; the time written is kept.
    pub fn pick_day(&self, name: &str, day: Day) {
        if let Some(day) = day.date() {
            self.lock().pick_day(name, day);
        }
    }

    /// Saat seçildi; yazılı gün korunur.
    /// A time was chosen; the day written is kept.
    pub fn pick_time(&self, name: &str, time: Moment) {
        if let Some(time) = time.time() {
            self.lock().pick_time(name, time);
        }
    }

    /// Onay kutusunu değiştirir.
    /// Changes the checkbox.
    pub fn tick(&self, name: &str, on: bool) {
        self.lock().tick(name, on);
    }

    /// Tek seçimi değiştirir; `option` yoksa seçim kalkar.
    /// Changes the single choice; without an `option` the choice is removed.
    #[allow(clippy::needless_pass_by_value)]
    pub fn choose(&self, name: &str, option: Option<String>) {
        self.lock().choose(name, option.as_deref());
    }

    /// Çoklu seçimde bir seçeneği ekler veya çıkarır.
    /// Adds or removes an option in a multiple choice.
    pub fn toggle(&self, name: &str, option: &str) {
        self.lock().toggle(name, option);
    }

    /// Çoklu seçimin bütün seçilenlerini verilen sırayla değiştirir.
    /// Replaces all the chosen ones of a multiple choice, in the order given.
    pub fn choose_all(&self, name: &str, options: Vec<String>) {
        self.lock().choose_all(name, options);
    }

    /// Sürgüyü kaydırır.
    /// Moves the slider.
    pub fn slide(&self, name: &str, value: i64) {
        self.lock().slide(name, value);
    }

    /// Dosyayı listeye ekler ve numarasını döndürür; uygun değilse nedeni alanda görünür.
    /// Adds the file to the list and returns its number; if it is not suitable, the reason shows on
    /// the field.
    pub fn add_file(&self, name: &str, file: &str, size: i64) -> Option<i64> {
        let size = u64::try_from(size).unwrap_or_default();
        self.lock().add_file(name, file, size).map(number)
    }

    /// Yeni dosyalar eklenmeden önce, alınmayan eski dosyanın nedenini kaldırır.
    /// Removes the reason of an old file that was not taken, before new files are added.
    pub fn clear_refused(&self, name: &str) {
        self.lock().clear_refused(name);
    }

    /// Dosyayı listeden çıkarır.
    /// Removes the file from the list.
    pub fn remove_file(&self, name: &str, id: i64) {
        self.lock().remove_file(name, id.unsigned_abs());
    }

    /// Dosyanın gönderilme durumunu değiştirir.
    /// Changes how far the file has been sent.
    pub fn set_file(&self, name: &str, id: i64, state: Sending) {
        let state = match state {
            Sending::Waiting => FileState::Waiting,
            Sending::Going { percent } => {
                FileState::Sending(percent.clamp(0, 100).try_into().unwrap_or_default())
            }
            Sending::Done => FileState::Done,
            Sending::Failed => FileState::Failed,
        };
        self.lock().set_file(name, id.unsigned_abs(), state);
    }

    /// Bulunulan adım; ilki sıfırdır.
    /// The current step; the first one is zero.
    pub fn step(&self) -> i32 {
        count(self.lock().step())
    }

    /// Adımların sayısı.
    /// The number of steps.
    pub fn step_count(&self) -> i32 {
        count(self.lock().step_count())
    }

    /// Önceki adıma döner.
    /// Goes back to the previous step.
    pub fn back(&self) {
        self.lock().back();
    }

    /// Gönderme düğmesine basıldı: son adıma kadar sonraki adıma geçer, son adımda bütün alanları
    /// denetler.
    /// The submit button was pressed: until the last step it goes to the next step; on the last
    /// step it checks all the fields.
    pub fn press_submit(&self) -> Pressed {
        let mut form = self.lock();
        let wrong = |name: &str| Pressed::Wrong {
            name: name.to_owned(),
        };
        if !form.is_last_step() {
            return form.next_step().map_or_else(wrong, |()| Pressed::Next);
        }
        match form.submit() {
            Submit::Ready(_) => Pressed::Ready,
            Submit::Wrong(name) => wrong(name),
            Submit::Busy => Pressed::Busy,
        }
    }

    /// Kayıt sürüyor mu?
    /// Is saving in progress?
    pub fn is_sending(&self) -> bool {
        self.lock().is_sending()
    }

    /// Kayıt bitti: başarılı veya başarısız.
    /// Saving has finished: successfully or not.
    pub fn finish(&self, saved: bool) {
        self.lock().finish(saved);
    }

    /// Sunucunun yapamadığı kaydı bildirir ve kabul edilmeyen alanların hatasını yazar. Cümlenin
    /// ayrıca gösterilmesi gerekmiyorsa `true` döner.
    /// Tells that the server could not save and writes the errors of the fields that were not
    /// accepted. Returns `true` if the sentence need not be shown as well.
    pub fn receive(&self, fault: &PhoneFault) -> bool {
        self.lock().receive(fault.fault())
    }

    /// Yarım kalan formun saklanacak yazısı; saklanacak değişiklik yoksa boş. Parola, tek
    /// kullanımlık kod, kart numarası ve dosyalar yazılmaz.
    /// The text to keep for an unfinished form; none if there is no change to keep. A password, a
    /// one-time code, a card number and files are not in it.
    pub fn draft(&self) -> Option<String> {
        self.lock().draft()
    }

    /// Önceki açılıştan kalan taslağı kullanıcıya sunar; okunamayan taslak yok sayılır.
    /// Offers the user the draft left from the last time; one that cannot be read is ignored.
    pub fn offer_draft(&self, text: &str) {
        self.lock().offer_draft(Some(text));
    }

    /// Kullanıcının karar vermesini bekleyen bir taslak var mı?
    /// Is there a draft waiting for the user to decide?
    pub fn has_draft(&self) -> bool {
        self.lock().has_draft()
    }

    /// Sunulan taslağı alanlara yazar ve kalınan adıma gider.
    /// Writes the offered draft into the fields and goes to the step where it was left.
    pub fn continue_draft(&self) {
        self.lock().continue_draft();
    }

    /// Sunulan taslaktan vazgeçer.
    /// Gives up the offered draft.
    pub fn drop_draft(&self) {
        self.lock().drop_draft();
    }

    /// Kaydedilmemiş değişiklik var mı?
    /// Is there an unsaved change?
    pub fn is_changed(&self) -> bool {
        self.lock().is_changed()
    }

    /// Alanların saklanacak değerleri; boş alan listede olmaz.
    /// The values of the fields to be stored; an empty field is not in the list.
    pub fn values(&self) -> HashMap<String, FieldValue> {
        let values = self.lock().values();
        let filled = values.iter().filter_map(|(name, value)| {
            let value = value.and_then(value_of)?;
            Some((name.to_owned(), value))
        });
        filled.collect()
    }

    /// Yazılanları koruyarak formun dilini değiştirir.
    /// Changes the language of the form and keeps what was written.
    pub fn change_language(&self, language: &Language) {
        let locale = language.locale();
        let mut form = self.lock();
        if form.locale().id != locale.id {
            form.change_locale(locale);
        }
    }
}

/// Seçeneklerden arananların sıra numaraları.
/// The positions of the options that match what is searched for.
#[must_use]
#[uniffi::export]
pub fn search_options(query: String, labels: &[String]) -> Vec<i32> {
    let mut picker = Picker::default();
    picker.search(query);
    picker.shown(labels).into_iter().map(count).collect()
}

/// `ids` seçilenlerin sonuna eklenmiş hâli.
/// The chosen ones with `ids` added at the end.
#[must_use]
#[uniffi::export]
pub fn add_chosen(chosen: Vec<String>, ids: &[String]) -> Vec<String> {
    place(chosen, ids, None)
}

/// İşaretli seçilenlerin bir satır yukarı veya aşağı taşınmış hâli.
/// The chosen ones with the marked ones moved one row up or down.
#[must_use]
#[uniffi::export]
pub fn shift_chosen(chosen: Vec<String>, marked: &[String], up: bool) -> Vec<String> {
    move_marked(chosen, marked, up)
}

/// Renk penceresindeki hazır renkler, `#1F6F5C` biçiminde.
/// The ready colors in the color window, in the form `#1F6F5C`.
#[must_use]
#[uniffi::export]
pub fn ready_colors() -> Vec<String> {
    let colors = turevia_theme::SERIES.iter();
    colors.map(|one| one.light.to_string()).collect()
}

fn kind_of(kind: &Kind) -> FieldKind {
    let moment = |has_day, has_time| {
        let (first, last) = kind.days().unwrap_or_default();
        FieldKind::Moment {
            has_day,
            has_time,
            first: first.map(Day::from),
            last: last.map(Day::from),
        }
    };
    match kind {
        Kind::LongText(_) => FieldKind::LongText,
        Kind::Password(_) => FieldKind::Password,
        Kind::Number(_) => FieldKind::Number { sign: None },
        Kind::Money(rule) => FieldKind::Number {
            sign: Some(rule.currency().symbol.to_owned()),
        },
        Kind::Date(_) => moment(true, false),
        Kind::Time(_) => moment(false, true),
        Kind::DateTime(_) => moment(true, true),
        Kind::Color => FieldKind::Color,
        Kind::Checkbox => FieldKind::Checkbox,
        Kind::Choice => FieldKind::Choice,
        Kind::Choices(_) => FieldKind::Choices,
        Kind::Files(rule, count) => FieldKind::Files {
            many: count.largest() != Some(1),
            kinds: rule.extensions().iter().map(ToString::to_string).collect(),
        },
        Kind::Slider(slider) => {
            let (min, max) = (slider.at(0.0), slider.at(1.0));
            let next = slider.press(min, turevia_form::Key::Right, false);
            FieldKind::Slider {
                min,
                max,
                step: next.map_or(1, |next| (next - min).max(1)),
            }
        }
        _ => FieldKind::Text,
    }
}

fn keyboard(kind: &Kind) -> FieldKeyboard {
    match kind.keyboard() {
        turevia_form::Keyboard::Email => FieldKeyboard::Email,
        turevia_form::Keyboard::Phone => FieldKeyboard::Phone,
        turevia_form::Keyboard::Digits => FieldKeyboard::Digits,
        turevia_form::Keyboard::Decimal => FieldKeyboard::Decimal,
        turevia_form::Keyboard::Capitals => FieldKeyboard::Capitals,
        turevia_form::Keyboard::Code => FieldKeyboard::Code,
        _ => FieldKeyboard::Text,
    }
}

fn listed(file: &File, locale: &Locale) -> ListedFile {
    let words = Words::of(locale);
    let (state, told) = match file.state {
        FileState::Waiting => (Sending::Waiting, words.waiting.to_owned()),
        FileState::Sending(percent) => {
            let told = fill(
                words.percent,
                locale,
                &[("value", i64::from(percent).into())],
            );
            let percent = percent.into();
            (Sending::Going { percent }, told)
        }
        FileState::Done => (Sending::Done, words.uploaded.to_owned()),
        FileState::Failed => (Sending::Failed, words.failed.to_owned()),
    };
    ListedFile {
        id: number(file.id),
        name: file.name.clone(),
        size: locale.numbers.format_bytes(file.size),
        state,
        told,
    }
}

fn value_of(value: &Value) -> Option<FieldValue> {
    Some(match value {
        Value::Text(text) => FieldValue::Text { text: text.clone() },
        Value::Number(number) => FieldValue::Number { number: *number },
        Value::Date(date) => FieldValue::Date {
            day: (*date).into(),
        },
        Value::Time(time) => FieldValue::Time {
            time: (*time).into(),
        },
        Value::DateTime(moment) => FieldValue::DateTime {
            day: moment.date.into(),
            time: moment.time.into(),
        },
        Value::Flag(on) => FieldValue::Flag { on: *on },
        Value::Choice(one) => FieldValue::Chosen {
            ids: vec![one.clone()],
        },
        Value::Choices(all) => FieldValue::Chosen { ids: all.clone() },
        Value::Files(files) => FieldValue::Files {
            ids: files.iter().map(|file| number(file.id)).collect(),
        },
        _ => return None,
    })
}

fn number(id: u64) -> i64 {
    i64::try_from(id).unwrap_or(i64::MAX)
}

fn count(count: usize) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}

/// Harfle sayılan imlecin UTF-16 karşılığı.
/// The caret counted in letters, as UTF-16 units.
fn units(input: &Input) -> i32 {
    let before = input.text.chars().take(input.caret);
    count(before.map(char::len_utf16).sum())
}

/// UTF-16 birimiyle sayılan imlecin harfle karşılığı.
/// The caret counted in UTF-16 units, as letters.
fn letters(text: &str, caret: i32) -> usize {
    let caret = usize::try_from(caret).unwrap_or_default();
    let mut passed = 0;
    let before = text.chars().take_while(|letter| {
        let inside = passed < caret;
        passed += letter.len_utf16();
        inside
    });
    before.count()
}

#[cfg(test)]
mod tests {
    use turevia_form::{Field, Slider};
    use turevia_validation::{Code, CountRule, DateTimeRule, FileRule, MoneyRule, TextRule};

    use super::*;

    fn form() -> PhoneForm {
        let papers = FileRule::new().kinds(&["pdf"]);
        PhoneForm::new(Form::new(
            Locale::TURKISH,
            [
                Field::text("name").required(),
                Field::phone("phone"),
                Field::money("wage", MoneyRule::new(turevia_locale::Currency::LIRA)),
                Field::date_time("meeting", DateTimeRule::new()),
                Field::files("papers", papers, CountRule::new().max(1)),
                Field::slider("level", Slider::new(0, 100).step(10)),
                Field::text_with("code", TextRule::new())
                    .check(|_| Some(Code::Custom("code_taken"))),
            ],
        ))
    }

    /// Neyi: iki birim tutan harften sonra imlecin yeri. Niçin: Kotlin ve Swift yazıyı UTF-16
    /// birimiyle, kurallar harfle sayar; karışırsa imleç kayar. Nasıl: baştaki harfi iki birim
    /// tutan yazı ve ayırıcı eklenen telefon numarası yazılır.
    /// What: the place of the caret after a letter that takes two units. Why: Kotlin and Swift
    /// count the text in UTF-16 units and the rules count letters; mixing them up moves the caret.
    /// How: a text whose first letter takes two units and a phone number that gets separators are
    /// typed.
    #[test]
    fn the_caret_is_counted_the_way_the_phone_counts() {
        let form = form();
        let typed = form.edit("name", "𝒜da".to_owned(), 3);
        assert_eq!((typed.text.as_str(), typed.caret), ("𝒜da", 3));
        assert_eq!(form.with(|form| form.input("name").caret), 2);

        form.edit("phone", "+9031200000".to_owned(), 11);
        let phone = form.edit("phone", "+903120000000".to_owned(), 13);
        assert_eq!(phone.text, "+90 312 000 00 00");
        assert_eq!(phone.caret, 17);
    }

    /// Neyi: hatanın cümlesi, odaklanacak alan ve dil değişimi. Niçin: ekran hatayı kendisi
    /// yazmaz, köprüden okur. Nasıl: zorunlu alan boşken gönderilir, dil değiştirilir.
    /// What: the sentence of the error, the field to focus and the change of language. Why: the
    /// screen does not write the error itself, it reads it from the bridge. How: the form is sent
    /// with a required field empty and the language is changed.
    #[test]
    fn a_wrong_field_is_named_and_explained_in_the_language() {
        let form = form().explain(|error, locale| {
            (error.code == Code::Custom("code_taken")).then(|| format!("{}!", locale.id))
        });
        let wrong = Pressed::Wrong {
            name: "name".to_owned(),
        };
        assert_eq!(form.press_submit(), wrong);
        let turkish = form.field("name").error.unwrap();
        form.change_language(&crate::choose_language("en"));
        let english = form.field("name").error.unwrap();
        assert_ne!(turkish, english);

        form.write("name", "Ada".to_owned());
        form.write("code", "a".to_owned());
        assert_eq!(
            form.press_submit(),
            Pressed::Wrong {
                name: "code".to_owned()
            }
        );
        assert_eq!(form.field("code").error.as_deref(), Some("en!"));
    }

    /// Neyi: seçilen gün, saat, dosya ve değerlerin köprüden geçişi. Niçin: ekranın elindeki tek
    /// bilgi budur. Nasıl: her tür bir kez doldurulur, durum ve değerler okunur.
    /// What: how a chosen day, a time, a file and the values pass through the bridge. Why: this is
    /// all the screen knows. How: every kind is filled once; the state and the values are read.
    #[test]
    fn chosen_things_and_values_pass_through() {
        let form = form();
        let day = Day {
            year: 2026,
            month: 3,
            day: 9,
        };
        form.pick_day("meeting", Day { month: 13, ..day });
        assert_eq!(form.field("meeting").text, "");
        form.pick_day("meeting", day);
        form.pick_time(
            "meeting",
            Moment {
                hour: 14,
                minute: 30,
            },
        );
        let meeting = form.field("meeting");
        assert_eq!(meeting.text, "09.03.2026 14:30");
        assert_eq!((meeting.day, meeting.time.unwrap().hour), (Some(day), 14));

        assert_eq!(form.add_file("papers", "photo.png", 10), None);
        assert!(form.field("papers").error.is_some());
        form.clear_refused("papers");
        let id = form.add_file("papers", "report.pdf", 2048).unwrap();
        form.set_file("papers", id, Sending::Going { percent: 140 });
        let papers = form.field("papers");
        assert_eq!(papers.files[0].state, Sending::Going { percent: 100 });
        let kind = FieldKind::Files {
            many: false,
            kinds: vec!["pdf".to_owned()],
        };
        assert_eq!(papers.kind, kind);

        let level = FieldKind::Slider {
            min: 0,
            max: 100,
            step: 10,
        };
        assert_eq!(form.field("level").kind, level);
        form.slide("level", 40);
        form.write("wage", "1.234,50".to_owned());
        let values = form.values();
        assert_eq!(values["wage"], FieldValue::Number { number: 123_450 });
        assert_eq!(values["level"], FieldValue::Number { number: 40 });
        assert_eq!(values["papers"], FieldValue::Files { ids: vec![id] });
        assert!(!values.contains_key("name"));
    }

    /// Neyi: listede arama. Niçin: Türkçe harflerin eşliği telefonun kendi aramasında yoktur.
    /// Nasıl: “istanbul” yazılınca “İstanbul” bulunur.
    /// What: searching in a list. Why: the phone's own search does not match Turkish letters. How:
    /// typing “istanbul” finds “İstanbul”.
    #[test]
    fn options_are_searched_with_the_rules_of_the_library() {
        let labels = ["Ankara", "İstanbul", "Isparta"].map(str::to_owned);
        assert_eq!(search_options("istanbul".to_owned(), &labels), [1]);
        assert_eq!(ready_colors().len(), turevia_theme::SERIES.len());
    }
}
