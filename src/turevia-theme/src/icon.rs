//! Simgeler. Her simge 24 birimlik karede tek bir çizgi yoludur; bu yüzden aynı çizim SVG'ye,
//! Android ve iPhone simgesine çevrilebilir.\
//! Icons. Each icon is a single stroke path on a 24-unit square, so the same drawing can be turned
//! into SVG and into Android and iPhone icons.

macro_rules! icons {
    ($($(#[doc = $about:literal])+ $name:ident $id:literal $path:expr,)*) => {
        /// Arayüz simgesi. Adı görünüşünü değil anlamını söyler.\
        /// Interface icon. Its name tells its meaning, not its appearance.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Icon {
            $($(#[doc = $about])+ $name,)*
        }

        impl Icon {
            /// Çizgi kalınlığı, 24 birimlik karede.\
            /// Stroke width, on a 24-unit square.
            pub const STROKE: f32 = 1.75;

            /// Bütün simgeler.\
            /// All icons.
            pub const ALL: &[Self] = &[$(Self::$name,)*];

            /// Değişmeyen kısa adı.\
            /// Its short name, which never changes.
            #[must_use]
            pub const fn id(self) -> &'static str {
                match self { $(Self::$name => $id,)* }
            }

            /// Çizgi yolu, SVG'nin `d` yazımıyla.\
            /// The stroke path, written like the `d` of SVG.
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

macro_rules! lock {
    ($shackle:literal) => {
        concat!(
            "M6 10.5h12a1 1 0 0 1 1 1v7a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1v-7a1 1 0 0 1 1-1z",
            "M12 14v2.5",
            $shackle
        )
    };
}

icons! {
    /// Ekleme.\
    /// Adding.
    Add "add" "M12 5v14M5 12h14",
    /// Arşiv.\
    /// The archive.
    Archive "archive" "M4 5h16v4H4zM5.5 9v9.5a1 1 0 0 0 1 1h11a1 1 0 0 0 1-1V9M10 13h4",
    /// Küçükten büyüğe sıralı.\
    /// Sorted ascending.
    ArrowUp "arrow-up" "M12 19V5M6.5 10.5L12 5l5.5 5.5",
    /// Büyükten küçüğe sıralı.\
    /// Sorted descending.
    ArrowDown "arrow-down" "M12 5v14M6.5 13.5L12 19l5.5-5.5",
    /// Eklenen dosya.\
    /// An attached file.
    Attach "attach" "M19 11.5l-7.3 7.3a4.6 4.6 0 0 1-6.5-6.5l7.6-7.6a3.1 3.1 0 0 1 4.4 4.4l-7.5 7.5a1.6 1.6 0 0 1-2.2-2.2l6.7-6.8",
    /// Kurum.\
    /// Organization.
    Building "building" "M5.5 20V5.5a1 1 0 0 1 1-1h7a1 1 0 0 1 1 1V20M14.5 10h3a1 1 0 0 1 1 1v9M3.5 20h17M8.5 8.5h3M8.5 12h3M8.5 15.5h3",
    /// Takvim.\
    /// Calendar.
    Calendar "calendar" "M5.5 6h13a1 1 0 0 1 1 1v11.5a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1zM4.5 10.5h15M8.5 3.8V8M15.5 3.8V8",
    /// Banka veya kredi kartı.\
    /// A bank or credit card.
    Card "card" "M4.5 5.5h15a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1h-15a1 1 0 0 1-1-1v-11a1 1 0 0 1 1-1zM3.5 9.8h17M7 14.5h3.5",
    /// Grafik.\
    /// Chart.
    Chart "chart" "M4.5 19.5h15M7.5 16v-5M12 16V5M16.5 16V8.5",
    /// Seçili, tamam.\
    /// Selected, done.
    Check "check" "M5 12.5l4.5 4.5L19 7.5",
    /// Yukarı.\
    /// Up.
    ChevronUp "chevron-up" "M6 15l6-6 6 6",
    /// Aşağı; açılan liste.\
    /// Down; a list that opens.
    ChevronDown "chevron-down" "M6 9l6 6 6-6",
    /// Satırın başına doğru.\
    /// Towards the start of the line.
    ChevronStart "chevron-start" "M15 6l-6 6 6 6",
    /// Satırın sonuna doğru.\
    /// Towards the end of the line.
    ChevronEnd "chevron-end" "M9 6l6 6-6 6",
    /// Yorum, konuşma.\
    /// A comment, talking.
    Comment "comment" "M5 4.5h14A1.5 1.5 0 0 1 20.5 6v9a1.5 1.5 0 0 1-1.5 1.5h-7l-4.5 4v-4H5A1.5 1.5 0 0 1 3.5 15V6A1.5 1.5 0 0 1 5 4.5z",
    /// Saat.\
    /// Time.
    Clock "clock" circled!("M12 7.5V12l3 2"),
    /// Kapatma.\
    /// Closing.
    Close "close" "M6 6l12 12M18 6L6 18",
    /// Tablonun sütunları.\
    /// The columns of a table.
    Columns "columns" "M5.5 5h13a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM9.5 5v14M14.5 5v14",
    /// Bilgisayar, sistemin seçimi.\
    /// Computer, the system's choice.
    Computer "computer" "M5 5h14a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM12 16v3.5M8.5 19.5h7",
    /// Adres defteri, rehber.\
    /// An address book.
    Contacts "contacts" "M7.5 4h10a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1h-10a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM5 8h3M5 12h3M5 16h3M13 7.8a2 2 0 1 1 0 4 2 2 0 0 1 0-4zM9.8 16.4c.3-1.7 1.5-2.5 3.2-2.5s2.9.8 3.2 2.5",
    /// Kopyalama.\
    /// Copying.
    Copy "copy" "M10 9h8a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-8a1 1 0 0 1-1-1v-9a1 1 0 0 1 1-1zM5.5 15H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h8a1 1 0 0 1 1 1v.5",
    /// Silme.\
    /// Deleting.
    Delete "delete" "M4.5 7h15M9.5 7V5a1 1 0 0 1 1-1h3a1 1 0 0 1 1 1v2M6.5 7l.8 12a1 1 0 0 0 1 1h7.4a1 1 0 0 0 1-1l.8-12M10.5 11v5M13.5 11v5",
    /// İndirme.\
    /// Downloading.
    Download "download" "M12 4v11M7.5 10.5L12 15l4.5-4.5M5 19.5h14",
    /// Düzenleme.\
    /// Editing.
    Edit "edit" "M5 19l.9-3.9L16 5a1.6 1.6 0 0 1 2.3 0l.7.7a1.6 1.6 0 0 1 0 2.3L8.9 18.1zM14 7l3 3",
    /// Hata.\
    /// Error.
    Error "error" circled!("M9.2 9.2l5.6 5.6M14.8 9.2l-5.6 5.6"),
    /// Dosya.\
    /// File.
    File "file" "M7 3.5h6.5L18 8v11.5a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1v-15a1 1 0 0 1 1-1zM13.5 3.5V8H18",
    /// Filtre.\
    /// Filter.
    Filter "filter" "M4.5 7h15M7.5 12h9M10.5 17h3",
    /// İlk sayfa.\
    /// First page.
    First "first" "M17 6l-6 6 6 6M7 6v12",
    /// Klasör.\
    /// Folder.
    Folder "folder" "M3.5 18V6.5a1 1 0 0 1 1-1h4.3l2.2 2.5h8.5a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-15a1 1 0 0 1-1-1z",
    /// İletme.\
    /// Forwarding.
    Forward "forward" "M14 6l5.5 5.5L14 17M19.5 11.5H11a6.5 6.5 0 0 0-6.5 6.5",
    /// Tutup taşıma.\
    /// Holding and moving.
    Grip "grip" "M9.5 6h.01M14.5 6h.01M9.5 12h.01M14.5 12h.01M9.5 18h.01M14.5 18h.01",
    /// Gizleme.\
    /// Hiding.
    Hide "hide" eye!("M4.5 4.5l15 15"),
    /// Ana sayfa.\
    /// Home page.
    Home "home" "M4 11.5l8-7 8 7M6 10v8.5a1 1 0 0 0 1 1h10a1 1 0 0 0 1-1V10M10 19.5V14h4v5.5",
    /// Bilgi.\
    /// Information.
    Info "info" circled!("M12 11.2v5M12 8h.01"),
    /// Dil.\
    /// Language.
    Language "language" circled!("M3.5 12h17M12 3.5c2.3 2.4 3.4 5.2 3.4 8.5s-1.1 6.1-3.4 8.5c-2.3-2.4-3.4-5.2-3.4-8.5s1.1-6.1 3.4-8.5z"),
    /// Son sayfa.\
    /// Last page.
    Last "last" "M7 6l6 6-6 6M17 6v12",
    /// Bağlantı.\
    /// A link.
    Link "link" "M10 14a4 4 0 0 0 5.7 0l3-3A4 4 0 0 0 13 5.3l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3A4 4 0 0 0 11 18.7l1-1",
    /// Kilitli, değiştirilemez.\
    /// Locked, it cannot be changed.
    Lock "lock" lock!("M8 10.5V8a4 4 0 0 1 8 0v2.5"),
    /// E-posta.\
    /// Email.
    Mail "mail" "M4.5 6h15a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1h-15a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1zM4 7l8 6 8-6",
    /// Pencereyi büyütme.\
    /// Growing the window.
    Maximize "maximize" "M6.5 5.5h11a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1h-11a1 1 0 0 1-1-1v-11a1 1 0 0 1 1-1z",
    /// Menü.\
    /// Menu.
    Menu "menu" "M4.5 7h15M4.5 12h15M4.5 17h15",
    /// Azaltma.\
    /// Decreasing.
    Minus "minus" "M5 12h14",
    /// Para, ödeme.\
    /// Money, a payment.
    Money "money" "M4.5 6.5h15a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-15a1 1 0 0 1-1-1v-9a1 1 0 0 1 1-1zM12 9.5a2.5 2.5 0 1 1 0 5 2.5 2.5 0 0 1 0-5zM6.5 12h.01M17.5 12h.01",
    /// Koyu görünüm.\
    /// Dark look.
    Moon "moon" "M19.5 14.2A8 8 0 0 1 9.8 4.5a8 8 0 1 0 9.7 9.7z",
    /// Öteki işler.\
    /// Other actions.
    More "more" "M6 12h.01M12 12h.01M18 12h.01",
    /// Not.\
    /// A note.
    Note "note" "M5.5 4.5h13a1 1 0 0 1 1 1V14l-5.5 5.5H5.5a1 1 0 0 1-1-1v-13a1 1 0 0 1 1-1zM19.5 14H14v5.5M8 9h8M8 12.5h4",
    /// Renk seçme.\
    /// Choosing a color.
    Palette "palette" "M12 4a8 8 0 1 0 0 16c1.2 0 1.8-.8 1.8-1.6 0-1.4-1-1.5-1-2.6 0-.9.7-1.5 1.6-1.5h2.2A3.4 3.4 0 0 0 20 10.9C20 7 16.4 4 12 4zM8 12.3h.01M9.4 8.4h.01M14 7.8h.01",
    /// Alttaki panel.\
    /// The pane at the bottom.
    PanelBottom "panel-bottom" "M5.5 5h13a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM4.5 14.5h15M8 16.8h8",
    /// Satırın sonundaki panel.\
    /// The pane at the end of the line.
    PanelEnd "panel-end" "M5.5 5h13a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM14.5 5v14M17 8.5v3",
    /// Satırın başındaki panel.\
    /// The pane at the start of the line.
    PanelStart "panel-start" "M5.5 5h13a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM9.5 5v14M7 8.5v3",
    /// Durdur.\
    /// Pause.
    Pause "pause" "M8.5 5v14M15.5 5v14",
    /// Akıllı telefon.\
    /// A smartphone.
    Phone "phone" "M8.5 3.5h7a1.5 1.5 0 0 1 1.5 1.5v14a1.5 1.5 0 0 1-1.5 1.5h-7A1.5 1.5 0 0 1 7 19V5a1.5 1.5 0 0 1 1.5-1.5zM11 17.5h2",
    /// Üstte sabitleme.\
    /// Pinning to the top.
    Pin "pin" "M9 4h6l-.8 6 3.3 3.5h-11L9.8 10zM12 13.5V20",
    /// Oynat.\
    /// Play.
    Play "play" "M7.5 4.8v14.4L19 12z",
    /// Yenileme.\
    /// Refreshing.
    Refresh "refresh" "M19.5 12a7.5 7.5 0 1 1-2.2-5.3L19.5 9M19.5 4.5V9H15",
    /// Yanıtlama.\
    /// Replying.
    Reply "reply" "M10 6l-5.5 5.5L10 17M4.5 11.5H13a6.5 6.5 0 0 1 6.5 6.5",
    /// Lokanta, yemek.\
    /// A restaurant, food.
    Restaurant "restaurant" "M7.5 4v16M5 4v4.5a2.5 2.5 0 0 0 5 0V4M16.5 20v-6.5H14V9c0-2.8 1-4.4 2.5-5z",
    /// Büyüyen pencereyi eski boyuna döndürme.\
    /// Taking a window that has grown back to its old size.
    Restore "restore" "M6 8.5h8.5a1 1 0 0 1 1 1V18a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V9.5a1 1 0 0 1 1-1zM8.5 8.5V6a1 1 0 0 1 1-1H18a1 1 0 0 1 1 1v8.5a1 1 0 0 1-1 1h-2.5",
    /// Kaydetme.\
    /// Saving.
    Save "save" "M5.5 4.5h10.6l3.4 3.4v10.6a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1v-13a1 1 0 0 1 1-1zM8 4.5V9h6.5V4.5M8 19.5V14h8v5.5",
    /// Arama.\
    /// Searching.
    Search "search" "M10.8 4.3a6.5 6.5 0 1 1 0 13 6.5 6.5 0 0 1 0-13zM15.5 15.5l4.5 4.5",
    /// Gönderme.\
    /// Sending.
    Send "send" "M4.5 12L20 4.5 15.5 20l-4-6.5zM20 4.5l-8.5 9",
    /// Ayarlar.\
    /// Settings.
    Settings "settings" "M4.5 8h7.9M17 8h2.5M4.5 16H7M11.6 16h7.9M14.7 5.7a2.3 2.3 0 1 1 0 4.6 2.3 2.3 0 0 1 0-4.6zM9.3 13.7a2.3 2.3 0 1 1 0 4.6 2.3 2.3 0 0 1 0-4.6z",
    /// Kalkan: yönetim, güvenlik ve yetki.\
    /// A shield: administration, security and permission.
    Shield "shield" "M12 3.8l7 2.6v5.1c0 4.3-2.9 7.3-7 8.9-4.1-1.6-7-4.6-7-8.9V6.4zM9 12l2.2 2.2 3.9-4.2",
    /// Gösterme.\
    /// Showing.
    Show "show" eye!(""),
    /// Olumlu sonuç.\
    /// Successful result.
    Success "success" circled!("M8.3 12.3l2.6 2.6 4.9-5.3"),
    /// Oturumdan çıkma.\
    /// Signing out.
    SignOut "sign-out" "M10 4.5H6a1 1 0 0 0-1 1v13a1 1 0 0 0 1 1h4M9.5 12H19.5M15.5 8l4 4-4 4",
    /// Sıralama.\
    /// Sorting.
    Sort "sort" "M8 19V5M4.5 8.5L8 5l3.5 3.5M16 5v14M12.5 15.5L16 19l3.5-3.5",
    /// Yıldız.\
    /// A star.
    Star "star" "M12 4l2.5 5.2 5.6.8-4 4 .9 5.6-5-2.7-5 2.7.9-5.6-4-4 5.6-.8z",
    /// Açık görünüm.\
    /// Light look.
    Sun "sun" "M12 8a4 4 0 1 1 0 8 4 4 0 0 1 0-8zM12 3v1.5M12 19.5V21M3 12h1.5M19.5 12H21M5.6 5.6l1.1 1.1M17.3 17.3l1.1 1.1M5.6 18.4l1.1-1.1M17.3 6.7l1.1-1.1",
    /// Tablo.\
    /// Table.
    Table "table" "M5.5 5h13a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM4.5 9.5h15M4.5 14.3h15M9.5 9.5V19",
    /// Geri alma.\
    /// Undoing.
    Undo "undo" "M8.5 5L4.5 9l4 4M4.5 9h9.3a5 5 0 0 1 0 10H9",
    /// Kilidi açık, değiştirilebilir.\
    /// Unlocked, it can be changed.
    Unlock "unlock" lock!("M8 10.5V8a4 4 0 0 1 7.7-1.5"),
    /// Yükleme.\
    /// Uploading.
    Upload "upload" "M12 15V4M7.5 8.5L12 4l4.5 4.5M5 19.5h14",
    /// Kişi.\
    /// Person.
    User "user" "M12 4.5a3.8 3.8 0 1 1 0 7.6 3.8 3.8 0 0 1 0-7.6zM4.8 19.8c.6-3.4 3.5-5.2 7.2-5.2s6.6 1.8 7.2 5.2",
    /// Kişiler, ekip.\
    /// People, a team.
    Users "users" "M9 5.5a3.3 3.3 0 1 1 0 6.6 3.3 3.3 0 0 1 0-6.6zM2.8 19c.5-3 2.9-4.6 6.2-4.6s5.7 1.6 6.2 4.6M15.8 5.8a3.3 3.3 0 0 1 0 6M17.6 14.8c2 .6 3.3 2 3.6 4.2",
    /// Uyarı.\
    /// Warning.
    Warning "warning" "M12 4.2l8.8 15.3H3.2zM12 10v4.3M12 17h.01",
}

impl Icon {
    /// Sağdan sola dilde döner mi?\
    /// Does it turn in a right-to-left language?
    #[must_use]
    pub const fn turns(self) -> bool {
        matches!(
            self,
            Self::ChevronStart
                | Self::ChevronEnd
                | Self::First
                | Self::Forward
                | Self::Last
                | Self::PanelEnd
                | Self::PanelStart
                | Self::Reply
                | Self::Send
                | Self::SignOut
                | Self::Undo
        )
    }

    /// Simgenin SVG dosyası. Rengini bulunduğu yazıdan alır.\
    /// The SVG file of the icon. It takes its color from the text around it.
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

    /// Simge adı Android ve iPhone'da dosya adı olur; aynı ad ötekini ezer. Bütün adların tekliği
    /// ve yalnız küçük harf ile tire içerdiği denetlenir.
    /// The name of an icon becomes a file name on Android and iPhone; the same name overwrites the
    /// other. All names are checked to be unique and to have only lowercase letters and hyphens.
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
