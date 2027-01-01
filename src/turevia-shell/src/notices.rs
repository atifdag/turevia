use std::collections::VecDeque;
use std::time::Duration;

/// Bildirimlerin ekrandaki yeri. Sağ ve sol, yazının yönüyle değişmez.\
/// The place of the notices on the screen. Right and left do not change with the writing direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NoticePlace {
    /// Sol üst.\
    /// Top left.
    TopLeft,
    /// Üstte, ortada.\
    /// Top middle.
    Top,
    /// Sağ üst.\
    /// Top right.
    TopRight,
    /// Sol alt.\
    /// Bottom left.
    BottomLeft,
    /// Altta, ortada.\
    /// Bottom middle.
    Bottom,
    /// Sağ alt.\
    /// Bottom right.
    #[default]
    BottomRight,
}

impl NoticePlace {
    /// Bütün yerler.\
    /// All places.
    pub const ALL: [Self; 6] = [
        Self::TopLeft,
        Self::Top,
        Self::TopRight,
        Self::BottomLeft,
        Self::Bottom,
        Self::BottomRight,
    ];

    /// Üstte mi?\
    /// Is it at the top?
    #[must_use]
    pub const fn is_top(self) -> bool {
        matches!(self, Self::TopLeft | Self::Top | Self::TopRight)
    }

    /// Yatay yeri: solda 0, ortada 0,5, sağda 1.\
    /// Its place across: 0 on the left, 0.5 in the middle, 1 on the right.
    #[must_use]
    pub const fn across(self) -> f32 {
        match self {
            Self::TopLeft | Self::BottomLeft => 0.0,
            Self::Top | Self::Bottom => 0.5,
            Self::TopRight | Self::BottomRight => 1.0,
        }
    }
}

/// Bildirimin görünüşü.\
/// The look of a notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NoticeLook {
    /// Zemini türünün renginde.\
    /// Its ground is in the color of its kind.
    #[default]
    Filled,
    /// Zemini kart renginde, çerçevesi ve simgesi türünün renginde.\
    /// Its ground is in the color of a card, its border and icon in the color of its kind.
    Outlined,
    /// Zemini türünün açık tonunda, simgesi türünün renginde.\
    /// Its ground is in a light shade of its kind, its icon in the color of its kind.
    Soft,
}

impl NoticeLook {
    /// Bütün görünüşler.\
    /// All looks.
    pub const ALL: [Self; 3] = [Self::Filled, Self::Outlined, Self::Soft];

    /// Yumuşak görünüşte türün renginin zemindeki payı.\
    /// The share of the color of the kind in the ground of the soft look.
    pub const SOFT: f32 = 0.14;
}

/// Bütün bildirimlerin ortak ayarı.\
/// The setting shared by all notices.
///
/// ```
/// use turevia_shell::{NoticeLook, NoticePlace, NoticeStyle};
///
/// let style = NoticeStyle::new(NoticePlace::TopRight, NoticeLook::Soft).without_close();
/// assert!(!style.shows_close(false));
/// assert!(style.shows_close(true), "hatayı kullanıcı kapatır");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoticeStyle {
    /// Yeri.\
    /// The place.
    pub place: NoticePlace,
    /// Görünüşü.\
    /// The look.
    pub look: NoticeLook,
    no_close: bool,
}

impl NoticeStyle {
    /// Verilen yerde ve görünüşte, kapatma düğmeli bildirim.\
    /// A notice with a close button, at the given place and with the given look.
    #[must_use]
    pub const fn new(place: NoticePlace, look: NoticeLook) -> Self {
        Self {
            place,
            look,
            no_close: false,
        }
    }

    /// Kapatma düğmesini kaldırır. Kullanıcı kapatana kadar kalan bildirimde düğme yine durur.\
    /// Takes the close button away. It still stands on a notice that stays until the user closes
    /// it.
    #[must_use]
    pub const fn without_close(mut self) -> Self {
        self.no_close = true;
        self
    }

    /// Kapatma düğmesi görünür mü?\
    /// Is the close button seen?
    #[must_use]
    pub const fn shows_close(self, stays: bool) -> bool {
        stays || !self.no_close
    }
}

/// Ekrandaki bildirimlerin sırası.\
/// The queue of the notices on the screen.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_messages::Words;
/// use turevia_shell::NoticeQueue;
///
/// let mut queue = NoticeQueue::default();
/// let id = queue.push(Words::of(&Locale::TURKISH).sent, false);
/// assert_eq!(queue.shown().len(), 1);
/// queue.close(id);
/// assert!(queue.shown().is_empty());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeQueue<T> {
    next: u64,
    shown: Vec<Shown<T>>,
    waiting: VecDeque<Shown<T>>,
}

/// Sıradaki bir bildirim.\
/// A notice in the queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown<T> {
    /// Sıra numarası; yeniden kullanılmaz.\
    /// Its number, which is never used again.
    pub id: u64,
    /// Kullanıcı kapatana kadar kalır mı?\
    /// Does it stay until the user closes it?
    pub stays: bool,
    /// Bildirim.\
    /// The notice.
    pub notice: T,
}

impl<T> Default for NoticeQueue<T> {
    fn default() -> Self {
        Self {
            next: 0,
            shown: Vec::new(),
            waiting: VecDeque::new(),
        }
    }
}

impl<T> NoticeQueue<T> {
    /// Aynı anda görünen en çok bildirim.\
    /// The most notices seen at the same time.
    pub const MOST: usize = 5;

    /// Bildirimin ekranda kaldığı süre.\
    /// How long a notice stays on the screen.
    #[must_use]
    pub const fn time(has_action: bool) -> Duration {
        Duration::from_secs(if has_action { 10 } else { 5 })
    }

    /// Bildirimi ekler. Yer yoksa kalıcı olmayanların en eskisi kapanır; hepsi kalıcıysa yenisi
    /// sırasını bekler.\
    /// Adds the notice. If there is no room the oldest one that does not stay is closed; if all of
    /// them stay the new one waits for its turn.
    pub fn push(&mut self, notice: T, stays: bool) -> u64 {
        let id = self.next;
        self.next += 1;
        let one = Shown { id, stays, notice };
        if self.shown.len() == Self::MOST {
            let Some(oldest) = self.shown.iter().position(|one| !one.stays) else {
                self.waiting.push_back(one);
                return id;
            };
            self.shown.remove(oldest);
        }
        self.shown.push(one);
        id
    }

    /// Bildirimi kapatır; sırada bekleyen varsa yerine gelir.\
    /// Closes the notice; if one is waiting it takes the place.
    pub fn close(&mut self, id: u64) {
        self.waiting.retain(|one| one.id != id);
        self.shown.retain(|one| one.id != id);
        while self.shown.len() < Self::MOST
            && let Some(next) = self.waiting.pop_front()
        {
            self.shown.push(next);
        }
    }

    /// Görünen bildirimler, eskiden yeniye.\
    /// The notices that are seen, from old to new.
    #[must_use]
    pub fn shown(&self) -> &[Shown<T>] {
        &self.shown
    }

    /// Görünen bildirimler, yukarıdan aşağıya: en yenisi kenara en yakın olandır.\
    /// The notices that are seen, from top to bottom: the newest is the one nearest to the edge.
    pub fn rows(&self, place: NoticePlace) -> impl Iterator<Item = &Shown<T>> {
        let (mut old, mut new) = (self.shown.iter(), self.shown.iter().rev());
        std::iter::from_fn(move || {
            if place.is_top() {
                new.next()
            } else {
                old.next()
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(queue: &NoticeQueue<u8>) -> Vec<u8> {
        queue.shown().iter().map(|one| one.notice).collect()
    }

    /// Yeni bildirimler okunmamış hatayı ekrandan atmamalı. Bir hatadan sonra sığmayacak kadar
    /// bildirim eklenir ve kalanlara bakılır.
    /// New notices must not push an unread error off the screen. More notices than fit are added
    /// after an error and what is left is checked.
    #[test]
    fn the_oldest_leaves_but_errors_stay() {
        let mut queue = NoticeQueue::default();
        queue.push(0, true);
        for notice in 1..7 {
            queue.push(notice, false);
        }
        assert_eq!(seen(&queue), [0, 3, 4, 5, 6]);
    }

    /// Neyi: bildirimlerin üstten alta dizilişi. Niçin: yeni bildirim eskilerin arkasında kalırsa
    /// görülmez. Nasıl: iki bildirim eklenir, üstte ve altta en yenisinin kenarda olduğuna bakılır.
    /// What: the order of the notices from top to bottom. Why: a new notice behind the old ones is
    /// not seen. How: two notices are added and the newest is checked to be at the edge, both at the
    /// top and at the bottom.
    #[test]
    fn the_newest_is_nearest_to_the_edge() {
        let mut queue = NoticeQueue::default();
        queue.push(1, false);
        queue.push(2, false);
        let rows = |place| queue.rows(place).map(|one| one.notice).collect::<Vec<_>>();
        assert_eq!(rows(NoticePlace::Top), [2, 1]);
        assert_eq!(rows(NoticePlace::BottomLeft), [1, 2]);
    }

    /// Bütün yerler hatalarla doluyken yeni bildirim kaybolmamalı. Beş hatanın ardından iki
    /// bildirim eklenir; bir hata kapanınca bekleyenin geldiğine, kapatılanın gelmediğine bakılır.
    /// A new notice must not be lost while errors take every place. Two notices are added after
    /// five errors; when an error is closed the waiting one is seen to come and the closed one not.
    #[test]
    fn a_new_one_waits_when_every_place_is_taken_by_errors() {
        let mut queue = NoticeQueue::default();
        let first = queue.push(0, true);
        for notice in 1..5 {
            queue.push(notice, true);
        }
        queue.push(5, false);
        let gone = queue.push(6, false);
        assert_eq!(seen(&queue), [0, 1, 2, 3, 4]);
        queue.close(gone);
        queue.close(first);
        assert_eq!(seen(&queue), [1, 2, 3, 4, 5]);
    }
}
