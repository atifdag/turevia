//! Onay akışını telefonun ekranına açar.
//! Opens the approval flow to the phone's screen.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use turevia_form::{Field, Form, Value, Values};
use turevia_locale::{Locale, fill};
use turevia_messages::Words;
use turevia_screens::{Flow, FlowPlace, FlowStep, Person, StepKind};
use turevia_validation::{CountRule, NumberRule};

use crate::people::told;
use crate::{Language, PhoneForm, PhonePerson, StateMark, TableOption};

/// Reddedilince hazırlayana dönüşün seçenekteki kısa adı.
/// The short name of returning to the author when rejected, among the options.
const AUTHOR: &str = "-";
/// Yanıtı herkesten beklemenin seçenekteki kısa adı.
/// The short name of waiting for the answer of everyone, among the options.
const EVERYONE: &str = "everyone";
/// Birinin yanıtının yetmesinin seçenekteki kısa adı.
/// The short name of one answer being enough, among the options.
const ANYONE: &str = "anyone";

/// Akışın görünen bir noktası.
/// A step of the flow that is seen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FlowLine {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Simgesinin kısa adı.
    /// The short name of its icon.
    pub icon: String,
    /// Adı.
    /// Its name.
    pub name: String,
    /// Adın altındaki satırlar: türü, kişileri, süresi ve dönüş yeri.
    /// The lines below the name: its kind, its people, its time and where it goes back to.
    pub details: Vec<String>,
    /// Kişi seçilmediğini söyleyen uyarı.
    /// The warning that nobody has been chosen.
    pub warning: Option<String>,
    /// Bilinen kişileri.
    /// Its known people.
    pub people: Vec<PhonePerson>,
    /// Belgenin yerine göre durumu; başlamamış akışta yoktur.
    /// Its state by the place of the document; none in a flow that has not started.
    pub state: Option<StateMark>,
    /// Geçildi mi?
    /// Has it been passed?
    pub passed: bool,
    /// Düzenlenebilir mi?
    /// Can it be edited?
    pub open: bool,
    /// Yukarı taşınabilir mi?
    /// Can it be moved up?
    pub rises: bool,
    /// Aşağı taşınabilir mi?
    /// Can it be moved down?
    pub sinks: bool,
    /// Silinebilir mi?
    /// Can it be removed?
    pub removable: bool,
    /// Ekran okuyucunun okuduğu.
    /// What the screen reader reads.
    pub told: String,
}

/// Nokta formunun seçenekleri.
/// The options of the form of a step.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FlowOptions {
    /// Noktanın türleri.
    /// The kinds of a step.
    pub kinds: Vec<TableOption>,
    /// Kişiler.
    /// The people.
    pub people: Vec<TableOption>,
    /// Kimin yanıtı gerektiği.
    /// Whose answer is needed.
    pub answers: Vec<TableOption>,
    /// Reddedilince dönülecek yerler.
    /// The places to go back to when rejected.
    pub backs: Vec<TableOption>,
}

/// Telefondaki onay akışı. Uygulamanın Rust bölümü kurar, ekran çizer.
/// The approval flow on the phone. The Rust part of the app builds it and the screen draws it.
#[derive(Debug, uniffi::Object)]
pub struct PhoneFlow {
    inner: Mutex<Flow>,
    people: Vec<Person>,
}

impl PhoneFlow {
    /// Akışı ve seçilebilecek kişileri verir.
    /// Gives the flow and the people who can be chosen.
    #[must_use]
    pub const fn new(flow: Flow, people: Vec<Person>) -> Self {
        Self {
            inner: Mutex::new(flow),
            people,
        }
    }

    /// Rust'ta akışa doğrudan ulaşır.
    /// Reaches the flow directly in Rust.
    pub fn with<T>(&self, act: impl FnOnce(&mut Flow) -> T) -> T {
        act(&mut self.lock())
    }

    fn lock(&self) -> MutexGuard<'_, Flow> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn line(&self, flow: &Flow, at: usize, locale: &Locale) -> FlowLine {
        let (step, words) = (&flow.steps()[at], Words::of(locale));
        let place = flow.is_started().then(|| flow.place(&step.id));
        let mut details = Vec::new();
        if !step.title.trim().is_empty() {
            details.push(step.kind.name(words).to_owned());
        }
        if !step.people.is_empty() {
            details.push(step.people.join(", "));
        }
        if step.days > 0 {
            let count = [("count", i64::from(step.days).into())];
            details.push(fill(words.day_count, locale, &count));
        }
        if let Some(back) = step.back.as_ref().and_then(|back| flow.step(back)) {
            let name = [("name", back.name(words).into())];
            details.push(fill(words.flow_back_to, locale, &name));
        }
        let warning = step.people.is_empty().then_some(words.flow_no_people);
        let state = place.map(|place| StateMark::new(place.name(words), place.tone()));
        let mut parts = vec![step.name(words).to_owned()];
        parts.extend(details.iter().cloned());
        parts.extend(warning.map(str::to_owned));
        parts.extend(state.iter().map(|state| state.name.clone()));
        let (free, passed) = (flow.is_free(&step.id), place == Some(FlowPlace::Done));
        let icon = if passed {
            turevia_theme::Icon::Success
        } else {
            step.kind.icon()
        };
        let known = self.people.iter();
        let known = known.filter(|person| step.people.contains(&person.name));
        FlowLine {
            id: step.id.clone(),
            icon: icon.id().to_owned(),
            name: step.name(words).to_owned(),
            details,
            warning: warning.map(str::to_owned),
            people: known.map(Into::into).collect(),
            state,
            passed,
            open: flow.is_open(&step.id),
            rises: free && at > 0 && flow.can_add(at - 1),
            sinks: free && at + 1 < flow.steps().len(),
            removable: free && flow.steps().len() > 1,
            told: told(parts),
        }
    }
}

#[uniffi::export]
impl PhoneFlow {
    /// Noktalar, sırasıyla.
    /// The steps in order.
    pub fn lines(&self, language: &Language) -> Vec<FlowLine> {
        let (flow, locale) = (self.lock(), language.locale());
        let steps = 0..flow.steps().len();
        steps.map(|at| self.line(&flow, at, &locale)).collect()
    }

    /// Verilen sıraya nokta eklenebilir mi?
    /// Can a step be added at the given place?
    pub fn can_add(&self, place: i32) -> bool {
        usize::try_from(place).is_ok_and(|place| self.lock().can_add(place))
    }

    /// Verilen sıraya boş bir onay noktası ekler ve kısa adını verir.
    /// Adds an empty approval step at the given place and returns its short name.
    pub fn add(&self, place: i32) -> Option<String> {
        self.lock().add(usize::try_from(place).ok()?)
    }

    /// Noktayı siler; silindiyse `true`.
    /// Removes the step; `true` if it was removed.
    pub fn remove(&self, id: &str) -> bool {
        self.lock().remove(id)
    }

    /// Noktayı verilen sıraya taşır; yer değiştiyse `true`.
    /// Moves the step to the given place; `true` if it moved.
    pub fn move_to(&self, id: &str, place: i32) -> bool {
        usize::try_from(place).is_ok_and(|place| self.lock().move_to(id, place))
    }

    /// Noktanın ayar formu: `title`, `kind`, `people`, `answer`, `days` ve `back`.
    /// The settings form of the step: `title`, `kind`, `people`, `answer`, `days` and `back`.
    pub fn form(&self, id: &str, language: &Language) -> Arc<PhoneForm> {
        let mut form = Form::new(
            language.locale(),
            [
                Field::text("title"),
                Field::choice("kind").required(),
                Field::choices("people", CountRule::new()),
                Field::choice("answer").required(),
                Field::number("days", NumberRule::new(0).min(0).max(999)),
                Field::choice("back").required(),
            ],
        );
        if let Some(step) = self.lock().step(id) {
            let answer = if step.everyone { EVERYONE } else { ANYONE };
            let back = step.back.as_deref().unwrap_or(AUTHOR);
            form.set("title", step.title.as_str());
            form.set("kind", Value::Choice(step.kind.id().to_owned()));
            form.set("people", Value::Choices(step.people.clone()));
            form.set("answer", Value::Choice(answer.to_owned()));
            form.set("back", Value::Choice(back.to_owned()));
            if step.days > 0 {
                form.set("days", i64::from(step.days));
            }
        }
        Arc::new(PhoneForm::new(form))
    }

    /// Noktanın formundaki seçenekler.
    /// The options in the form of the step.
    pub fn options(&self, id: &str, language: &Language) -> FlowOptions {
        let (flow, locale) = (self.lock(), language.locale());
        let words = Words::of(&locale);
        let option = |id: &str, label: &str| TableOption {
            id: id.to_owned(),
            label: label.to_owned(),
        };
        let before = flow.before(id).iter();
        let before = before.filter(|step| step.kind != StepKind::Inform);
        let mut backs = vec![option(AUTHOR, words.flow_author)];
        backs.extend(before.map(|step| option(&step.id, step.name(words))));
        let people = self.people.iter();
        FlowOptions {
            kinds: StepKind::ALL
                .map(|kind| option(kind.id(), kind.name(words)))
                .into(),
            people: people.map(|one| option(&one.name, &one.name)).collect(),
            answers: vec![
                option(ANYONE, words.flow_anyone),
                option(EVERYONE, words.flow_everyone),
            ],
            backs,
        }
    }

    /// Formda yazılanları noktaya işler; değiştiyse `true`.
    /// Takes what is written in the form to the step; `true` if it changed.
    pub fn save(&self, id: &str, form: &PhoneForm) -> bool {
        let values = form.with(|form| form.values());
        self.lock().change(read(id, &values))
    }

    /// Kişisi olmayan nokta var mı? Varken akış başlamaz.
    /// Is there a step without people? The flow does not start while there is one.
    pub fn lacks_people(&self) -> bool {
        !self.lock().without_people().is_empty()
    }

    /// Akışı başlatır; başlatılamadıysa `false`.
    /// Starts the flow; `false` if it could not be started.
    pub fn start(&self) -> bool {
        self.lock().start()
    }

    /// Başlamış mı?
    /// Has it started?
    pub fn is_started(&self) -> bool {
        self.lock().is_started()
    }

    /// Bütün noktalar geçildi mi?
    /// Are all the steps passed?
    pub fn is_finished(&self) -> bool {
        self.lock().is_finished()
    }

    /// Kişiden yanıt bekleniyor mu?
    /// Is an answer expected from the person?
    pub fn waits_for(&self, person: &str) -> bool {
        self.lock().waits_for(person)
    }

    /// Belgenin beklediği noktada yanıtı gelmeyen kişiler.
    /// The people who have not answered at the step where the document waits.
    pub fn waited(&self) -> Vec<String> {
        let flow = self.lock();
        let people = flow.current().map(|step| step.people.clone());
        let mut people = people.unwrap_or_default();
        people.retain(|person| flow.waits_for(person));
        people
    }

    /// Kişinin onayını işler; ondan yanıt beklenmiyorsa `false`.
    /// Takes the approval of the person; `false` if no answer is expected from them.
    pub fn approve(&self, person: &str) -> bool {
        self.lock().approve(person)
    }

    /// Belgeyi geri çevirir; kişiden yanıt beklenmiyorsa `false`.
    /// Sends the document back; `false` if no answer is expected from the person.
    pub fn reject(&self, person: &str) -> bool {
        self.lock().reject(person)
    }
}

fn read(id: &str, values: &Values) -> FlowStep {
    let choice = |name: &str| match values.get(name) {
        Some(Value::Choice(own)) => own.as_str(),
        _ => "",
    };
    let kind = StepKind::ALL
        .into_iter()
        .find(|kind| kind.id() == choice("kind"));
    let kind = kind.unwrap_or_default();
    // Yanıt beklemeyen noktanın süresi ve dönüş yeri yoktur.
    // A step that waits for no answer has no time limit and nowhere to go back to.
    let waits = kind != StepKind::Inform;
    let days = match values.get("days") {
        Some(Value::Number(days)) if waits => u32::try_from(*days).unwrap_or(0),
        _ => 0,
    };
    FlowStep {
        id: id.to_owned(),
        title: match values.get("title") {
            Some(Value::Text(title)) => title.clone(),
            _ => String::new(),
        },
        kind,
        people: match values.get("people") {
            Some(Value::Choices(people)) => people.clone(),
            _ => Vec::new(),
        },
        everyone: waits && choice("answer") == EVERYONE,
        days,
        back: Some(choice("back"))
            .filter(|back| waits && !back.is_empty() && *back != AUTHOR)
            .map(str::to_owned),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: noktanın formla değişmesi ve ilk noktanın dönüş yeri. Niçin: formdaki değer akışa
    /// yanlış işlenirse belge yanlış kişiye gider. Nasıl: ikinci nokta forma alınır, kişileri ve
    /// dönüş yeri değiştirilir, sonra akış başlatılıp reddedilir.
    /// What: a step is changed with its form, and where it goes back to. Why: if a value in the form
    /// reached the flow wrong, the document would go to the wrong person. How: the second step is
    /// taken into the form, its people and where it goes back to are changed, then the flow is
    /// started and rejected.
    #[test]
    fn a_step_is_changed_with_its_form() {
        let steps = [
            FlowStep::new("sales", StepKind::Approve, ["Ada"]),
            FlowStep::new("head", StepKind::Approve, [""; 0]),
        ];
        let people = vec!["Ada".into(), "Omar".into(), "Lina".into()];
        let flow = PhoneFlow::new(Flow::new(steps), people);
        let turkish = crate::choose_language("tr");
        assert!(flow.lacks_people() && !flow.start());
        assert_eq!(flow.lines(&turkish)[1].told, "Onay, Kişi seçilmedi");
        let form = flow.form("head", &turkish);
        form.choose("kind", Some("sign".to_owned()));
        form.choose_all("people", vec!["Omar".to_owned(), "Lina".to_owned()]);
        form.choose("answer", Some(EVERYONE.to_owned()));
        form.choose("back", Some("sales".to_owned()));
        form.write("days", "3".to_owned());
        assert_eq!(flow.options("head", &turkish).backs.len(), 2);
        assert!(flow.save("head", &form) && !flow.save("head", &form));
        let told = &flow.lines(&turkish)[1].told;
        assert_eq!(told, "İmza, Omar, Lina, 3 gün, Reddedilirse Onay");
        assert!(flow.start() && flow.approve("Ada") && flow.approve("Omar"));
        assert_eq!(flow.waited(), ["Lina"]);
        assert!(!flow.save("sales", &flow.form("sales", &turkish)));
        assert!(flow.reject("Lina"));
        assert_eq!(flow.waited(), ["Ada"]);
    }
}
