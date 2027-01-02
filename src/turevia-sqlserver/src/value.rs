//! Değerlerin SQL Server'daki karşılığı.\
//! What values are in SQL Server.

use std::borrow::Cow;

use tiberius::numeric::Numeric;
use tiberius::time::{Date as Day, DateTime2, Time as Clock};
use tiberius::{ColumnData, ToSql};
use turevia_db::{Bind, Id, Stamp, Type, Value};
use turevia_locale::{Date, DateTime, Time};

/// 1 Ocak 1970'in gün sırası.\
/// The order of the day 1 January 1970.
const FIRST_DAY: i64 = 719_162;
/// Bir günün milisaniyesi.\
/// The milliseconds of a day.
const DAY: i64 = 86_400_000;
/// 31 Aralık 9999'un gün sırası; SQL Server daha sonrasını saklamaz.\
/// The order of the day 31 December 9999; SQL Server does not store later ones.
const LAST_DAY: i64 = 3_652_058;

/// Gönderilen değer.\
/// A value that is sent.
#[derive(Debug)]
pub struct Sent<'a>(pub &'a Bind);

fn day(date: Date) -> Day {
    Day::new(date.number().unsigned_abs())
}

/// Saat, saniye sayısı olarak gider.\
/// The time goes as a number of seconds.
fn clock(time: Time) -> Clock {
    Clock::new(
        u64::from(time.hour()) * 3600 + u64::from(time.minute()) * 60,
        0,
    )
}

impl ToSql for Sent<'_> {
    fn to_sql(&self) -> ColumnData<'_> {
        match &self.0.value {
            Value::Flag(flag) => ColumnData::Bit(Some(*flag)),
            Value::Number(number) => match self.0.kind {
                Type::Number(decimals @ 1..) => {
                    let number = Numeric::new_with_scale((*number).into(), decimals);
                    ColumnData::Numeric(Some(number))
                }
                _ => ColumnData::I64(Some(*number)),
            },
            Value::Text(text) => ColumnData::String(Some(Cow::Borrowed(text))),
            Value::Date(date) => ColumnData::Date(Some(day(*date))),
            Value::Time(time) => ColumnData::Time(Some(clock(*time))),
            Value::DateTime(moment) => {
                let moment = DateTime2::new(day(moment.date), clock(moment.time));
                ColumnData::DateTime2(Some(moment))
            }
            Value::Stamp(stamp) => {
                // Saklanamayacak kadar uzak an, en yakın güne çekilir.
                // A moment too far to be stored is pulled to the nearest day.
                let days = (stamp.0.div_euclid(DAY) + FIRST_DAY).clamp(0, LAST_DAY);
                let rest = stamp.0.rem_euclid(DAY).unsigned_abs();
                let day = Day::new(u32::try_from(days).unwrap_or(0));
                ColumnData::DateTime2(Some(DateTime2::new(day, Clock::new(rest, 3))))
            }
            Value::Id(id) => ColumnData::Binary(Some(Cow::Owned(id.bytes().to_vec()))),
            Value::Bytes(bytes) => ColumnData::Binary(Some(Cow::Borrowed(bytes))),
            _ => empty(self.0.kind),
        }
    }
}

/// Boş değer de türüyle gider; SQL Server boş metni ham bilgi sütununa kabul etmez.\
/// An empty value goes with its type too; SQL Server does not accept an empty text for a column of raw
/// data.
const fn empty(kind: Type) -> ColumnData<'static> {
    match kind {
        Type::Flag => ColumnData::Bit(None),
        Type::Number(0) => ColumnData::I64(None),
        Type::Number(_) => ColumnData::Numeric(None),
        Type::Date => ColumnData::Date(None),
        Type::Time => ColumnData::Time(None),
        Type::DateTime | Type::Stamp => ColumnData::DateTime2(None),
        Type::Id | Type::Bytes => ColumnData::Binary(None),
        _ => ColumnData::String(None),
    }
}

/// Saatin günün başından bu yana milisaniyesi.\
/// The milliseconds of a time since the start of the day.
fn since_midnight(clock: Clock) -> Option<i64> {
    let parts = 10_u64.checked_pow(clock.scale().into())?;
    i64::try_from(clock.increments().checked_mul(1000)? / parts).ok()
}

fn read_day(day: Day) -> Option<Date> {
    Date::new(1, 1, 1)?.add_days(i32::try_from(day.days()).ok()?)
}

fn read_clock(clock: Clock) -> Option<Time> {
    let minutes = since_midnight(clock)? / 60_000;
    Time::new(
        u8::try_from(minutes / 60).ok()?,
        u8::try_from(minutes % 60).ok()?,
    )
}

/// Bulunan değeri istenen türe çevirir; tür uymuyorsa `None`.\
/// Turns a found value into the asked type; `None` if the type does not fit.
pub fn read(found: &ColumnData<'_>, kind: Type) -> Option<Value> {
    let value = match (found, kind) {
        (ColumnData::Bit(flag), Type::Flag) => flag.map(Value::Flag),
        (ColumnData::Numeric(number), Type::Number(decimals)) => match number {
            Some(number) => Some(Value::Number(scaled(*number, decimals)?)),
            None => None,
        },
        (_, Type::Number(decimals)) => {
            let number = match found {
                ColumnData::U8(number) => number.map(i64::from),
                ColumnData::I16(number) => number.map(i64::from),
                ColumnData::I32(number) => number.map(i64::from),
                ColumnData::I64(number) => *number,
                _ => return None,
            };
            match number {
                Some(number) => Some(Value::Number(
                    number.checked_mul(10_i64.pow(decimals.into()))?,
                )),
                None => None,
            }
        }
        (ColumnData::String(text), Type::Text(_) | Type::LongText) => {
            text.as_ref().map(|text| Value::Text(text.to_string()))
        }
        (ColumnData::Date(date), Type::Date) => match date {
            Some(date) => Some(Value::Date(read_day(*date)?)),
            None => None,
        },
        (ColumnData::Time(time), Type::Time) => match time {
            Some(time) => Some(Value::Time(read_clock(*time)?)),
            None => None,
        },
        (ColumnData::DateTime2(moment), Type::DateTime) => match moment {
            Some(moment) => {
                let (date, time) = (read_day(moment.date())?, read_clock(moment.time())?);
                Some(Value::DateTime(DateTime::new(date, time)))
            }
            None => None,
        },
        (ColumnData::DateTime2(moment), Type::Stamp) => match moment {
            Some(moment) => {
                let days = i64::from(moment.date().days()) - FIRST_DAY;
                let all = days * DAY + since_midnight(moment.time())?;
                Some(Value::Stamp(Stamp(all)))
            }
            None => None,
        },
        (ColumnData::Binary(bytes), Type::Id) => match bytes {
            Some(bytes) => Some(Value::Id(Id::from_bytes(bytes.as_ref().try_into().ok()?))),
            None => None,
        },
        (ColumnData::Binary(bytes), Type::Bytes) => {
            bytes.as_ref().map(|bytes| Value::Bytes(bytes.to_vec()))
        }
        _ => return None,
    };
    Some(value.unwrap_or(Value::Empty))
}

/// Fazla basamak, yarımda sıfırdan uzağa yuvarlanır.\
/// Extra decimals are rounded, half away from zero.
fn scaled(number: Numeric, decimals: u8) -> Option<i64> {
    let (value, have) = (number.value(), number.scale());
    let all = if have <= decimals {
        value.checked_mul(10_i128.checked_pow((decimals - have).into())?)?
    } else {
        let ten = 10_i128.checked_pow((have - decimals).into())?;
        let half = if value < 0 { -ten / 2 } else { ten / 2 };
        (value + half) / ten
    };
    i64::try_from(all).ok()
}
