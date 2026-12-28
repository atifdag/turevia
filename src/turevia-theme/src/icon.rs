//! Simgeler. Her simge 24 birimlik karede tek bir çizgi yoludur; bu yüzden aynı çizim SVG'ye,
//! Android ve iPhone simgesine çevrilebilir.

macro_rules! icons {
    ($($(#[doc = $about:literal])+ $name:ident $id:literal $path:expr,)*) => {
        /// Arayüz simgesi. Adı görünüşünü değil anlamını söyler.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Icon {
            $($(#[doc = $about])+ $name,)*
        }

        impl Icon {
            /// Çizgi kalınlığı, 24 birimlik karede.
            pub const STROKE: f32 = 1.75;

            /// Bütün simgeler.
            pub const ALL: &[Self] = &[$(Self::$name,)*];

            /// Değişmeyen kısa adı.
            #[must_use]
            pub const fn id(self) -> &'static str {
                match self { $(Self::$name => $id,)* }
            }

            /// Çizgi yolu, SVG'nin `d` yazımıyla.
            #[must_use]
            pub const fn path(self) -> &'static str {
                match self { $(Self::$name => $path,)* }
            }
        }
    };
}

macro_rules! circled {
    ($inside:literal) => {
        concat!("M12 3.5a8.5 8.5 0 1 1 0 17 8.5 8.5 0 0 1 0-17z", $inside)
    };
}

macro_rules! eye {
    ($over:literal) => {
        concat!(
            "M2.8 12S6 5.8 12 5.8 21.2 12 21.2 12 18 18.2 12 18.2 2.8 12 2.8 12z",
            "M12 9.3a2.7 2.7 0 1 1 0 5.4 2.7 2.7 0 0 1 0-5.4z",
            $over
        )
    };
}

icons! {
    /// Ekleme.
    Add "add" "M12 5v14M5 12h14",
    /// Seçili, tamam.
    Check "check" "M5 12.5l4.5 4.5L19 7.5",
    /// Yukarı.
    ChevronUp "chevron-up" "M6 15l6-6 6 6",
    /// Aşağı; açılan liste.
    ChevronDown "chevron-down" "M6 9l6 6 6-6",
    /// Satırın başına doğru.
    ChevronStart "chevron-start" "M15 6l-6 6 6 6",
    /// Satırın sonuna doğru.
    ChevronEnd "chevron-end" "M9 6l6 6-6 6",
    /// Kapatma.
    Close "close" "M6 6l12 12M18 6L6 18",
    /// Kopyalama.
    Copy "copy" "M10 9h8a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-8a1 1 0 0 1-1-1v-9a1 1 0 0 1 1-1zM5.5 15H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h8a1 1 0 0 1 1 1v.5",
    /// Silme.
    Delete "delete" "M4.5 7h15M9.5 7V5a1 1 0 0 1 1-1h3a1 1 0 0 1 1 1v2M6.5 7l.8 12a1 1 0 0 0 1 1h7.4a1 1 0 0 0 1-1l.8-12M10.5 11v5M13.5 11v5",
    /// İndirme.
    Download "download" "M12 4v11M7.5 10.5L12 15l4.5-4.5M5 19.5h14",
    /// Düzenleme.
    Edit "edit" "M5 19l.9-3.9L16 5a1.6 1.6 0 0 1 2.3 0l.7.7a1.6 1.6 0 0 1 0 2.3L8.9 18.1zM14 7l3 3",
    /// Hata.
    Error "error" circled!("M9.2 9.2l5.6 5.6M14.8 9.2l-5.6 5.6"),
    /// Filtre.
    Filter "filter" "M4.5 7h15M7.5 12h9M10.5 17h3",
    /// Klasör.
    Folder "folder" "M3.5 18V6.5a1 1 0 0 1 1-1h4.3l2.2 2.5h8.5a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-15a1 1 0 0 1-1-1z",
    /// Gizleme.
    Hide "hide" eye!("M4.5 4.5l15 15"),
    /// Ana sayfa.
    Home "home" "M4 11.5l8-7 8 7M6 10v8.5a1 1 0 0 0 1 1h10a1 1 0 0 0 1-1V10M10 19.5V14h4v5.5",
    /// Bilgi.
    Info "info" circled!("M12 11.2v5M12 8h.01"),
    /// Menü.
    Menu "menu" "M4.5 7h15M4.5 12h15M4.5 17h15",
    /// Azaltma.
    Minus "minus" "M5 12h14",
    /// Koyu görünüm.
    Moon "moon" "M19.5 14.2A8 8 0 0 1 9.8 4.5a8 8 0 1 0 9.7 9.7z",
    /// Öteki işler.
    More "more" "M6 12h.01M12 12h.01M18 12h.01",
    /// Yenileme.
    Refresh "refresh" "M19.5 12a7.5 7.5 0 1 1-2.2-5.3L19.5 9M19.5 4.5V9H15",
    /// Kaydetme.
    Save "save" "M5.5 4.5h10.6l3.4 3.4v10.6a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1v-13a1 1 0 0 1 1-1zM8 4.5V9h6.5V4.5M8 19.5V14h8v5.5",
    /// Arama.
    Search "search" "M10.8 4.3a6.5 6.5 0 1 1 0 13 6.5 6.5 0 0 1 0-13zM15.5 15.5l4.5 4.5",
    /// Ayarlar.
    Settings "settings" "M4.5 8h7.9M17 8h2.5M4.5 16H7M11.6 16h7.9M14.7 5.7a2.3 2.3 0 1 1 0 4.6 2.3 2.3 0 0 1 0-4.6zM9.3 13.7a2.3 2.3 0 1 1 0 4.6 2.3 2.3 0 0 1 0-4.6z",
    /// Gösterme.
    Show "show" eye!(""),
    /// Olumlu sonuç.
    Success "success" circled!("M8.3 12.3l2.6 2.6 4.9-5.3"),
    /// Açık görünüm.
    Sun "sun" "M12 8a4 4 0 1 1 0 8 4 4 0 0 1 0-8zM12 3v1.5M12 19.5V21M3 12h1.5M19.5 12H21M5.6 5.6l1.1 1.1M17.3 17.3l1.1 1.1M5.6 18.4l1.1-1.1M17.3 6.7l1.1-1.1",
    /// Yükleme.
    Upload "upload" "M12 15V4M7.5 8.5L12 4l4.5 4.5M5 19.5h14",
    /// Kişi.
    User "user" "M12 4.5a3.8 3.8 0 1 1 0 7.6 3.8 3.8 0 0 1 0-7.6zM4.8 19.8c.6-3.4 3.5-5.2 7.2-5.2s6.6 1.8 7.2 5.2",
    /// Uyarı.
    Warning "warning" "M12 4.2l8.8 15.3H3.2zM12 10v4.3M12 17h.01",
}

impl Icon {
    /// Sağdan sola dilde döner mi?
    #[must_use]
    pub const fn turns(self) -> bool {
        matches!(self, Self::ChevronStart | Self::ChevronEnd)
    }

    /// Simgenin SVG dosyası. Rengini bulunduğu yazıdan alır.
    #[must_use]
    pub fn svg(self) -> String {
        format!(
            concat!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" "#,
                r#"stroke="currentColor" stroke-width="{}" stroke-linecap="round" "#,
                r#"stroke-linejoin="round"><path d="{}"/></svg>"#
            ),
            Self::STROKE,
            self.path()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_names_are_unique_file_names() {
        let mut names: Vec<_> = Icon::ALL.iter().map(|icon| icon.id()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Icon::ALL.len());
        let is_plain = |name: &str| name.chars().all(|c| c.is_ascii_lowercase() || c == '-');
        assert!(names.into_iter().all(is_plain));
    }
}
