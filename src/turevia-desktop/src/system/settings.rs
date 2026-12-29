use iced::Task;
use iced::window::{self, Id};
use turevia_theme::size::text_scale;

/// Kullanıcının bilgisayarında seçtikleri. Koyu veya açık seçimini Iced'in `system::theme`
/// işlevi verir.
/// What the user has chosen on the computer. Iced's `system::theme` function gives the dark or
/// light choice.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Settings {
    /// Yazı boyutu; Iced'in `scale_factor` ayarına verilir. macOS bu ayarı bildirmez.
    /// The text size; given to Iced's `scale_factor` setting. macOS does not report this setting.
    pub text_scale: f32,
    /// Hareket azaltılmış mı?
    /// Is motion reduced?
    pub still: bool,
}

/// Ayarları okur. Pencere açılınca ve kullanıcı pencereye dönünce çağrılır.
/// Reads the settings. It is called when the window opens and when the user returns to it.
pub fn settings(window: Id) -> Task<Settings> {
    window::run(window, |_| {
        let (scale, still) = found();
        Settings {
            text_scale: text_scale(scale),
            still,
        }
    })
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

/// Windows'un kullanıcıya özel ayarlarından bir sayı. Hiç değiştirilmemiş ayar bulunmayabilir.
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

/// GNOME'un ayarları. Başka masaüstünde olağan değerler kullanılır.
/// The settings of GNOME. On another desktop the usual values are used.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn found() -> (f32, bool) {
    let read = |name: &str| {
        let output = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", name])
            .output()
            .ok()?;
        String::from_utf8(output.stdout).ok()
    };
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
