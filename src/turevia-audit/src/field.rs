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
    /// Değeri bir kişiye mi ait? Kişinin verisi silindiyse iki değer de `None` olur.\
    /// Does its value belong to a person? Both values are `None` if the data of the person was erased.
    pub personal: bool,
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
        if self.personal {
            all.insert("personal".to_owned(), true.into());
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
        let flag = |name: &str| json.get(name).and_then(Json::as_bool) == Some(true);
        Self {
            name: text("name").unwrap_or_default(),
            secret: flag("secret"),
            personal: flag("personal"),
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

/// Kişisel değerleri alanlardan ayırır ve ayrı sütunun yazısını verir. Başına rastgele bir yazı konur;
/// değerler silindikten sonra izde kalan özetten, tek tek denenerek de bulunamazlar.\
/// Takes the personal values out of the fields and gives the text of the separate column. A random text is put
/// at its start; after the values are erased they cannot be found from the digest left in the record, not even
/// by trying them one by one.
#[cfg(feature = "database")]
pub(crate) fn split(fields: &mut [Field]) -> Option<String> {
    let mut own = Vec::new();
    for field in fields.iter_mut().filter(|field| field.personal) {
        if field.before.is_some() || field.after.is_some() {
            own.push(field.json());
            (field.before, field.after) = (None, None);
        }
    }
    let salt = [turevia_db::Id::new(), turevia_db::Id::new()].map(|id| id.to_string());
    let text = || serde_json::json!({ "salt": salt.concat(), "fields": own }).to_string();
    (!own.is_empty()).then(text)
}

/// Ayrı sütunda duran kişisel değerleri alanlarına geri koyar.\
/// Puts the personal values that stand in the separate column back into their fields.
#[cfg(feature = "database")]
pub(crate) fn join(fields: &mut [Field], text: &str) {
    let json = serde_json::from_str::<Json>(text).unwrap_or_default();
    let own = json.get("fields").and_then(Json::as_array);
    for one in own.into_iter().flatten().map(Field::read) {
        let field = fields
            .iter_mut()
            .find(|field| field.personal && field.name == one.name);
        if let Some(field) = field {
            *field = one;
        }
    }
}

pub(crate) fn read(text: &str) -> Vec<Field> {
    let all = serde_json::from_str::<Vec<Json>>(text).unwrap_or_default();
    all.iter().map(Field::read).collect()
}
