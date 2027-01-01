use std::sync::LazyLock;

use turevia_locale::Locale;

static LANGUAGES: LazyLock<String> = LazyLock::new(languages);

/// İşletim sisteminin dil listesinden uygulamanın sunduğu ilk dil; yoksa İngilizce. Liste program
/// açılınca bir kez okunur.\
/// The first language offered by the app from the operating system's language list; otherwise
/// English. The list is read once, when the program starts.
#[must_use]
pub fn system_locale() -> Locale {
    Locale::choose(&LANGUAGES)
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
fn languages() -> String {
    use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};

    let mut names = [0_u16; 512];
    let (mut count, mut length) = (0_u32, 512_u32);
    // SAFETY: Yazılacak yer `names`, uzunluğu `length` değişkenindedir; Windows bu uzunluğu
    // aşmaz ve adresleri saklamaz.
    // SAFETY: The place to write is `names` and its length is in the variable `length`; Windows
    // does not exceed this length and does not keep the addresses.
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
    // The names are separated by zeros.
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
    /// The result depends on the computer's language; this checks that the list can be read on this
    /// system.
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
