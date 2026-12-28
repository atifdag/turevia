//! Ölçüler. Birimi yazı boyutu %100 iken pikseldir; Android'de dp, iPhone'da punto olur.

/// Yan yana parçaların arası.
pub const GAP: f32 = 8.0;
/// Düğme yüksekliği.
pub const BUTTON: f32 = 36.0;
/// Dokunmatik ekranda en küçük dokunma alanı.
pub const TOUCH: f32 = 48.0;
/// Yazı kutusunun yüksekliği.
pub const FIELD: f32 = 48.0;
/// Liste ve tablo satırı.
pub const ROW: f32 = 44.0;
/// Simge.
pub const ICON: f32 = 20.0;
/// Düğme ve yazı kutusu köşesi.
pub const CONTROL_RADIUS: f32 = 8.0;
/// Kart, panel ve pencere köşesi.
pub const PANEL_RADIUS: f32 = 12.0;
/// Onay kutusu ve ipucu köşesi.
pub const SMALL_RADIUS: f32 = 4.0;
/// Odak çerçevesinin kalınlığı.
pub const FOCUS: f32 = 2.0;
/// Olağan yazı.
pub const TEXT: f32 = 14.0;
/// Etiket ve açıklama yazısı.
pub const SMALL_TEXT: f32 = 12.0;
/// Başlık.
pub const TITLE: f32 = 20.0;

/// Ölçülerin adları ve değerleri.
pub const ALL: [(&str, f32); 13] = [
    ("gap", GAP),
    ("button", BUTTON),
    ("touch", TOUCH),
    ("field", FIELD),
    ("row", ROW),
    ("icon", ICON),
    ("control_radius", CONTROL_RADIUS),
    ("panel_radius", PANEL_RADIUS),
    ("small_radius", SMALL_RADIUS),
    ("focus", FOCUS),
    ("text_size", TEXT),
    ("small_text", SMALL_TEXT),
    ("title", TITLE),
];

/// Kullanıcının seçebildiği en büyük yazı çarpanı.
pub const LARGEST_TEXT: f32 = 2.25;

/// Yazı çarpanını kullanılabilir aralığa çeker. Okunamayan ayar olağan boyut sayılır.
#[must_use]
pub fn text_scale(asked: f32) -> f32 {
    if asked.is_finite() {
        asked.clamp(1.0, LARGEST_TEXT)
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_text_scale_is_ignored() {
        let scales = [0.5, 1.5, 4.0, f32::NAN].map(text_scale);
        assert_eq!(scales, [1.0, 1.5, 2.25, 1.0]);
    }
}
