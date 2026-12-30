//! Bildirimlerin sırası ve rozetin sayısı.
//! The queue of the notices and the number of the badge.

use std::sync::{Mutex, MutexGuard, PoisonError};

use turevia_shell as shell;
use turevia_shell::NoticeQueue;

use crate::Language;

/// Bildirimlerin ekrandaki yeri. Sağ ve sol, yazının yönüyle değişmez; dar ekranda ortalanır.
/// The place of the notices on the screen. Right and left do not change with the writing direction;
/// they are centered on a narrow screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum NoticePlace {
    /// Sol üst.
    /// Top left.
    TopLeft,
    /// Üstte, ortada.
    /// Top middle.
    Top,
    /// Sağ üst.
    /// Top right.
    TopRight,
    /// Sol alt.
    /// Bottom left.
    BottomLeft,
    /// Altta, ortada.
    /// Bottom middle.
    Bottom,
    /// Sağ alt.
    /// Bottom right.
    BottomRight,
}

/// Bildirimin görünüşü.
/// The look of a notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum NoticeLook {
    /// Zemini türünün renginde.
    /// Its ground is in the color of its kind.
    Filled,
    /// Zemini kart renginde, çerçevesi ve simgesi türünün renginde.
    /// Its ground is in the color of a card, its border and icon in the color of its kind.
    Outlined,
    /// Zemini türünün açık tonunda, simgesi türünün renginde.
    /// Its ground is in a light shade of its kind, its icon in the color of its kind.
    Soft,
}

/// Bildirimlerin yerinin ölçüleri.
/// The measures of the place of the notices.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct NoticeSpot {
    /// Üstte mi?
    /// Is it at the top?
    pub top: bool,
    /// Yatay yeri: solda 0, ortada 0,5, sağda 1.
    /// Its place across: 0 on the left, 0.5 in the middle, 1 on the right.
    pub across: f32,
}

/// Yerin ölçüleri.
/// The measures of the place.
#[must_use]
#[uniffi::export]
pub fn notice_spot(place: NoticePlace) -> NoticeSpot {
    let place = match place {
        NoticePlace::TopLeft => shell::NoticePlace::TopLeft,
        NoticePlace::Top => shell::NoticePlace::Top,
        NoticePlace::TopRight => shell::NoticePlace::TopRight,
        NoticePlace::BottomLeft => shell::NoticePlace::BottomLeft,
        NoticePlace::Bottom => shell::NoticePlace::Bottom,
        NoticePlace::BottomRight => shell::NoticePlace::BottomRight,
    };
    NoticeSpot {
        top: place.is_top(),
        across: place.across(),
    }
}

/// Yumuşak görünüşte türün renginin zemindeki payı.
/// The share of the color of the kind in the ground of the soft look.
#[must_use]
#[uniffi::export]
pub fn notice_soft_share() -> f32 {
    shell::NoticeLook::SOFT
}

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
