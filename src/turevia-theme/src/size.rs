//! Ölçüler. Birimi yazı boyutu %100 iken pikseldir; Android'de dp, iPhone'da punto olur.\
//! Sizes. The unit is a pixel while the text size is 100%; it becomes dp on Android and points on
//! the iPhone.

/// Yan yana parçaların arası.\
/// The space between parts side by side.
pub const GAP: f32 = 8.0;
/// Düğme yüksekliği.\
/// Button height.
pub const BUTTON: f32 = 36.0;
/// Dokunmatik ekranda en küçük dokunma alanı.\
/// The smallest touch area on a touch screen.
pub const TOUCH: f32 = 48.0;
/// Yazı kutusunun yüksekliği.\
/// The height of a text box.
pub const FIELD: f32 = 48.0;
/// Liste ve tablo satırı.\
/// A list or table row.
pub const ROW: f32 = 44.0;
/// Simge.\
/// Icon.
pub const ICON: f32 = 20.0;
/// Düğme ve yazı kutusu köşesi.\
/// Corner of a button and a text box.
pub const CONTROL_RADIUS: f32 = 12.0;
/// Liste satırı, takvim günü ve kutudaki düğme köşesi.\
/// Corner of a list row, a calendar day and a button in a box.
pub const ITEM_RADIUS: f32 = 8.0;
/// Kart, panel ve pencere köşesi.\
/// Corner of a card, a panel and a window.
pub const PANEL_RADIUS: f32 = 16.0;
/// Onay kutusu ve ipucu köşesi.\
/// Corner of a checkbox and a tooltip.
pub const SMALL_RADIUS: f32 = 4.0;
/// Odak çerçevesinin kalınlığı.\
/// The width of the focus ring.
pub const FOCUS: f32 = 2.0;
/// Olağan yazı.\
/// Normal text.
pub const TEXT: f32 = 14.0;
/// Etiket ve açıklama yazısı.\
/// Label and description text.
pub const SMALL_TEXT: f32 = 12.0;
/// Başlık.\
/// Title.
pub const TITLE: f32 = 20.0;

/// Ölçülerin adları ve değerleri.\
/// The names and values of the sizes.
pub const ALL: [(&str, f32); 14] = [
    ("gap", GAP),
    ("button", BUTTON),
    ("touch", TOUCH),
    ("field_size", FIELD),
    ("row", ROW),
    ("icon", ICON),
    ("control_radius", CONTROL_RADIUS),
    ("item_radius", ITEM_RADIUS),
    ("panel_radius", PANEL_RADIUS),
    ("small_radius", SMALL_RADIUS),
    ("focus", FOCUS),
    ("text_size", TEXT),
    ("small_text", SMALL_TEXT),
    ("title", TITLE),
];

/// Kullanıcının seçebildiği en büyük yazı çarpanı.\
/// The largest text scale the user can choose.
pub const LARGEST_TEXT: f32 = 2.25;

/// Yazı çarpanını kullanılabilir aralığa çeker. Okunamayan ayar olağan boyut sayılır.\
/// Brings the text scale into the usable range. A setting that cannot be read counts as the normal
/// size.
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

    /// Sistemin bozuk yazı boyutu ayarı ekranı kullanılmaz yapmamalı. Çok küçük, olağan, çok büyük
    /// ve sayı olmayan çarpanlar verilir.
    /// A broken text size setting of the system must not make the screen unusable. Too small,
    /// usual, too large and not-a-number scales are given.
    #[test]
    fn a_broken_text_scale_is_ignored() {
        let scales = [0.5, 1.5, 4.0, f32::NAN].map(text_scale);
        assert_eq!(scales, [1.0, 1.5, 2.25, 1.0]);
    }
}
