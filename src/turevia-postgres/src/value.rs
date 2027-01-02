//! Değerlerin PostgreSQL'deki ham yazımı.\
//! The raw form of values in PostgreSQL.

use std::error::Error;

use tokio_postgres::types::private::BytesMut;
use tokio_postgres::types::{FromSql, IsNull, ToSql, Type as Kind, to_sql_checked};
use turevia_db::{Bind, Id, Stamp, Type, Value};
use turevia_locale::{Date, DateTime, Time};

type Failed = Box<dyn Error + Sync + Send>;

/// 1 Ocak 2000'in gün sırası; PostgreSQL günleri ve anları ondan sayar.\
/// The order of the day 1 January 2000; PostgreSQL counts days and moments from it.
const FIRST_DAY: i32 = 730_119;
/// Aynı günün 1970'ten bu yana milisaniyesi.\
/// The same day in milliseconds since 1970.
const FIRST_MOMENT: i64 = 946_684_800_000;
const MINUTE: i64 = 60_000_000;
const DAY: i64 = 1440 * MINUTE;

/// Gönderilen değer.\
/// A value that is sent.
#[derive(Debug)]
pub struct Sent<'a>(pub &'a Bind);

fn minutes(time: Time) -> i64 {
    i64::from(time.hour()) * 60 + i64::from(time.minute())
}

impl ToSql for Sent<'_> {
    fn to_sql(&self, kind: &Kind, out: &mut BytesMut) -> Result<IsNull, Failed> {
        match &self.0.value {
            Value::Flag(flag) => out.extend_from_slice(&[(*flag).into()]),
            Value::Number(number) => match *kind {
                Kind::INT2 => out.extend_from_slice(&i16::try_from(*number)?.to_be_bytes()),
                Kind::INT4 => out.extend_from_slice(&i32::try_from(*number)?.to_be_bytes()),
                Kind::NUMERIC => {
                    let decimals = match self.0.kind {
                        Type::Number(decimals) => decimals,
                        _ => 0,
                    };
                    write_decimal(*number, decimals, out);
                }
                _ => out.extend_from_slice(&number.to_be_bytes()),
            },
            Value::Text(text) => out.extend_from_slice(text.as_bytes()),
            Value::Date(date) => {
                out.extend_from_slice(&(date.number() - FIRST_DAY).to_be_bytes());
            }
            Value::Time(time) => out.extend_from_slice(&(minutes(*time) * MINUTE).to_be_bytes()),
            Value::DateTime(moment) => {
                let days = i64::from(moment.date.number() - FIRST_DAY);
                let all = days * DAY + minutes(moment.time) * MINUTE;
                out.extend_from_slice(&all.to_be_bytes());
            }
            Value::Stamp(stamp) => {
                let all = stamp.0.saturating_sub(FIRST_MOMENT).saturating_mul(1000);
                out.extend_from_slice(&all.to_be_bytes());
            }
            Value::Id(id) => out.extend_from_slice(&id.bytes()),
            Value::Bytes(bytes) => out.extend_from_slice(bytes),
            _ => return Ok(IsNull::Yes),
        }
        Ok(IsNull::No)
    }

    fn accepts(_kind: &Kind) -> bool {
        true
    }

    to_sql_checked!();
}

/// Okunan ham değer ve PostgreSQL'deki türü.\
/// A raw value that was read and its type in PostgreSQL.
pub struct Raw<'a> {
    kind: Kind,
    bytes: &'a [u8],
}

impl<'a> FromSql<'a> for Raw<'a> {
    fn from_sql(kind: &Kind, bytes: &'a [u8]) -> Result<Self, Failed> {
        Ok(Self {
            kind: kind.clone(),
            bytes,
        })
    }

    fn accepts(_kind: &Kind) -> bool {
        true
    }
}

pub fn read(raw: &Raw<'_>, kind: Type) -> Option<Value> {
    let bytes = raw.bytes;
    let whole = || Some(i64::from_be_bytes(bytes.try_into().ok()?));
    let text = || std::str::from_utf8(bytes).ok().map(str::to_owned);
    let time = |all: i64| {
        let all = all / MINUTE;
        Time::new(u8::try_from(all / 60).ok()?, u8::try_from(all % 60).ok()?)
    };
    let day = |days: i64| {
        let number = i32::try_from(days).ok()?.checked_add(FIRST_DAY)?;
        Date::new(1, 1, 1)?.add_days(number)
    };
    Some(match kind {
        Type::Flag => Value::Flag(*bytes.first()? != 0),
        Type::Number(decimals) => Value::Number(match raw.kind {
            Kind::NUMERIC => read_decimal(bytes, decimals)?,
            _ => {
                let number = match bytes.len() {
                    2 => i16::from_be_bytes(bytes.try_into().ok()?).into(),
                    4 => i32::from_be_bytes(bytes.try_into().ok()?).into(),
                    _ => whole()?,
                };
                number.checked_mul(10_i64.pow(decimals.into()))?
            }
        }),
        Type::Text(_) | Type::LongText => Value::Text(text()?),
        Type::Date => Value::Date(day(i32::from_be_bytes(bytes.try_into().ok()?).into())?),
        Type::Time => Value::Time(time(whole()?)?),
        Type::DateTime => {
            let all = whole()?;
            let date = day(all.div_euclid(DAY))?;
            Value::DateTime(DateTime::new(date, time(all.rem_euclid(DAY))?))
        }
        Type::Stamp => Value::Stamp(Stamp(whole()?.div_euclid(1000) + FIRST_MOMENT)),
        Type::Id => Value::Id(Id::from_bytes(bytes.try_into().ok()?)),
        Type::Bytes => Value::Bytes(bytes.to_vec()),
        _ => return None,
    })
}

/// Kesirli sayı dörder haneli parçalarla yazılır: parça sayısı, ilk parçanın yeri, eksi işareti ve
/// basamak sayısı başta durur.\
/// A number with decimals is written in parts of four digits: the number of parts, the place of the
/// first part, the minus sign and the number of decimals come first.
fn write_decimal(number: i64, decimals: u8, out: &mut BytesMut) {
    let after = decimals.div_ceil(4);
    let mut rest = u128::from(number.unsigned_abs()) * 10_u128.pow((after * 4 - decimals).into());
    let mut parts = Vec::new();
    while rest > 0 {
        parts.push((rest % 10_000) as i16);
        rest /= 10_000;
    }
    let count = parts.len() as i16;
    let sign: u16 = if number < 0 { 0x4000 } else { 0 };
    out.extend_from_slice(&count.to_be_bytes());
    out.extend_from_slice(&(count - 1 - i16::from(after)).to_be_bytes());
    out.extend_from_slice(&sign.to_be_bytes());
    out.extend_from_slice(&u16::from(decimals).to_be_bytes());
    for part in parts.iter().rev() {
        out.extend_from_slice(&part.to_be_bytes());
    }
}

/// Fazla basamak, yarımda sıfırdan uzağa yuvarlanır; sığmayan sayı okunmaz.\
/// Extra decimals are rounded, half away from zero; a number that does not fit is not read.
fn read_decimal(bytes: &[u8], decimals: u8) -> Option<i64> {
    let mut parts = bytes.as_chunks().0.iter().copied().map(i16::from_be_bytes);
    let (count, first) = (parts.next()?, parts.next()?);
    let sign = parts.next()?.cast_unsigned();
    let _ = parts.next()?;
    if !matches!(sign, 0 | 0x4000) {
        return None;
    }
    let mut all: i128 = 0;
    for part in parts.take(usize::try_from(count).ok()?) {
        all = all.checked_mul(10_000)?.checked_add(part.into())?;
    }
    let power = (i32::from(first) - i32::from(count) + 1) * 4 + i32::from(decimals);
    let ten = 10_i128.checked_pow(power.unsigned_abs());
    let all = match (power >= 0, ten) {
        (true, Some(ten)) => all.checked_mul(ten)?,
        (false, Some(ten)) => (all + ten / 2) / ten,
        (true, None) if all != 0 => return None,
        (_, None) => 0,
    };
    i64::try_from(if sign == 0 { all } else { -all }).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neden: kesirli sayının ham yazımı burada elle yapılır; bir hane kayarsa tutar yanlış okunur.
    /// Nasıl: sınırdaki ve eksi sayılar her basamak sayısıyla yazılıp geri okunur, az basamakla
    /// okunanın yuvarlandığına bakılır.\
    /// Why: the raw form of a number with decimals is made by hand here; if a digit shifts, an amount
    /// is read wrong. How: numbers at the limits and negative ones are written with every number of
    /// decimals and read back, and one read with fewer decimals must be rounded.
    #[test]
    fn amounts_keep_every_digit() {
        for decimals in 0..=9 {
            for number in [
                0,
                1,
                -1,
                1250,
                9_999,
                10_000,
                -123_456_789,
                i64::MAX,
                i64::MIN,
            ] {
                let mut out = BytesMut::new();
                write_decimal(number, decimals, &mut out);
                assert_eq!(
                    read_decimal(&out, decimals),
                    Some(number),
                    "{number} {decimals}"
                );
            }
        }
        let mut out = BytesMut::new();
        write_decimal(-12_345, 3, &mut out);
        assert_eq!(read_decimal(&out, 2), Some(-1_235));
        assert_eq!(read_decimal(&out, 0), Some(-12));
    }
}
