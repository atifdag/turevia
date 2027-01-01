use std::cell::Cell;

use iced::advanced::renderer::Headless;
use iced::{Color, Shadow, Vector};

thread_local! {
    static SHADES: Cell<bool> = const { Cell::new(true) };
}

/// Çizilecek ekranda gölge olup olmayacağını belirler. İşlemciyle çizimde Iced yalnız değişen yeri
/// yeniler ama gölgeyi o yerle sınırlamaz; gölge her yenilemede üst üste biner ve ekran kararır.\
/// Decides whether the screen about to be drawn has shadows. When the processor draws, Iced renews
/// only the place that changed but does not keep the shadow within it; the shadow piles up at every
/// renewal and the screen gets darker.
pub(crate) fn shade_for(renderer: &iced::Renderer) {
    SHADES.set(renderer.name() != "tiny-skia");
}

/// Siyah gölge. Çizim sırasında çağrılır; işlemciyle çizimde boştur.\
/// A black shadow. It is called while drawing and is empty when the processor draws.
pub(crate) fn shade(alpha: f32, offset: Vector, blur_radius: f32) -> Shadow {
    if !SHADES.get() {
        return Shadow::default();
    }
    Shadow {
        color: Color::BLACK.scale_alpha(alpha),
        offset,
        blur_radius,
    }
}
