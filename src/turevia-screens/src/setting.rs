//! Ayar ekranının satırları.\
//! The rows of the settings screen.

/// Ayar ekranının bir bölümü; genelde uygulamanın bir modülüdür.\
/// A part of the settings screen; usually a module of the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingGroup {
    /// Başlığı.\
    /// Its title.
    pub title: String,
    /// Ayarları.\
    /// Its settings.
    pub settings: Vec<SettingLine>,
}

/// Ayar ekranının bir satırı. Değeri formda durur; satır formun alanını ve onun yanındaki yazıları
/// söyler.\
/// A row of the settings screen. Its value is in the form; the row tells the field of the form and the
/// texts next to it.
///
/// ```
/// use turevia_screens::SettingLine;
///
/// let line = SettingLine::new("invoice.due_days", "Due days").source("Default value");
/// assert_eq!(line.back, None);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingLine {
    /// Formdaki alanın adı.\
    /// The name of the field in the form.
    pub name: &'static str,
    /// Alanın başlığı.\
    /// The title of the field.
    pub label: String,
    /// Açıklaması.\
    /// Its explanation.
    pub help: Option<String>,
    /// Seçenekleri: kısa adı ve yazısı.\
    /// Its options: the short name and the text.
    pub options: Vec<(String, String)>,
    /// Değerin nereden geldiği, örneğin “Sistemin değeri”.\
    /// Where the value comes from, for example “Value of the system”.
    pub source: String,
    /// Kendi değerini bırakan düğmenin yazısı. Ayarın kendi değeri yoksa düğme de yoktur.\
    /// The text of the button that lets go of the own value. If the setting has no own value there is no
    /// button either.
    pub back: Option<String>,
    /// Kurumlara çizilmiş sınırın yazısı; sınır çizilebilir ama çizilmemişse boştur. Sınır çizilemiyorsa
    /// `None` olur ve düğmesi görünmez.\
    /// The text of the limit set for the tenants; empty if one can be set but is not. It is `None` if no
    /// limit can be set, and its button is not seen.
    pub limit: Option<String>,
    /// Sırası değişebilen satırın yukarı ve aşağı taşınıp taşınamayacağı. Sırası sabitse `None` olur ve taşıma
    /// düğmeleri görünmez.\
    /// Whether a row whose order can change can be moved up and down. It is `None` if the order is fixed, and the
    /// buttons that move it are not seen.
    pub moves: Option<(bool, bool)>,
}

impl SettingLine {
    /// Yalnız alanı ve başlığı olan satır.\
    /// A row with only a field and a title.
    pub fn new(name: &'static str, label: impl Into<String>) -> Self {
        Self {
            name,
            label: label.into(),
            help: None,
            options: Vec::new(),
            source: String::new(),
            back: None,
            limit: None,
            moves: None,
        }
    }

    /// Açıklamasını verir.\
    /// Gives its explanation.
    #[must_use]
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// Seçeneklerini verir.\
    /// Gives its options.
    #[must_use]
    pub fn options(mut self, options: Vec<(String, String)>) -> Self {
        self.options = options;
        self
    }

    /// Değerin nereden geldiğini verir.\
    /// Gives where the value comes from.
    #[must_use]
    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = source.into();
        self
    }

    /// Kendi değerini bırakan düğmeyi verir.\
    /// Gives the button that lets go of the own value.
    #[must_use]
    pub fn back(mut self, label: impl Into<String>) -> Self {
        self.back = Some(label.into());
        self
    }

    /// Kurumlara sınır çizen düğmeyi ve çizilmiş sınırın yazısını verir.\
    /// Gives the button that sets a limit for the tenants and the text of the limit that is set.
    #[must_use]
    pub fn limit(mut self, limit: impl Into<String>) -> Self {
        self.limit = Some(limit.into());
        self
    }
}
