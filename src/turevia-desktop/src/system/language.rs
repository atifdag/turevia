use std::sync::LazyLock;

use turevia_locale::Locale;

static FOUND: LazyLock<Locale> = LazyLock::new(|| Locale::choose(&languages()));

/// İşletim sisteminin dil listesindeki ilk hazır dil; hiçbiri hazır değilse İngilizce. Liste
/// program açılınca bir kez okunur.
#[must_use]
pub fn system_locale() -> Locale {
    *FOUND
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
fn languages() -> String {
    use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};

    let mut names = [0_u16; 512];
    let (mut count, mut length) = (0_u32, 512_u32);
    // SAFETY: Yazılacak yer `names`, uzunluğu `length` değişkenindedir; Windows bu uzunluğu
    // aşmaz ve adresleri saklamaz.
    let read = unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &raw mut count,
            names.as_mut_ptr(),
            &raw mut length,
        )
    };
    if read == 0 {
        return String::new();
    }
    // Adlar sıfırla ayrılır.
    String::from_utf16_lossy(&names[..(length as usize).min(names.len())]).replace('\0', ",")
}

#[cfg(target_os = "macos")]
fn languages() -> String {
    let names = objc2_foundation::NSLocale::preferredLanguages();
    let names: Vec<_> = names.iter().map(|name| name.to_string()).collect();
    names.join(",")
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn languages() -> String {
    ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|value| !value.is_empty())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    /// Sonuç bilgisayarın diline bağlıdır; listenin bu sistemde okunduğu denenir.
    #[test]
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    fn the_system_names_a_language() {
        let found = super::languages();
        assert!(
            found.starts_with(|letter: char| letter.is_ascii_alphabetic()),
            "{found:?}"
        );
    }
}
