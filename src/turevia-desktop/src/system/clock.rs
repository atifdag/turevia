use turevia_locale::{Date, Time};

/// Bilgisayarın bulunduğu yerin tarihi ve saati.\
/// The date and time where the computer is.
pub(crate) fn now() -> (Date, Time) {
    let (year, month, day, hour, minute) = read();
    let date = Date::new(year, month, day).expect("sistemin verdiği gün");
    (
        date,
        Time::new(hour, minute).expect("sistemin verdiği saat"),
    )
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
fn read() -> (i32, u8, u8, u8, u8) {
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;

    let mut now = SYSTEMTIME::default();
    // SAFETY: Windows yalnız `now` değişkenini doldurur ve adresini saklamaz.
    // SAFETY: Windows only fills the variable `now` and does not keep its address.
    unsafe { GetLocalTime(&raw mut now) };
    let part = |value| u8::try_from(value).unwrap_or_default();
    (
        now.wYear.into(),
        part(now.wMonth),
        part(now.wDay),
        part(now.wHour),
        part(now.wMinute),
    )
}

#[cfg(not(target_os = "windows"))]
#[allow(unsafe_code)]
fn read() -> (i32, u8, u8, u8, u8) {
    use std::ffi::{c_char, c_int, c_long};
    use std::time::{SystemTime, UNIX_EPOCH};

    /// C kitaplığının `struct tm` yapısı; Linux'ta ve macOS'ta aynı dizilir.\
    /// The `struct tm` of the C library; it is laid out the same on Linux and macOS.
    #[repr(C)]
    struct Parts {
        second: c_int,
        minute: c_int,
        hour: c_int,
        day: c_int,
        month: c_int,
        year: c_int,
        week_day: c_int,
        year_day: c_int,
        summer: c_int,
        offset: c_long,
        zone: *const c_char,
    }

    unsafe extern "C" {
        fn localtime_r(moment: *const c_long, parts: *mut Parts) -> *mut Parts;
    }

    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let moment = since.map_or(0, |since| c_long::try_from(since.as_secs()).unwrap_or(0));
    let mut parts = Parts {
        second: 0,
        minute: 0,
        hour: 0,
        day: 1,
        month: 0,
        year: 70,
        week_day: 0,
        year_day: 0,
        summer: 0,
        offset: 0,
        zone: std::ptr::null(),
    };
    // SAFETY: İki adres de çağrı boyunca duran değişkenlerindir; `Parts`, `struct tm` ile aynı
    // dizilir. Çağrı başarısızsa `parts` geçerli ilk değerinde kalır.
    // SAFETY: Both addresses belong to variables that live through the call; `Parts` is laid out
    // like `struct tm`. If the call fails, `parts` keeps its valid first value.
    unsafe { localtime_r(&raw const moment, &raw mut parts) };
    let part = |value| u8::try_from(value).unwrap_or_default();
    (
        parts.year + 1900,
        part(parts.month + 1),
        part(parts.day),
        part(parts.hour),
        part(parts.minute),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Takvim bugünü göstermeli. Sonuç güne bağlı olduğu için, sistemin saatinden sayılan günle
    /// karşılaştırılır; saat dilimi en çok bir gün oynatır.
    /// The calendar must show today. The result depends on the day, so it is compared with the day
    /// counted from the clock of the system; the time zone moves it by one day at most.
    #[test]
    fn the_system_tells_today() {
        let since = std::time::UNIX_EPOCH.elapsed().expect("1970 sonrası");
        let days = i32::try_from(since.as_secs() / 86_400).expect("gün sayısı");
        let start = Date::new(1970, 1, 1).expect("ilk gün");
        assert!((now().0.number() - start.number() - days).abs() <= 1);
    }
}
