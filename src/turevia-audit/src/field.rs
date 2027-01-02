use serde_json::Value as Json;

/// Değişen bir alan.\
/// A field that changed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Field {
    /// Sütunun adı.\
    /// The name of the column.
    pub name: String,
    /// Değeri gizli olduğu için yalnız değiştiği mi yazıldı?\
    /// Was only the fact that it changed written, because its value is secret?
    pub secret: bool,
    /// Eski değer; yoksa veya gizliyse `None`.\
    /// The old value; `None` if there is none or it is secret.
    pub before: Option<String>,
    /// Yeni değer; yoksa veya gizliyse `None`.\
    /// The new value; `None` if there is none or it is secret.
    pub after: Option<String>,
}

impl Field {
    #[cfg(feature = "database")]
    fn json(&self) -> Json {
        let mut all = serde_json::Map::new();
        all.insert("name".to_owned(), self.name.clone().into());
        if self.secret {
            all.insert("secret".to_owned(), true.into());
        }
        for (name, value) in [("before", &self.before), ("after", &self.after)] {
            if let Some(value) = value {
                all.insert(name.to_owned(), value.clone().into());
            }
        }
        Json::Object(all)
    }

    fn read(json: &Json) -> Self {
        let text = |name: &str| json.get(name).and_then(Json::as_str).map(str::to_owned);
        Self {
            name: text("name").unwrap_or_default(),
            secret: json.get("secret").and_then(Json::as_bool) == Some(true),
            before: text("before"),
            after: text("after"),
        }
    }
}

/// Alanların izde ve ekrana giden yanıtta durduğu yazı.\
/// The text the fields are kept as, in the record and in the answer that goes to the screen.
#[cfg(feature = "database")]
pub(crate) fn write(fields: &[Field]) -> String {
    Json::Array(fields.iter().map(Field::json).collect()).to_string()
}

pub(crate) fn read(text: &str) -> Vec<Field> {
    let all = serde_json::from_str::<Vec<Json>>(text).unwrap_or_default();
    all.iter().map(Field::read).collect()
}
