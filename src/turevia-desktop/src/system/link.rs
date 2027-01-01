//! Ekranın ağacını işletim sistemine veren bağ. Pencerenin iş parçacığında durur.\
//! The link that gives the tree of the screen to the operating system. It lives on the window's
//! thread.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Weak};

use accesskit::{ActionHandler, ActionRequest, ActivationHandler, TreeUpdate};
use iced::window::Window;

#[cfg(target_os = "macos")]
use accesskit_macos::SubclassingAdapter as Adapter;
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
use accesskit_unix::Adapter;
#[cfg(target_os = "windows")]
use accesskit_windows::SubclassingAdapter as Adapter;

use crate::screen::Shared;

thread_local! {
    static LINKS: RefCell<HashMap<usize, Adapter>> = RefCell::default();
}

/// Sistemin çağırdığı işler; başka bir iş parçacığından gelebilir.\
/// The work the system calls for; it may come from another thread.
struct Calls(Weak<Shared>);

impl ActivationHandler for Calls {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        // Ağaç bir sonraki çizimde verilir.
        // The tree is given in the next drawing.
        if let Some(shared) = self.0.upgrade() {
            shared.listen(true);
        }
        None
    }
}

impl ActionHandler for Calls {
    fn do_action(&mut self, request: ActionRequest) {
        if let Some(shared) = self.0.upgrade() {
            shared.ask(request);
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
impl accesskit::DeactivationHandler for Calls {
    fn deactivate_accessibility(&mut self) {
        if let Some(shared) = self.0.upgrade() {
            shared.listen(false);
        }
    }
}

/// Pencereyi bağlar. Bağlanamayan pencere ekran okuyucusuz çalışır.\
/// Connects the window. A window that cannot be connected works without a screen reader.
pub(crate) fn open(key: usize, window: &dyn Window, shared: &Arc<Shared>) {
    // Aynı pencere iki kez bağlanamaz.
    // The same window cannot be connected twice.
    if LINKS.with_borrow(|links| links.contains_key(&key)) {
        return;
    }
    if let Some(adapter) = adapter(window, || Calls(Arc::downgrade(shared))) {
        LINKS.with_borrow_mut(|links| links.insert(key, adapter));
    }
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
fn adapter(window: &dyn Window, calls: impl Fn() -> Calls) -> Option<Adapter> {
    use iced::window::raw_window_handle::RawWindowHandle;
    use windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible;

    let RawWindowHandle::Win32(handle) = window.window_handle().ok()?.as_raw() else {
        return None;
    };
    let place = handle.hwnd.get() as *mut std::ffi::c_void;
    // SAFETY: Pencere bu çağrı boyunca açıktır; yalnız görünüp görünmediği okunur.
    // SAFETY: The window is open during this call; only whether it is visible is read.
    if unsafe { IsWindowVisible(place) } != 0 {
        // Görünen pencereyi bağlamak programı durdurur.
        // Connecting a visible window would stop the program.
        return None;
    }
    Some(Adapter::new(
        accesskit_windows::HWND(place),
        calls(),
        calls(),
    ))
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn adapter(window: &dyn Window, calls: impl Fn() -> Calls) -> Option<Adapter> {
    use iced::window::raw_window_handle::RawWindowHandle;

    objc2_foundation::MainThreadMarker::new()?;
    let RawWindowHandle::AppKit(handle) = window.window_handle().ok()?.as_raw() else {
        return None;
    };
    // SAFETY: Adres, bu çağrı boyunca açık olan pencerenin görünümüdür; ana iş parçacığındayız.
    // SAFETY: The address is the view of a window that is open during this call; we are on the main
    // thread.
    Some(unsafe { Adapter::new(handle.ns_view.as_ptr(), calls(), calls()) })
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn adapter(_window: &dyn Window, calls: impl Fn() -> Calls) -> Option<Adapter> {
    Some(Adapter::new(calls(), calls(), calls()))
}

/// Ekranın yeni ağacını verir.\
/// Gives the new tree of the screen.
pub(crate) fn publish(key: usize, screen: TreeUpdate) {
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        let events =
            LINKS.with_borrow_mut(|links| links.get_mut(&key)?.update_if_active(|| screen));
        // Sistem bu çağrının içinden bağa yeniden gelebilir; bağ bu sırada boştadır.
        // The system may come back to the link from inside this call; the link is not borrowed at
        // that moment.
        if let Some(events) = events {
            events.raise();
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    LINKS.with_borrow_mut(|links| {
        if let Some(adapter) = links.get_mut(&key) {
            adapter.update_if_active(|| screen);
        }
    });
}

/// Pencerenin öne gelip gittiğini bildirir. Windows bunu kendisi izler.\
/// Reports that the window came to the front or left it. Windows follows this itself.
#[cfg_attr(target_os = "windows", allow(unused_variables))]
pub(crate) fn focus(key: usize, focused: bool) {
    #[cfg(target_os = "macos")]
    {
        let events =
            LINKS.with_borrow_mut(|links| links.get_mut(&key)?.update_view_focus_state(focused));
        if let Some(events) = events {
            events.raise();
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    LINKS.with_borrow_mut(|links| {
        if let Some(adapter) = links.get_mut(&key) {
            adapter.update_window_focus_state(focused);
        }
    });
}

/// Bağı bırakır.\
/// Drops the link.
pub(crate) fn close(key: usize) {
    // Program kapanırken bağlar daha önce silinmiş olabilir.
    // The links may already have been destroyed while the program is closing.
    let _ = LINKS.try_with(|links| {
        let adapter = links
            .try_borrow_mut()
            .ok()
            .and_then(|mut links| links.remove(&key));
        drop(adapter);
    });
}
