//! Onay akışı.\
//! The approval flow.

use turevia_messages::Words;
use turevia_theme::{Icon, Tone};

/// Noktada ne yapıldığı.\
/// What is done at the step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepKind {
    /// Onay.\
    /// Approval.
    #[default]
    Approve,
    /// İmza.\
    /// Signature.
    Sign,
    /// İnceleme.\
    /// Review.
    Review,
    /// Bilgilendirme; yanıt beklenmez.\
    /// Informing; no answer is waited for.
    Inform,
}

impl StepKind {
    /// Bütün türler.\
    /// All the kinds.
    pub const ALL: [Self; 4] = [Self::Approve, Self::Sign, Self::Review, Self::Inform];

    /// Değişmeyen kısa adı.\
    /// Its short name, which never changes.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Approve => "approve",
            Self::Sign => "sign",
            Self::Review => "review",
            Self::Inform => "inform",
        }
    }

    /// Kullanıcının gördüğü adı.\
    /// The name the user sees.
    #[must_use]
    pub const fn name(self, words: &Words) -> &'static str {
        match self {
            Self::Approve => words.step_approve,
            Self::Sign => words.step_sign,
            Self::Review => words.step_review,
            Self::Inform => words.step_inform,
        }
    }

    /// Simgesi.\
    /// Its icon.
    #[must_use]
    pub const fn icon(self) -> Icon {
        match self {
            Self::Approve => Icon::Check,
            Self::Sign => Icon::Edit,
            Self::Review => Icon::Search,
            Self::Inform => Icon::Mail,
        }
    }
}

/// Akışın bir noktası.\
/// One step of the flow.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FlowStep {
    /// Değişmeyen kısa adı.\
    /// Its short name, which never changes.
    pub id: String,
    /// Kullanıcının verdiği ad. Boşsa türünün adı görünür.\
    /// The name given by the user. If it is empty the name of the kind is seen.
    pub title: String,
    /// Türü.\
    /// Its kind.
    pub kind: StepKind,
    /// Kişilerin adları.\
    /// The names of the people.
    pub people: Vec<String>,
    /// Herkesin yanıtı gerekli mi? Değilse biri yeter.\
    /// Is the answer of everyone needed? If not, one is enough.
    pub everyone: bool,
    /// Kaç günde yanıtlanması beklendiği; sıfırsa süre yoktur.\
    /// In how many days an answer is expected; zero means no time limit.
    pub days: u32,
    /// Reddedilince dönülen önceki nokta. Boşsa belge hazırlayana döner.\
    /// The earlier step to go back to when rejected. If empty, the document returns to its author.
    pub back: Option<String>,
}

impl FlowStep {
    /// Verilen kişilerin yanıtını bekleyen nokta.\
    /// A step that waits for the answer of the given people.
    pub fn new<P: Into<String>>(
        id: impl Into<String>,
        kind: StepKind,
        people: impl IntoIterator<Item = P>,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            people: people.into_iter().map(Into::into).collect(),
            ..Self::default()
        }
    }

    /// Görünen adı: kullanıcının yazdığı, yazmadıysa türünün adı.\
    /// Its seen name: what the user wrote, or the name of its kind.
    #[must_use]
    pub fn name(&self, words: &Words) -> &str {
        match self.title.trim() {
            "" => self.kind.name(words),
            own => own,
        }
    }
}

/// Noktanın, belgenin bulunduğu yere göre durumu.\
/// The state of a step relative to where the document is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowPlace {
    /// Geçildi.\
    /// Passed.
    Done,
    /// Belge burada bekliyor.\
    /// The document waits here.
    Current,
    /// Sırası gelmedi.\
    /// Its turn has not come.
    Waiting,
}

impl FlowPlace {
    /// Kullanıcının gördüğü adı.\
    /// The name the user sees.
    #[must_use]
    pub const fn name(self, words: &Words) -> &'static str {
        match self {
            Self::Done => words.flow_done,
            Self::Current => words.flow_current,
            Self::Waiting => words.flow_waiting,
        }
    }

    /// Rengi.\
    /// Its color.
    #[must_use]
    pub const fn tone(self) -> Tone {
        match self {
            Self::Done => Tone::Success,
            Self::Current => Tone::Info,
            Self::Waiting => Tone::Plain,
        }
    }
}

/// Belgenin sırayla geçtiği noktalar ve bulunduğu yer.\
/// The steps a document goes through in order, and where it is.
///
/// ```
/// use turevia_screens::{Flow, FlowStep, StepKind};
///
/// let mut flow = Flow::new([
///     FlowStep::new("sales", StepKind::Approve, ["Ada"]),
///     FlowStep::new("head", StepKind::Sign, ["Omar"]),
/// ]);
/// assert!(flow.start());
/// assert!(flow.approve("Ada"));
/// assert_eq!(flow.current().map(|step| step.id.as_str()), Some("head"));
/// assert!(flow.approve("Omar") && flow.is_finished());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Flow {
    steps: Vec<FlowStep>,
    at: Option<usize>,
    answered: Vec<String>,
}

impl Flow {
    /// Başlamamış akış. Önceki bir nokta olmayan dönüş yerleri kaldırılır.\
    /// A flow that has not started. Places to go back to that are not an earlier step are cleared.
    #[must_use]
    pub fn new(steps: impl IntoIterator<Item = FlowStep>) -> Self {
        let mut flow = Self {
            steps: steps.into_iter().collect(),
            ..Self::default()
        };
        flow.mend();
        flow
    }

    /// Noktalar, sırasıyla.\
    /// The steps in order.
    #[must_use]
    pub fn steps(&self) -> &[FlowStep] {
        &self.steps
    }

    /// Kısa adıyla nokta.\
    /// The step with the short name.
    #[must_use]
    pub fn step(&self, id: &str) -> Option<&FlowStep> {
        self.steps.iter().find(|step| step.id == id)
    }

    /// Belgenin beklediği nokta.\
    /// The step where the document waits.
    #[must_use]
    pub fn current(&self) -> Option<&FlowStep> {
        self.steps.get(self.at?)
    }

    /// Belgenin beklediği noktada yanıt vermiş kişiler.\
    /// The people who have answered at the step where the document waits.
    #[must_use]
    pub fn answered(&self) -> &[String] {
        &self.answered
    }

    /// Başlamış mı?\
    /// Has it started?
    #[must_use]
    pub const fn is_started(&self) -> bool {
        self.at.is_some()
    }

    /// Bütün noktalar geçildi mi?\
    /// Are all the steps passed?
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.at == Some(self.steps.len())
    }

    /// Noktanın durumu.\
    /// The state of the step.
    #[must_use]
    pub fn place(&self, id: &str) -> FlowPlace {
        match (self.position(id), self.at) {
            (Some(own), Some(at)) if own < at => FlowPlace::Done,
            (Some(own), Some(at)) if own == at => FlowPlace::Current,
            _ => FlowPlace::Waiting,
        }
    }

    /// Nokta düzenlenebilir mi?\
    /// Can the step be edited?
    #[must_use]
    pub fn is_open(&self, id: &str) -> bool {
        self.position(id).is_some() && self.place(id) != FlowPlace::Done
    }

    /// Nokta taşınabilir ve silinebilir mi?\
    /// Can the step be moved and removed?
    #[must_use]
    pub fn is_free(&self, id: &str) -> bool {
        self.position(id).is_some() && self.place(id) == FlowPlace::Waiting
    }

    /// Verilen sıraya nokta eklenebilir mi?\
    /// Can a step be added at the given place?
    #[must_use]
    pub fn can_add(&self, place: usize) -> bool {
        !self.is_finished() && place >= self.first_free() && place <= self.steps.len()
    }

    /// Kişisi olmayan noktalar; varken akış başlamaz.\
    /// The steps without people; the flow does not start while there are any.
    #[must_use]
    pub fn without_people(&self) -> Vec<&FlowStep> {
        let empty = |step: &&FlowStep| step.people.is_empty();
        self.steps.iter().filter(empty).collect()
    }

    /// Verilen noktadan önce gelen, reddedilince dönülebilecek noktalar.\
    /// The steps before the given one, to which a rejected document can go back.
    #[must_use]
    pub fn before(&self, id: &str) -> &[FlowStep] {
        &self.steps[..self.position(id).unwrap_or(0)]
    }

    /// Verilen sıraya boş bir onay noktası ekler ve kısa adını verir.\
    /// Adds an empty approval step at the given place and returns its short name.
    pub fn add(&mut self, place: usize) -> Option<String> {
        if !self.can_add(place) {
            return None;
        }
        let id = (1..)
            .map(|number| format!("step-{number}"))
            .find(|id| self.step(id).is_none())?;
        let step = FlowStep::new(id.clone(), StepKind::Approve, [""; 0]);
        self.steps.insert(place, step);
        Some(id)
    }

    /// Aynı kısa adlı noktanın yerine verileni koyar; değiştiyse `true`. Belgenin bulunduğu
    /// noktada beklenen kimse kalmadıysa belge ilerler.\
    /// Puts the given step in place of the one with the same short name; `true` if it changed. If
    /// nobody is waited for any more at the step where the document is, the document moves on.
    pub fn change(&mut self, step: FlowStep) -> bool {
        let Some(own) = self.position(&step.id).filter(|_| self.is_open(&step.id)) else {
            return false;
        };
        let old = std::mem::replace(&mut self.steps[own], step);
        self.mend();
        let changed = self.steps[own] != old;
        self.settle();
        changed
    }

    /// Noktayı siler; silindiyse `true`. Son nokta silinmez.\
    /// Removes the step; `true` if it was removed. The last step is not removed.
    pub fn remove(&mut self, id: &str) -> bool {
        let removes = self.is_free(id) && self.steps.len() > 1;
        if removes {
            self.steps.retain(|step| step.id != id);
            self.mend();
        }
        removes
    }

    /// Noktayı verilen sıraya taşır; yer değiştiyse `true`.\
    /// Moves the step to the given place; `true` if it moved.
    pub fn move_to(&mut self, id: &str, place: usize) -> bool {
        let Some(from) = self.position(id).filter(|_| self.is_free(id)) else {
            return false;
        };
        let place = place.clamp(self.first_free(), self.steps.len() - 1);
        if place == from {
            return false;
        }
        let step = self.steps.remove(from);
        self.steps.insert(place, step);
        self.mend();
        true
    }

    /// Akışı başlatır; başlamışsa, noktası yoksa veya kişisi olmayan nokta varsa `false`.\
    /// Starts the flow; `false` if it has started, has no steps or has a step without people.
    pub fn start(&mut self) -> bool {
        if self.is_started() || self.steps.is_empty() || !self.without_people().is_empty() {
            return false;
        }
        self.at = Some(0);
        self.settle();
        true
    }

    /// Kişi, belgenin beklediği noktada onay verebilir veya reddedebilir mi?\
    /// Can the person approve or reject at the step where the document waits?
    #[must_use]
    pub fn waits_for(&self, person: &str) -> bool {
        let waits = |step: &FlowStep| step.people.iter().any(|one| one == person);
        self.current().is_some_and(waits) && !self.answered.iter().any(|one| one == person)
    }

    /// Kişinin onayını işler; ondan yanıt beklenmiyorsa `false`.\
    /// Takes the approval of the person; `false` if no answer is expected from them.
    pub fn approve(&mut self, person: &str) -> bool {
        let waits = self.waits_for(person);
        if waits {
            self.answered.push(person.to_owned());
            self.settle();
        }
        waits
    }

    /// Belgeyi geri çevirir; kişiden yanıt beklenmiyorsa `false`. Dönülecek nokta yoksa akış
    /// başlamamış hâline gelir.\
    /// Sends the document back; `false` if no answer is expected from the person. If there is no
    /// step to go back to, the flow becomes one that has not started.
    pub fn reject(&mut self, person: &str) -> bool {
        let waits = self.waits_for(person);
        if waits {
            let back = self.current().and_then(|step| step.back.clone());
            self.at = back.and_then(|back| self.position(&back));
            self.answered.clear();
        }
        waits
    }

    fn position(&self, id: &str) -> Option<usize> {
        self.steps.iter().position(|step| step.id == id)
    }

    fn first_free(&self) -> usize {
        self.at.map_or(0, |at| at + 1)
    }

    /// Yanıtı tamam olan noktaları geçer.\
    /// Passes the steps whose answers are complete.
    fn settle(&mut self) {
        while let Some(step) = self.current() {
            let has = |person: &String| self.answered.contains(person);
            let complete = if step.everyone {
                !step.people.is_empty() && step.people.iter().all(has)
            } else {
                step.people.iter().any(has)
            };
            if step.kind != StepKind::Inform && !complete {
                return;
            }
            self.at = self.at.map(|at| at + 1);
            self.answered.clear();
        }
    }

    /// Önde olmayan veya yanıt beklemeyen dönüş yerlerini kaldırır.\
    /// Clears the steps to go back to that are not earlier or do not wait for an answer.
    fn mend(&mut self) {
        for own in 0..self.steps.len() {
            let (before, rest) = self.steps.split_at_mut(own);
            let step = &mut rest[0];
            let fits = |one: &FlowStep| {
                Some(&one.id) == step.back.as_ref() && one.kind != StepKind::Inform
            };
            if !before.iter().any(fits) {
                step.back = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flow() -> Flow {
        let mut head = FlowStep::new("head", StepKind::Sign, ["Lina"]);
        head.back = Some("legal".to_owned());
        let mut legal = FlowStep::new("legal", StepKind::Review, ["Omar", "Deniz"]);
        legal.everyone = true;
        Flow::new([
            FlowStep::new("sales", StepKind::Approve, ["Ada", "Grace"]),
            legal,
            FlowStep::new("tell", StepKind::Inform, ["Ada"]),
            head,
        ])
    }

    fn at(flow: &Flow) -> Option<&str> {
        flow.current().map(|step| step.id.as_str())
    }

    /// Dönüş yeri yalnız önceki bir nokta olabilir; baştan yanlış verilirse reddedilen belge
    /// yanıt alınmamış noktayı atlar. İlk noktaya sonraki, ikinci noktaya kendisi dönüş yeri
    /// verilir ve ilk nokta reddeder; belgenin hazırlayana döndüğüne bakılır.
    /// Only an earlier step can be the place to go back to; if a wrong one is given at the start, a
    /// rejected document skips a step that was not answered. The first step is given the next one
    /// and the second step itself, then the first rejects; the document is seen to return to its
    /// author.
    #[test]
    fn document_never_goes_back_to_a_later_step() {
        let mut steps = flow().steps;
        steps[0].back = Some("head".to_owned());
        steps[1].back = Some("legal".to_owned());
        let mut flow = Flow::new(steps);
        assert!(flow.steps()[..2].iter().all(|step| step.back.is_none()));
        assert_eq!(flow.steps()[3].back.as_deref(), Some("legal"));
        assert!(flow.start() && flow.reject("Ada") && !flow.is_started());
    }

    /// Belge doğru kişiyi beklemeli; yoksa yetkisiz onayla ilerler veya boşuna bekler. Dört noktalı
    /// akış baştan sona yürütülür: birinin yettiği, herkesin gerektiği ve yanıt beklenmeyen nokta
    /// sırayla geçilir, arada sırası gelmeyen kişi onaylamayı dener.
    /// The document must wait for the right person; otherwise it moves on with an approval without
    /// authority or waits in vain. A flow of four steps is run from start to end: a step where one
    /// is enough, one that needs everyone and one that waits for no answer are passed in turn,
    /// while a person whose turn has not come tries to approve.
    #[test]
    fn document_waits_for_one_or_for_everyone() {
        let mut flow = flow();
        assert!(!flow.approve("Ada"), "başlamadı");
        assert!(flow.start() && !flow.start());
        assert!(!flow.approve("Omar"), "sırası değil");
        assert!(flow.approve("Grace"));
        assert!(flow.approve("Omar") && !flow.approve("Omar"));
        assert_eq!(at(&flow), Some("legal"));
        assert!(flow.approve("Deniz"));
        assert_eq!(at(&flow), Some("head"), "bilgilendirme beklemez");
        assert!(flow.approve("Lina") && flow.is_finished());
        assert!(!flow.can_add(4) && !flow.is_open("head"));
    }

    /// Reddedilen belge seçilen noktaya dönmeli ve eski onaylar sayılmamalı; yoksa düzeltilen belge
    /// yeniden okunmadan geçer. Son nokta reddeder, dönülen noktanın onayları yeniden istenir;
    /// ardından dönüş yeri olmayan nokta reddeder ve akış başa alınır.
    /// A rejected document must go back to the chosen step and the old approvals must not count;
    /// otherwise a corrected document passes without being read again. The last step rejects and
    /// the approvals of the step gone back to are asked again; then a step with no place to go back
    /// to rejects and the flow returns to the start.
    #[test]
    fn rejected_document_goes_back_and_is_answered_again() {
        let mut flow = flow();
        flow.start();
        for person in ["Ada", "Omar", "Deniz"] {
            flow.approve(person);
        }
        assert!(!flow.reject("Ada") && flow.reject("Lina"));
        assert_eq!(at(&flow), Some("legal"));
        assert!(flow.approve("Omar"));
        assert!(flow.reject("Deniz"));
        assert!(!flow.is_started(), "dönülecek nokta yok");
        assert!(flow.start() && flow.answered().is_empty());
    }

    /// Süren akış düzenlenirken verilmiş onaylar geçerli kalmalı; geçilen nokta değişirse onayı
    /// kimin verdiği bilinmez. Akış ikinci noktaya getirilir; geçilen ve bekleyen noktada her
    /// değişiklik denenir, sonraki nokta en başa taşınmak istenir.
    /// Approvals already given must stay valid while a running flow is edited; if a passed step
    /// changed, nobody would know who approved. The flow is brought to the second step; every
    /// change is tried on the passed and the awaited step, and a later step is asked to move to the
    /// very start.
    #[test]
    fn passed_steps_do_not_change() {
        let mut flow = flow();
        flow.start();
        flow.approve("Ada");
        let sales = FlowStep::new("sales", StepKind::Sign, ["Lina"]);
        assert!(!flow.change(sales) && !flow.remove("sales"));
        assert!(!flow.remove("legal") && !flow.move_to("legal", 3));
        assert_eq!(flow.add(1), None);
        assert!(flow.move_to("head", 0), "en öndeki boş yere gider");
        assert_eq!(flow.place("head"), FlowPlace::Waiting);
        assert_eq!(flow.steps()[2].id, "head");
    }

    /// Reddedilen belge ileri gidemez; giderse aradaki onaylar atlanır. Dönüş yeri olan nokta en
    /// başa taşınır ve dönüş yerinin silindiğine bakılır; sonra bir noktaya, kendisinden sonraki
    /// nokta dönüş yeri olarak verilir.
    /// A rejected document cannot go forward; if it did, the approvals in between would be skipped.
    /// A step with a place to go back to is moved to the very start and that place is seen to be
    /// cleared; then a step is given a later one as the place to go back to.
    #[test]
    fn a_step_cannot_go_back_to_a_later_one() {
        let mut flow = flow();
        assert!(flow.move_to("head", 0));
        assert_eq!(flow.steps()[0].back, None);
        let mut legal = flow.step("legal").cloned().unwrap();
        legal.back = Some("tell".to_owned());
        assert!(!flow.change(legal), "sonraki noktaya dönülmez");
    }

    /// Kişisi olmayan noktaya gelen belgeyi kimse ilerletemez; bu yüzden akış hiç başlamamalı. Sona
    /// boş bir nokta eklenir ve başlatma denenir; nokta silinince akış başlar.
    /// Nobody can move on a document that reaches a step without people; so the flow must not start
    /// at all. An empty step is added at the end and starting is tried; once the step is removed
    /// the flow starts.
    #[test]
    fn a_flow_without_people_does_not_start() {
        let mut flow = flow();
        assert_eq!(flow.add(4).as_deref(), Some("step-1"));
        assert!(!flow.start());
        assert_eq!(flow.without_people().len(), 1);
        assert!(flow.remove("step-1") && flow.start());
    }

    /// Yanıtı beklenen kişi noktadan çıkarılırsa belge orada takılı kalmamalı. Herkesin yanıtı
    /// gereken noktada iki kişiden biri onaylar, onaylamayan kişi çıkarılır ve belgenin sonraki
    /// noktaya geçtiğine bakılır.
    /// If the person whose answer is awaited is taken off the step, the document must not be stuck
    /// there. At a step that needs everyone one of two people approves, the one who has not is
    /// taken off, and the document is seen to move to the next step.
    #[test]
    fn taking_away_the_awaited_person_lets_the_document_move_on() {
        let mut flow = flow();
        flow.start();
        flow.approve("Ada");
        flow.approve("Omar");
        let mut legal = flow.step("legal").cloned().unwrap();
        legal.people = vec!["Omar".to_owned()];
        assert!(flow.change(legal));
        assert_eq!(at(&flow), Some("head"));
    }
}
