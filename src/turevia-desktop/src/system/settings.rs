use iced::Task;
use iced::window::{self, Id};
use turevia_theme::Color;
use turevia_theme::size::text_scale;

/// Kullanıcının bilgisayarında seçtikleri. Koyu veya açık seçimini Iced'in `system::theme`
/// işlevi verir.\
/// What the user has chosen on the computer. Iced's `system::theme` function gives the dark or
/// light choice.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Settings {
    /// Yazı boyutu; Iced'in `scale_factor` ayarına verilir. macOS bu ayarı bildirmez.\
    /// The text size; given to Iced's `scale_factor` setting. macOS does not report this setting.
    pub text_scale: f32,
    /// Hareket azaltılmış mı?\
    /// Is motion reduced?
    pub still: bool,
    /// Sistemde seçilen vurgu rengi; [`Theme::with_accent`](turevia_theme::Theme::with_accent)
    /// işlevine verilir.\
    /// The accent color chosen in the system; it is given to
    /// [`Theme::with_accent`](turevia_theme::Theme::with_accent).
    pub accent: Option<Color>,
}

/// Ayarları okur. Pencere açılınca ve kullanıcı pencereye dönünce çağrılır.\
/// Reads the settings. It is called when the window opens and when the user returns to it.
pub fn settings(window: Id) -> Task<Settings> {
    window::run(window, |_| {
        let (scale, still) = found();
        Settings {
            text_scale: text_scale(scale),
            still,
            accent: accent(),
        }
    })
}

/// Windows vurgu rengini mavi, yeşil, kırmızı sırasıyla saklar.\
/// Windows keeps the accent color in the order blue, green, red.
#[cfg(target_os = "windows")]
fn accent() -> Option<Color> {
    use windows_sys::core::w;

    let value = number(w!("Software\\Microsoft\\Windows\\DWM"), w!("AccentColor"))?;
    let [red, green, blue, _] = value.to_le_bytes();
    Some(Color { red, green, blue })
}

/// macOS vurgu rengini sırasıyla saklar; seçilmemişse mavidir.\
/// macOS keeps the accent color as a number; it is blue if none was chosen.
#[cfg(target_os = "macos")]
fn accent() -> Option<Color> {
    let chosen = told("defaults", &["read", "-g", "AppleAccentColor"]);
    Some(Color::hex(match chosen.as_deref() {
        Some("-1") => "#8C8C8C",
        Some("0") => "#FF5257",
        Some("1") => "#F7821B",
        Some("2") => "#FFC600",
        Some("3") => "#62BA46",
        Some("5") => "#A550A7",
        Some("6") => "#F74F9E",
        _ => "#007AFF",
    }))
}

/// GNOME vurgu rengini adıyla saklar; eski sürümlerinde ve başka masaüstünde yoktur.\
/// GNOME keeps the accent color by name; its older versions and other desktops have none.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn accent() -> Option<Color> {
    let place = ["get", "org.gnome.desktop.interface", "accent-color"];
    let color = match told("gsettings", &place)?.trim_matches('\'') {
        "blue" => "#3584E4",
        "teal" => "#2190A4",
        "green" => "#3A944A",
        "yellow" => "#C88800",
        "orange" => "#ED5B00",
        "red" => "#E62D42",
        "pink" => "#D56199",
        "purple" => "#9141AC",
        "slate" => "#6F8396",
        _ => return None,
    };
    Some(Color::hex(color))
}

/// Programın yazdığı tek satır; program yoksa veya ayar bulunmazsa `None` döner.\
/// The single line written by the program; `None` if there is no such program or setting.
#[cfg(not(target_os = "windows"))]
pub(super) fn told(program: &str, words: &[&str]) -> Option<String> {
    let output = std::process::Command::new(program).args(words).output();
    let output = output.ok().filter(|output| output.status.success())?;
    let text = String::from_utf8(output.stdout).ok()?;
    Some(text.trim().to_owned())
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
fn found() -> (f32, bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };
    use windows_sys::core::w;

    let percent = number(
        w!("Software\\Microsoft\\Accessibility"),
        w!("TextScaleFactor"),
    );
    let mut moving = 1_i32;
    // SAFETY: Bu ayar tek bir `BOOL` yazar; yeri, çağrı boyunca duran `moving` değişkenidir.
    // SAFETY: This setting writes a single `BOOL`; its place is the variable `moving`, which lives
    // through the call.
    let known = unsafe {
        SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut moving).cast(), 0)
    };
    #[allow(clippy::cast_precision_loss)]
    let scale = percent.unwrap_or(100) as f32 / 100.0;
    (scale, known != 0 && moving == 0)
}

/// Windows'un kullanıcıya özel ayarlarından bir sayı. Hiç değiştirilmemiş ayar bulunmayabilir.\
/// A number from the user's own Windows settings. A setting that was never changed may not exist.
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
pub(super) fn number(
    place: windows_sys::core::PCWSTR,
    name: windows_sys::core::PCWSTR,
) -> Option<u32> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};

    let mut value = 0_u32;
    let mut length = 4_u32;
    // SAFETY: Adlar sıfırla biten sabit yazılardır; yazılacak yer `value`, boyu `length`
    // değişkenindedir. Windows adresleri saklamaz.
    // SAFETY: The names are constant texts ending in zero; the place to write is `value` and its
    // size is in the variable `length`. Windows does not keep the addresses.
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            place,
            name,
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut value).cast(),
            &raw mut length,
        )
    };
    (result == 0).then_some(value)
}

#[cfg(target_os = "macos")]
fn found() -> (f32, bool) {
    let workspace = objc2_app_kit::NSWorkspace::sharedWorkspace();
    (1.0, workspace.accessibilityDisplayShouldReduceMotion())
}

/// GNOME'un ayarları. Başka masaüstünde olağan değerler kullanılır.\
/// The settings of GNOME. On another desktop the usual values are used.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn found() -> (f32, bool) {
    let read = |name: &str| told("gsettings", &["get", "org.gnome.desktop.interface", name]);
    // X11'de yazı boyutu ekran ölçeğinin içinde gelir; ikinci kez büyütülmez.
    // On X11 the text size comes inside the screen scale; it is not enlarged a second time.
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    let scale = wayland.then(|| read("text-scaling-factor")).flatten();
    (
        scale
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(1.0),
        read("enable-animations").is_some_and(|text| text.trim() == "false"),
    )
}

#[cfg(test)]
mod tests {
    /// Sonuç kullanıcının ayarına bağlıdır; çağrıların bu sistemde çalıştığı denenir.
    /// The result depends on the user's setting; this checks that the calls work on this system.
    #[test]
    fn the_settings_can_be_read() {
        assert!(super::found().0 > 0.0);
    }
}
