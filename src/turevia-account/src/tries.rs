//! Deneme sınırı.\
//! The limit on tries.

use std::time::Duration;

use turevia_db::{Clock, Column, Db, Error, Result, Stamp, Table};
use turevia_validation::Kind;

use crate::key::digest;

const KEY: Column<String> = Column::text("who", 64);
const COUNT: Column<i64> = Column::new("tries");
const LAST: Column<Stamp> = Column::new("last_try");
const NEXT: Column<Stamp> = Column::new("next_try");
pub(crate) const TRIES: Table =
    Table::new("turevia_tries", &[&KEY, &COUNT, &LAST, &NEXT]).key(&["who"]);

/// Art arda yanlış denemelerin sınırı.\
/// The limit on wrong tries one after another.
///
/// İlk `free` deneme beklemeden yapılır. Sonra her yanlışta beklenecek süre iki katına çıkar ve `longest`
/// süresini geçmez. Son denemenin üstünden `forget` geçince sayı sıfırlanır.\
/// The first `free` tries are made without waiting. After that the time to wait doubles with every wrong one
/// and does not pass `longest`. The count goes back to zero when `forget` has passed since the last try.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limit {
    /// Beklemeden yapılan deneme sayısı.\
    /// The number of tries made without waiting.
    pub free: u32,
    /// İlk bekleme.\
    /// The first wait.
    pub first: Duration,
    /// En uzun bekleme.\
    /// The longest wait.
    pub longest: Duration,
    /// Denemelerin unutulduğu süre.\
    /// The time after which the tries are forgotten.
    pub forget: Duration,
}

impl Limit {
    fn wait(&self, count: i64) -> Duration {
        let over = count - i64::from(self.free);
        let Ok(over) = u32::try_from(over) else {
            return Duration::ZERO;
        };
        let double = 2_u32.saturating_pow(over.min(20));
        self.first.saturating_mul(double).min(self.longest)
    }
}

/// Neyin sayıldığı. Tabloda adres veya e-posta değil, özeti durur.\
/// What is counted. Not the address or the e-mail but its digest stands in the table.
pub(crate) fn counted(kind: &str, who: &str) -> String {
    digest(&["try", kind, who])
}

/// Aynı anda çok istek gelirse bir satır için kaç kez yeniden deneneceği.\
/// How many times it is tried again for one row if many requests come at once.
const ROUNDS: u32 = 20;

/// Bir deneme hakkı alır; denemeden önce çağrılır. Hak sayıyla birlikte tek komutta alınır, bu yüzden aynı
/// anda gelen istekler sınırı aşamaz.\
/// Takes the right to one try; it is called before trying. The right is taken with the count in a single
/// command, so requests that come at the same time cannot pass the limit.
pub(crate) async fn take(db: &Db, clock: &Clock, key: &str, limit: Limit) -> Result<()> {
    for _ in 0..ROUNDS {
        let now = clock.now();
        let Some(row) = db.first(&TRIES.select().filter(KEY.is(key))).await? else {
            let add = TRIES.insert().set(&KEY, key).set(&COUNT, 1);
            let add = add.set(&LAST, now).set(&NEXT, now.after(limit.wait(1)));
            match db.run(&add).await {
                Err(error) if error.kind() == Kind::AlreadyExists => continue,
                done => return done.map(|_| ()),
            }
        };
        let (count, last, next) = (row.get(&COUNT), row.get(&LAST), row.get(&NEXT));
        if next > now {
            return Err(wait(now, next));
        }
        let own = if last.after(limit.forget) <= now {
            1
        } else {
            count + 1
        };
        let same = KEY.is(key).and(COUNT.is(count)).and(LAST.is(last));
        let step = TRIES.update_all(same.and(NEXT.is(next))).set(&COUNT, own);
        let step = step.set(&LAST, now).set(&NEXT, now.after(limit.wait(own)));
        if db.run(&step).await? == 1 {
            return Ok(());
        }
    }
    let now = clock.now();
    Err(wait(now, now.after(Duration::from_secs(1))))
}

fn wait(now: Stamp, next: Stamp) -> Error {
    let left = u64::try_from(next.0.saturating_sub(now.0)).unwrap_or(0);
    // Saniyeye yukarı yuvarlanır; erken gelen yeniden reddedilmesin.
    // It is rounded up to a second, so that one who comes early is not refused again.
    let left = Duration::from_secs(left.div_ceil(1000).max(1));
    Error::new(Kind::TooManyRequests, "too many tries").wait(left)
}

/// Doğru denemeden sonra sayıyı siler.\
/// Deletes the count after a right try.
pub(crate) async fn forget(db: &Db, key: &str) -> Result<()> {
    db.run(&TRIES.delete_all(KEY.is(key))).await.map(|_| ())
}

/// Artık sayılmayan eski satırları siler.\
/// Deletes the old rows that no longer count.
pub(crate) async fn clean(db: &Db, before: Stamp) -> Result<u64> {
    let old = LAST.less(before).and(NEXT.less(before));
    db.run(&TRIES.delete_all(old)).await
}
