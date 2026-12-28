//! Sayı yazımı.

/// Dilin sayı işaretleri.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberStyle {
    /// Kesri ayıran işaret.
    pub decimal: char,
    /// Binlikleri ayıran işaret.
    pub group: char,
}
