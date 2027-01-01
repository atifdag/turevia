use iced::Task;
use iced::window::{self, Id, Window};

/// Pencerenin arkasındaki bulanıklığı açar; cam kullanılabiliyorsa `true` verir.\
/// Turns on the blur behind the window; gives `true` if glass can be used.
///
/// Pencere saydam açılmış olmalıdır. `false` gelirse ekran düz zeminle çizilir: Windows 11'in eski
/// sürümlerinde, Vulkan olmayan Windows'ta, Linux'ta ve kullanıcı saydamlığı kapattığında
/// böyledir.\
/// The window must have been opened transparent. If `false` comes back the screen is drawn solid:
/// this is so on older versions of Windows 11, on Windows without Vulkan, on Linux and when the user
/// has turned transparency off.
///
/// Pencere açılınca, kullanıcı pencereye dönünce ve başka pencereye geçince çağrılır: kullanıcı
/// saydamlık ayarını o arada değiştirmiş olabilir, Windows da arkada kalan pencerenin camını her
/// seferinde düz renge çevirir.\
/// It is called when the window opens, when the user returns to the window and when they go to
/// another window: the user may have changed the transparency setting meanwhile, and Windows turns
/// the glass of a window left behind into a flat color every time.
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
    use windows_sys::Win32::UI::WindowsAndMessaging::{DefWindowProcW, WM_NCACTIVATE};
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
    let hwnd = handle.hwnd.get() as _;
    // SAFETY: Pencere bu çağrı boyunca açıktır. Adres `kind` değişkenidir, boyu dört bayttır;
    // Windows değeri okur, adresi saklamaz.
    // SAFETY: The window is open during this call. The address is that of the variable `kind`, its
    // size is four bytes; Windows reads the value and does not keep the address.
    let result = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE as u32,
            (&raw const kind).cast(),
            4,
        )
    };
    let glass = allowed && result >= 0;
    if glass {
        // Başka pencereye geçilince Windows camı düz renge çevirir. Çerçeveyi etkin göstermek bunu
        // önler; klavye odağı ve pencerelerin sırası değişmez.
        // When another window is gone to, Windows turns the glass into a flat color. Showing the
        // frame as active prevents this; the keyboard focus and the order of the windows do not
        // change.
        //
        // SAFETY: Pencere bu çağrı boyunca açıktır, ileti yalnız sayı taşır. -1, çerçeveyi yeniden
        // çizdirmez.
        // SAFETY: The window is open during this call and the message carries only numbers. -1 keeps
        // the frame from being drawn again.
        unsafe {
            DefWindowProcW(hwnd, WM_NCACTIVATE, 1, -1);
        }
    }
    glass
}

/// Pencereyi yalnız Vulkan saydam çizer. DirectX 12 ve işlemci saydamlığı yok sayar; cam açık
/// kalırsa zemin griye döner. Vulkan kullanılıyorsa kitaplığı program açılırken yüklenmiştir.\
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

/// macOS'te bulanıklığı pencerenin `blur` ayarı verir; burada yalnız kullanıcının seçimi okunur.\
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
