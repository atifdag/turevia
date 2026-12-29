//! Bildirimlerin sırası ve rozetin sayısı.
//! The queue of the notices and the number of the badge.

use std::sync::{Mutex, MutexGuard, PoisonError};

use turevia_shell::NoticeQueue;

use crate::Language;

/// Hangi bildirimin göründüğünü sıra numarasıyla tutar; yazısı ve düğmesi telefondadır.
/// Keeps which notice is seen by its number; its text and button are on the phone.
#[derive(Debug, Default, uniffi::Object)]
pub struct NoticeOrder(Mutex<NoticeQueue<()>>);

impl NoticeOrder {
    fn lock(&self) -> MutexGuard<'_, NoticeQueue<()>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[uniffi::export]
impl NoticeOrder {
    /// Boş sıra.
    /// An empty queue.
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Bildirime sıra numarası verir. `stays`, kullanıcı kapatana kadar kalacağını söyler.
    /// Gives a number to the notice. `stays` tells that it remains until the user closes it.
    pub fn push(&self, stays: bool) -> i64 {
        self.lock().push((), stays).cast_signed()
    }

    /// Bildirimi kapatır; sırada bekleyen varsa yerine gelir.
    /// Closes the notice; if one is waiting it takes the place.
    pub fn close(&self, id: i64) {
        self.lock().close(id.cast_unsigned());
    }

    /// Görünen bildirimler, eskiden yeniye.
    /// The notices that are seen, from old to new.
    pub fn shown(&self) -> Vec<i64> {
        let queue = self.lock();
        queue
            .shown()
            .iter()
            .map(|one| one.id.cast_signed())
            .collect()
    }
}

/// Bildirimin ekranda kaldığı süre, saniye.
/// How long a notice stays on the screen, in seconds.
#[must_use]
#[uniffi::export]
pub fn notice_seconds(has_action: bool) -> i64 {
    NoticeQueue::<()>::time(has_action).as_secs().cast_signed()
}

/// Öğenin köşesindeki sayının yazılışı; 99'dan büyükse “99+”.
/// How the number at the corner of an item is written; “99+” if it is greater than 99.
#[must_use]
#[uniffi::export]
pub fn badge_text(count: u32, language: &Language) -> String {
    turevia_shell::badge_text(count, &language.locale())
}
