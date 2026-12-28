use iced::Task;
use iced::window::{self, Id, Window};

/// Pencerenin arkasındaki bulanıklığı açar; cam kullanılabiliyorsa `true` verir.
///
/// Pencere saydam açılmış olmalıdır. `false` gelirse ekran opak çizilir: Windows 11'in eski
/// sürümlerinde, Linux'ta ve kullanıcı saydamlığı kapattığında böyledir.
pub fn glass(window: Id) -> Task<bool> {
    window::run(window, blur)
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
fn blur(window: &dyn Window) -> bool {
    use iced::window::raw_window_handle::RawWindowHandle;
    use windows_sys::Win32::Graphics::Dwm::{
        DWMSBT_NONE, DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DwmSetWindowAttribute,
    };
    use windows_sys::core::w;

    let Ok(handle) = window.window_handle() else {
        return false;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return false;
    };
    let allowed = super::settings::number(
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
        w!("EnableTransparency"),
    ) != Some(0);
    let kind = if allowed {
        DWMSBT_TRANSIENTWINDOW
    } else {
        DWMSBT_NONE
    };
    // SAFETY: Pencere bu çağrı boyunca açıktır. Adres `kind` değişkenidir, boyu dört bayttır;
    // Windows değeri okur, adresi saklamaz.
    let result = unsafe {
        DwmSetWindowAttribute(
            handle.hwnd.get() as _,
            DWMWA_SYSTEMBACKDROP_TYPE as u32,
            (&raw const kind).cast(),
            4,
        )
    };
    allowed && result >= 0
}

/// macOS'te bulanıklığı pencerenin `blur` ayarı verir; burada yalnız kullanıcının seçimi okunur.
#[cfg(target_os = "macos")]
fn blur(_window: &dyn Window) -> bool {
    let workspace = objc2_app_kit::NSWorkspace::sharedWorkspace();
    !workspace.accessibilityDisplayShouldReduceTransparency()
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn blur(_window: &dyn Window) -> bool {
    false
}
