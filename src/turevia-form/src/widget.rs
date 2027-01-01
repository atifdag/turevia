//! Alanın ekranda hangi parçayla gösterileceği.\
//! Which part shows the field on the screen.

/// Seçim alanının parçası. Ötekiler türüne göre kendiliğinden seçilir.\
/// The part of a choice field. The others are chosen by their kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Widget {
    /// Tek seçimde açılan liste, çoklu seçimde onay listesi.\
    /// A list that opens for a single choice, a list of checkboxes for a multiple choice.
    #[default]
    Auto,
    /// Tek seçimde seçeneklerin hepsi görünür.\
    /// All options of a single choice are visible.
    Radios,
    /// Yazınca daralan liste.\
    /// A list that narrows while typing.
    Search,
    /// Çoklu seçimde iki liste arasında taşıma.\
    /// Moving between two lists for a multiple choice.
    Transfer,
    /// Onay kutusu yerine açma kapama.\
    /// A switch instead of a checkbox.
    Switch,
}
