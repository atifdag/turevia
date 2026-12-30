use iced::Task;
use iced::window::{self, Id, Window};

/// Pencerenin arkasındaki bulanıklığı açar; cam kullanılabiliyorsa `true` verir.
/// Turns on the blur behind the window; gives `true` if glass can be used.
///
/// Pencere saydam açılmış olmalıdır. `false` gelirse ekran opak çizilir: Windows 11'in eski
/// sürümlerinde, Vulkan olmayan Windows'ta, Linux'ta ve kullanıcı saydamlığı kapattığında böyledir.
/// The window must have been opened transparent. If `false` comes back the screen is drawn opaque:
/// this is so on older versions of Windows 11, on Windows without Vulkan, on Linux and when the user
/// has turned transparency off.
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

    if !draws_transparent() {
        return false;
    }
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
    // SAFETY: The window is open during this call. The address is that of the variable `kind`, its
    // size is four bytes; Windows reads the value and does not keep the address.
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

/// Pencereyi yalnız Vulkan saydam çizer. DirectX 12 ve işlemci saydamlığı yok sayar; cam açık kalırsa
/// zemin griye döner. Vulkan kullanılıyorsa kitaplığı program açılırken yüklenmiştir.
/// Only Vulkan draws the window transparent. DirectX 12 and the processor ignore transparency; if the
/// glass stayed on, the background would turn gray. If Vulkan is used, its library was loaded while
/// the program started.
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
fn draws_transparent() -> bool {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::core::w;

    // SAFETY: Ad sabittir ve sıfırla biter. İşlev yalnız kitaplığın yüklü olup olmadığını söyler.
    // SAFETY: The name is constant and ends with zero. The function only tells whether the library
    // is loaded.
    !unsafe { GetModuleHandleW(w!("vulkan-1.dll")) }.is_null()
}

/// macOS'te bulanıklığı pencerenin `blur` ayarı verir; burada yalnız kullanıcının seçimi okunur.
/// On macOS the window's `blur` setting gives the blur; only the user's choice is read here.
#[cfg(target_os = "macos")]
fn blur(_window: &dyn Window) -> bool {
    let workspace = objc2_app_kit::NSWorkspace::sharedWorkspace();
    !workspace.accessibilityDisplayShouldReduceTransparency()
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn blur(_window: &dyn Window) -> bool {
    false
}
