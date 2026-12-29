use std::collections::VecDeque;
use std::time::Duration;

/// Ekrandaki bildirimlerin sırası.
/// The queue of the notices on the screen.
///
/// ```
/// use turevia_shell::NoticeQueue;
///
/// let mut queue = NoticeQueue::default();
/// let id = queue.push("Kaydedildi", false);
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

/// Sıradaki bir bildirim.
/// A notice in the queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown<T> {
    /// Sıra numarası; yeniden kullanılmaz.
    /// Its number, which is never used again.
    pub id: u64,
    /// Kullanıcı kapatana kadar kalır mı?
    /// Does it stay until the user closes it?
    pub stays: bool,
    /// Bildirim.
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
    /// Aynı anda görünen en çok bildirim.
    /// The most notices seen at the same time.
    pub const MOST: usize = 5;

    /// Bildirimin ekranda kaldığı süre.
    /// How long a notice stays on the screen.
    #[must_use]
    pub const fn time(has_action: bool) -> Duration {
        Duration::from_secs(if has_action { 10 } else { 5 })
    }

    /// Bildirimi ekler. Yer yoksa kalıcı olmayanların en eskisi kapanır; hepsi kalıcıysa yenisi
    /// sırasını bekler.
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

    /// Bildirimi kapatır; sırada bekleyen varsa yerine gelir.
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

    /// Görünen bildirimler, eskiden yeniye.
    /// The notices that are seen, from old to new.
    #[must_use]
    pub fn shown(&self) -> &[Shown<T>] {
        &self.shown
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
