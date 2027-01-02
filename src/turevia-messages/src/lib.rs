//! Hata iletilerini ve ortak düğme başlıklarını kullanıcının dilinde gösterin.\
//! Show error messages and common button labels in the user's language.
//!
//! [`Messages::of`] ile iletileri, [`Words::of`] ile düğme ve menü başlıklarını seçin.
//! Dil değiştiğinde ikisini de yeni dil için tekrar çağırın. [`Messages::text`] sınırları
//! ve örnek değerleri de seçilen dile göre biçimlendirir.\
//! Use [`Messages::of`] for validation messages and [`Words::of`] for buttons and menus.
//! Call both again when the user switches languages. [`Messages::text`] also formats limits
//! and example values for the selected language.
//!
//! [`CalendarWords`] ay ve gün adlarını sağlar. Uygulamanız kendi hata kodlarını kullanıyorsa
//! bunların iletilerini kendi çeviri dosyalarınıza ekleyin.\
//! [`CalendarWords`] supplies month and weekday names. If your app defines its own error
//! codes, add their messages to your translation files.
//!
//! # Dil değiştiğinde / When the language changes
//! ```
//! use turevia_locale::Locale;
//! use turevia_messages::{Messages, Words};
//! use turevia_validation::{PhoneRule, Rule};
//!
//! fn feedback(locale: &Locale) -> (&'static str, String) {
//!     let error = PhoneRule.read(locale, "0312").unwrap_err();
//!     let message = Messages::of(locale).text(&error, locale).unwrap();
//!     (Words::of(locale).save, message)
//! }
//!
//! let (save_tr, error_tr) = feedback(&Locale::TURKISH);
//! let (save_en, error_en) = feedback(&Locale::ENGLISH);
//! assert_ne!(save_tr, save_en);
//! assert_ne!(error_tr, error_en);
//! ```

mod sheet;

pub use sheet::{sheet_error, sheet_note};
use turevia_locale::{Date, DateTime, Locale, Texts, Time, Value, Weekday, fill};
use turevia_validation::{Code, Error, Fault, Kind, Limit};

turevia_locale::texts! {
    /// Bir dilin hata cümleleri. Uygulama istediği cümleyi değiştirebilir.\
    /// The error messages of a language. The app can change any message it wants.
    ///
    /// Cümledeki `{ $limit }` aşılan sınırla, `{ $example }` doğru yazılmış bir örnekle
    /// doldurulur; ikisi de dilin yazımıyla görünür.\
    /// In a message `{ $limit }` is filled with the limit that was crossed and `{ $example }` with
    /// a correctly written example; both are written the way the language does.
    pub struct Messages {
        /// Zorunlu alan boş.\
        /// A required field is empty.
        required,
        /// Metin kısa; `{ $limit }` en az karakter sayısıdır.\
        /// The text is short; `{ $limit }` is the smallest number of characters.
        too_short,
        /// Metin uzun; `{ $limit }` en çok karakter sayısıdır.\
        /// The text is long; `{ $limit }` is the largest number of characters.
        too_long,
        /// E-posta adresi yanlış; `{ $example }` örnek adrestir.\
        /// The email address is wrong; `{ $example }` is an example address.
        invalid_email,
        /// Telefon numarası yanlış; `{ $example }` örnek numaradır.\
        /// The phone number is wrong; `{ $example }` is an example number.
        invalid_phone,
        /// T.C. kimlik numarası yanlış.\
        /// The Turkish identity number is wrong.
        invalid_identity_number,
        /// IBAN yanlış.\
        /// The IBAN is wrong.
        invalid_iban,
        /// Vergi numarası yanlış.\
        /// The tax number is wrong.
        invalid_tax_number,
        /// Plaka yanlış; `{ $example }` örnek plakadır.\
        /// The number plate is wrong; `{ $example }` is an example plate.
        invalid_plate,
        /// Posta kodu yanlış.\
        /// The postal code is wrong.
        invalid_postal_code,
        /// Kart numarası yanlış.\
        /// The card number is wrong.
        invalid_card_number,
        /// Tek kullanımlık kod eksik veya fazla; `{ $limit }` hane sayısıdır.\
        /// The one-time code is too short or too long; `{ $limit }` is the number of digits.
        invalid_one_time_code,
        /// Sayı okunamadı; `{ $example }` dilin yazımıyla örnek bir sayıdır.\
        /// The number could not be read; `{ $example }` is an example number written the way the
        /// language does.
        invalid_number,
        /// Sayı küçük; `{ $limit }` en küçük değerdir.\
        /// The number is small; `{ $limit }` is the smallest value.
        too_small,
        /// Sayı büyük; `{ $limit }` en büyük değerdir.\
        /// The number is large; `{ $limit }` is the largest value.
        too_large,
        /// Tarih okunamadı; `{ $example }` dilin yazımıyla örnek bir gündür.\
        /// The date could not be read; `{ $example }` is an example day written the way the
        /// language does.
        invalid_date,
        /// Saat okunamadı; `{ $example }` dilin yazımıyla örnek bir saattir.\
        /// The time could not be read; `{ $example }` is an example time as the language writes it.
        invalid_time,
        /// Tarih ve saat okunamadı; `{ $example }` dilin yazımıyla bir örnektir.\
        /// The date and time could not be read; `{ $example }` is an example as the language writes
        /// it.
        invalid_date_time,
        /// Tarih veya saat erken; `{ $limit }` ilk sınırdır.\
        /// The date or time is early; `{ $limit }` is the first limit.
        too_early,
        /// Tarih veya saat geç; `{ $limit }` son sınırdır.\
        /// The date or time is late; `{ $limit }` is the last limit.
        too_late,
        /// Renk okunamadı; `{ $example }` örnek bir renktir.\
        /// The color could not be read; `{ $example }` is an example color.
        invalid_color,
        /// Az seçim yapıldı; `{ $limit }` en az sayıdır.\
        /// Too few were chosen; `{ $limit }` is the smallest number.
        too_few,
        /// Çok seçim yapıldı; `{ $limit }` en çok sayıdır.\
        /// Too many were chosen; `{ $limit }` is the largest number.
        too_many,
        /// Dosya büyük; `{ $limit }` en büyük boyuttur.\
        /// The file is large; `{ $limit }` is the largest size.
        file_too_large,
        /// Dosyanın türü kabul edilmiyor.\
        /// The kind of the file is not accepted.
        wrong_file_type,
        /// Sunucu değeri kabul etmedi.\
        /// The server did not accept the value.
        not_accepted,
        /// Çok kullanılan veya sızmış parola.\
        /// A common or leaked password.
        leaked_password,
        /// Doğrulama kodu yanlış veya süresi dolmuş.\
        /// The verification code is wrong or its time has run out.
        wrong_one_time_code,
        /// Örnek e-posta adresi.\
        /// Example email address.
        email_example,
    }
    "tr" = "texts/messages/tr.ftl",
    "en" = "texts/messages/en.ftl",
    "ar" = "texts/messages/ar.ftl",
}

turevia_locale::texts! {
    /// Düğmelerde, menülerde ve ayarlarda geçen ortak sözler.\
    /// Common words used in buttons, menus and settings.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_messages::Words;
    ///
    /// assert_eq!(Words::of(&Locale::TURKISH).save, "Kaydet");
    /// assert_eq!(Words::of(&Locale::ENGLISH).save, "Save");
    /// ```
    pub struct Words {
        /// Kaydet.\
        /// Save.
        save,
        /// Vazgeç.\
        /// Cancel.
        cancel,
        /// Sil.\
        /// Delete.
        delete,
        /// Düzenle.\
        /// Edit.
        edit,
        /// Ekle.\
        /// Add.
        add,
        /// Kaldır.\
        /// Remove.
        remove,
        /// Uygula.\
        /// Apply.
        apply,
        /// Geri al.\
        /// Undo.
        undo,
        /// Tamam.\
        /// OK.
        ok,
        /// Evet.\
        /// Yes.
        yes,
        /// Hayır.\
        /// No.
        no,
        /// Aç.\
        /// Open.
        open,
        /// Kapat.\
        /// Close.
        close,
        /// Geri.\
        /// Back.
        back,
        /// İleri.\
        /// Next.
        next,
        /// Önceki.\
        /// Previous.
        previous,
        /// Bitir.\
        /// Finish.
        finish,
        /// Yeniden dene.\
        /// Retry.
        retry,
        /// Yenile.\
        /// Refresh.
        refresh,
        /// Yükleniyor.\
        /// Loading.
        loading,
        /// Ara.\
        /// Search.
        search,
        /// Filtrele.\
        /// Filter.
        filter,
        /// Sırala.\
        /// Sort.
        sort,
        /// Küçükten büyüğe sıralı.\
        /// Sorted from small to large.
        ascending,
        /// Büyükten küçüğe sıralı.\
        /// Sorted from large to small.
        descending,
        /// Temizle.\
        /// Clear.
        clear,
        /// Tümünü seç.\
        /// Select all.
        select_all,
        /// Kes.\
        /// Cut.
        cut,
        /// Kopyala.\
        /// Copy.
        copy,
        /// Yapıştır.\
        /// Paste.
        paste,
        /// İndir.\
        /// Download.
        download,
        /// Yükle.\
        /// Upload.
        upload,
        /// Yazdır.\
        /// Print.
        print,
        /// Daha fazla.\
        /// More.
        more,
        /// Ayrıntılar.\
        /// Details.
        details,
        /// Yardım.\
        /// Help.
        help,
        /// Ayarlar.\
        /// Settings.
        settings,
        /// Giriş yap.\
        /// Sign in.
        sign_in,
        /// Çıkış yap.\
        /// Sign out.
        sign_out,
        /// Yarım kalan bir kayıt var.\
        /// There is an unfinished entry.
        draft_found,
        /// Yarım kalan kaydı sürdür.\
        /// Continue the unfinished entry.
        draft_continue,
        /// Yarım kalan kaydı bırak, boş başla.\
        /// Leave the unfinished entry and start empty.
        draft_drop,
        /// Bugün.\
        /// Today.
        today,
        /// Dil.\
        /// Language.
        language,
        /// Tema.\
        /// Theme.
        theme,
        /// Bahar.\
        /// Spring.
        spring,
        /// Sade tema.\
        /// The plain theme.
        plain,
        /// Yaz.\
        /// Summer.
        summer,
        /// Güz.\
        /// Autumn.
        autumn,
        /// Kış.\
        /// Winter.
        winter,
        /// Görünüm.\
        /// Look.
        look,
        /// Sistem.\
        /// System.
        system,
        /// Açık.\
        /// Light.
        light,
        /// Koyu.\
        /// Dark.
        dark,
        /// Parolayı göster.\
        /// Show password.
        show_password,
        /// Parolayı gizle.\
        /// Hide password.
        hide_password,
        /// Seçin.\
        /// Choose.
        choose,
        /// Tarih seç.\
        /// Choose a date.
        choose_date,
        /// Saat seç.\
        /// Choose a time.
        choose_time,
        /// Renk seç.\
        /// Choose a color.
        choose_color,
        /// Renk tonu.\
        /// Hue.
        color_tone,
        /// Açıklık ve canlılık.\
        /// Lightness and vividness.
        color_shade,
        /// Hazır renkler.\
        /// Ready colors.
        ready_colors,
        /// Dosya seç.\
        /// Choose files.
        choose_files,
        /// Dosyaları buraya bırakabilirsiniz.\
        /// You can drop files here.
        drop_files,
        /// Sonuç yok.\
        /// No results.
        no_results,
        /// Aramanın bulduğu satır sayısı; `{ $count }` sayıdır.\
        /// The number of rows a search found; `{ $count }` is the number.
        results,
        /// Seçenekler.\
        /// Options.
        options,
        /// Seçilenler.\
        /// Chosen.
        chosen,
        /// Önceki ay.\
        /// Previous month.
        previous_month,
        /// Sonraki ay.\
        /// Next month.
        next_month,
        /// Zorunlu olmayan alanın işareti.\
        /// The mark of a field that is not required.
        optional,
        /// Şimdiki saat.\
        /// The present time.
        now,
        /// Yukarı taşıma.\
        /// Moving up.
        move_up,
        /// Aşağı taşıma.\
        /// Moving down.
        move_down,
        /// Bekliyor.\
        /// Waiting.
        waiting,
        /// Yüklendi.\
        /// Uploaded.
        uploaded,
        /// Yüklenemedi.\
        /// Could not be uploaded.
        failed,
        /// Boş.\
        /// Empty.
        empty,
        /// Adım { $step } / { $count }.\
        /// Step { $step } of { $count }.
        step,
        /// Tamamlandı.\
        /// Completed.
        done,
        /// Bilgi türü.\
        /// The kind for information.
        info,
        /// Başarı türü.\
        /// The kind for success.
        success,
        /// Uyarı türü.\
        /// The kind for a warning.
        warning,
        /// Hata türü.\
        /// The kind for an error.
        error,
        /// Bildirimlerin alanı.\
        /// The area of the notices.
        notices,
        /// `{ $value }` yüzdesi.\
        /// The percentage `{ $value }`.
        percent,
        /// Tablonun sütun ayarları.\
        /// The column settings of a table.
        columns,
        /// Gizlenemeyen sütun; `{ $name }` adıdır.\
        /// The column that cannot be hidden; `{ $name }` is its name.
        always_shown,
        /// Sütun genişliği tutamacı; `{ $name }` sütunun adıdır.\
        /// The handle for the width of a column; `{ $name }` is the name of the column.
        column_width,
        /// Filtre ekleme.\
        /// Adding a filter.
        add_filter,
        /// Sayı filtresinin alt sınırı.\
        /// The lower limit of a number filter.
        at_least,
        /// Sayı filtresinin üst sınırı.\
        /// The upper limit of a number filter.
        at_most,
        /// Tarih filtresinin ilk günü.\
        /// The first day of a date filter.
        first_day,
        /// Tarih filtresinin son günü.\
        /// The last day of a date filter.
        last_day,
        /// Seçilen satır sayısı; `{ $count }` sayıdır.\
        /// The number of chosen rows; `{ $count }` is the number.
        picked,
        /// Açık sayfanın bütün satırlarını seçme.\
        /// Choosing all rows of the open page.
        pick_page,
        /// Bir satırı seçme; `{ $name }` satırın adıdır.\
        /// Choosing a row; `{ $name }` is the name of the row.
        pick_row,
        /// Bir satırı taşıma tutamacı; `{ $name }` satırın adıdır.\
        /// The handle for moving a row; `{ $name }` is the name of the row.
        move_row,
        /// Tabloda kayıt yok.\
        /// There is no record in the table.
        no_records,
        /// Sayfadaki satır sayısı.\
        /// The number of rows on a page.
        rows_per_page,
        /// İlk sayfa.\
        /// The first page.
        first_page,
        /// Önceki sayfa.\
        /// The previous page.
        previous_page,
        /// Sonraki sayfa.\
        /// The next page.
        next_page,
        /// Son sayfa.\
        /// The last page.
        last_page,
        /// Grafiğin değerlerini tablo olarak gösteren düğme.\
        /// The button that shows the values of a chart as a table.
        show_table,
        /// Tablodan grafiğe dönen düğme.\
        /// The button that goes back from the table to the chart.
        show_chart,
        /// Değerin arttığı.\
        /// That the value went up.
        increase,
        /// Değerin azaldığı.\
        /// That the value went down.
        decrease,
        /// Bulunulan yerin yolu.\
        /// The path of the current place.
        path,
        /// Yolun sığmayan adımlarını açan düğme.\
        /// The button that opens the steps of the path that do not fit.
        middle_steps,
        /// Panoya gizli bir kutuyu ekleyen düğme.\
        /// The button that adds a hidden box to the board.
        add_box,
        /// Bir öğenin menüsünü açan düğme.\
        /// The button that opens the menu of an item.
        options_of,
        /// Bir sütun başa taşır.\
        /// Moves one column to the start.
        move_back,
        /// Bir sütun sona taşır.\
        /// Moves one column to the end.
        move_forward,
        /// Bir sütun genişletir.\
        /// Makes it one column wider.
        wider,
        /// Bir sütun daraltır.\
        /// Makes it one column narrower.
        narrower,
        /// Bir satır uzatır.\
        /// Makes it one row taller.
        taller,
        /// Bir satır kısaltır.\
        /// Makes it one row shorter.
        shorter,
        /// Öğeyi gizler.\
        /// Hides the item.
        hide,
        /// Satırı silen düğme.\
        /// The button that removes the row.
        remove_row,
        /// Silinecek satırı geri getiren düğme.\
        /// The button that brings back a row to be removed.
        keep_row,
        /// Kaydedilmemiş her şeyi bırakan düğme.\
        /// The button that drops everything that is not saved.
        drop_changes,
        /// Hücrenin kaydedilmiş değeri.\
        /// The saved value of the cell.
        old_value,
        /// Kaydedilmemiş satırların sayısı.\
        /// The number of unsaved rows.
        changed_rows,
        /// Yapıştırılamayan hücrelerin sayısı.\
        /// The number of cells that could not be pasted.
        not_pasted,
        /// Sondaki boş satırın adı.\
        /// The name of the empty row at the end.
        new_record,
        /// Kayıtları dosyaya aktaran menünün düğmesi.\
        /// The button of the menu that exports the records to a file.
        export,
        /// Excel dosyası olarak kaydetme seçeneği.\
        /// Menu option for saving an Excel file.
        export_excel,
        /// Yazdırma penceresinden PDF olarak kaydetme seçeneği.\
        /// Menu option for saving a PDF from the print dialog.
        export_pdf,
        /// Kayıtların yalnız bir bölümünün aktarıldığı; `$count` aktarılanların sayısıdır.\
        /// That only some of the records were exported; `$count` is the number of those that were.
        export_cut,
        /// Dosyanın kaydedildiği.\
        /// That the file has been saved.
        file_saved,
        /// Dosyanın kaydedilemediği ve ne yapılacağı.\
        /// That the file could not be saved, and what to do.
        file_not_saved,
        /// Dal açık.\
        /// The branch is open.
        expanded,
        /// Dal kapalı.\
        /// The branch is closed.
        collapsed,
        /// Seçili satır veya açık sayfa; ekran okuyucu için.\
        /// A chosen row or the open page; for the screen reader.
        selected,
        /// Gezinme menüsü.\
        /// The navigation menu.
        menu,
        /// Menüdeki arama.\
        /// The search in the menu.
        search_menu,
        /// Komut araması.\
        /// The command search.
        search_commands,
        /// Klavyeyle menüyü atlayan bağlantı.\
        /// The link that skips the menu with the keyboard.
        skip_to_page,
        /// Panelin sürüklenen kenarı.\
        /// The dragged edge of a panel.
        panel_size,
        /// Pencereyi görev çubuğuna indirme.\
        /// Sending the window to the taskbar.
        minimize,
        /// Pencereyi ekranı kaplayacak kadar büyütme.\
        /// Growing the window to cover the screen.
        maximize,
        /// Ekranı kaplayan pencereyi eski boyuna döndürme.\
        /// Taking a window that covers the screen back to its old size.
        restore,
        /// Ayarların genel bölümü.\
        /// The general part of the settings.
        general,
        /// Uygulamanın hakkında bölümü.\
        /// The about part of the app.
        about,
        /// Uygulamanın sürümü.\
        /// The version of the app.
        version,
        /// Kullanılanların lisansları.\
        /// The licenses of what is used.
        licenses,
        /// E-posta alanı.\
        /// The email field.
        email,
        /// Parola alanı.\
        /// The password field.
        password,
        /// Ad ve soyad alanı.\
        /// The full name field.
        full_name,
        /// Parolada istenen en az uzunluk.\
        /// The least length asked for in a password.
        password_length,
        /// Giriş başlığının altındaki cümle.\
        /// The sentence below the sign in heading.
        sign_in_detail,
        /// Oturumu açık tutan kutu.\
        /// The box that keeps the session open.
        stay_signed_in,
        /// Parola yenileme bağlantısı.\
        /// The password reset link.
        forgot_password,
        /// İki yolun arasındaki söz.\
        /// The word between two ways.
        or,
        /// Kayıt bağlantısının sorusu.\
        /// The question of the sign up link.
        no_account,
        /// Giriş bağlantısının sorusu.\
        /// The question of the sign in link.
        have_account,
        /// Kayıt.\
        /// Signing up.
        sign_up,
        /// Koşulları kabul kutusu.\
        /// The box that accepts the terms.
        accept_terms,
        /// Kullanım koşulları bağlantısı.\
        /// The terms of use link.
        terms,
        /// Aydınlatma metni bağlantısı.\
        /// The privacy notice link.
        privacy,
        /// Parola yenileme.\
        /// Resetting the password.
        reset_password,
        /// Parola yenileme başlığının altındaki cümle.\
        /// The sentence below the password reset heading.
        reset_detail,
        /// Bağlantı gönderen düğme.\
        /// The button that sends the link.
        send_link,
        /// Bağlantı istendikten sonra görünen cümle.\
        /// The sentence seen after the link was asked for.
        reset_sent,
        /// Parola yenilemede giriş bağlantısının sorusu.\
        /// The question of the sign in link while resetting the password.
        remembered_password,
        /// Dün.\
        /// Yesterday.
        yesterday,
        /// Saati olmayan olay.\
        /// An event without a time.
        all_day,
        /// Günün olayı yok.\
        /// The day has no events.
        no_events,
        /// Günün olay sayısı.\
        /// How many events the day has.
        event_count,
        /// Güne sığmayan olay sayısı.\
        /// How many events did not fit in the day.
        more_events,
        /// Kartı sütuna taşıma.\
        /// Moving a card to a column.
        move_to,
        /// Kayan kartın sırası.\
        /// The place of a sliding card.
        slide,
        /// Hepsi.\
        /// All of them.
        all,
        /// Okunmamış.\
        /// Unread.
        unread,
        /// Açık sohbet yok.\
        /// No chat is open.
        choose_chat,
        /// Sohbetin iletileri.\
        /// The messages of a chat.
        messages,
        /// İleti yazma kutusu.\
        /// The box for writing a message.
        write_message,
        /// Gönderme.\
        /// Sending.
        send,
        /// İleti yolda.\
        /// The message is on its way.
        sending,
        /// İleti gitti.\
        /// The message has gone.
        sent,
        /// İleti okundu.\
        /// The message was read.
        read,
        /// İleti gitmedi.\
        /// The message did not go.
        not_sent,
        /// Listede e-posta yok.\
        /// There are no emails in the list.
        no_messages,
        /// Açık e-posta yok.\
        /// No email is open.
        choose_mail,
        /// E-posta klasörleri.\
        /// The mail folders.
        folders,
        /// Gelen e-postalar.\
        /// Received emails.
        inbox,
        /// Gönderilen e-postalar.\
        /// Sent emails.
        sent_mail,
        /// Silinen e-postalar.\
        /// Deleted emails.
        trash,
        /// Yıldızlı e-postalar.\
        /// Starred emails.
        starred,
        /// Yıldızlama.\
        /// Starring.
        star,
        /// Yanıtlama.\
        /// Replying.
        reply,
        /// İletme.\
        /// Forwarding.
        forward,
        /// Yeni e-posta.\
        /// A new email.
        write_mail,
        /// Tek not.\
        /// A single note.
        note,
        /// Notlar.\
        /// Notes.
        notes,
        /// Not ekleme.\
        /// Adding a note.
        add_note,
        /// Not yok.\
        /// There are no notes.
        no_notes,
        /// Sabitlenen notlar.\
        /// Pinned notes.
        pinned,
        /// Sabitlenmeyen notlar.\
        /// Notes that are not pinned.
        other_notes,
        /// Üstte sabitleme.\
        /// Pinning to the top.
        pin,
        /// Arşiv.\
        /// The archive.
        archive,
        /// Arşive kaldırma.\
        /// Putting into the archive.
        to_archive,
        /// Arşivden çıkarma.\
        /// Taking out of the archive.
        bring_back,
        /// Etiketler.\
        /// Labels.
        labels,
        /// Etikete göre süzülmeyen.\
        /// Not filtered by label.
        all_labels,
        /// Başlık.\
        /// The title.
        title,
        /// Yapılacaklar.\
        /// Things to do.
        todos,
        /// Yapılacakların nasıl yazıldığı.\
        /// How things to do are written.
        one_per_line,
        /// Silme penceresinin başlığı.\
        /// The title of the window that asks before deleting.
        delete_question,
        /// Silinenin geri gelmeyeceği.\
        /// That what is deleted does not come back.
        delete_forever,
        /// Kendiliğinden geçen kartları durduran düğme.\
        /// The button that stops the cards that move by themselves.
        stop_cards,
        /// Durmuş kartları yeniden geçiren düğme.\
        /// The button that moves the stopped cards again.
        play_cards,
        /// Tanıtımın arkasındaki videoyu açıp kapatan düğme.\
        /// The switch of the video behind the introduction.
        background_video,
        /// Düşük öncelik.\
        /// Low priority.
        priority_low,
        /// Orta öncelik.\
        /// Normal priority.
        priority_normal,
        /// Yüksek öncelik.\
        /// High priority.
        priority_high,
        /// En yüksek öncelik.\
        /// The highest priority.
        priority_urgent,
        /// Kartta yapılanların sayısı; `$done` biten, `$all` hepsidir.\
        /// The number of finished steps on a card; `$done` is the finished ones, `$all` all of them.
        steps_done,
        /// Karttaki yorumların sayısı.\
        /// The number of comments on a card.
        comment_count,
        /// Listenin devamını getiren düğme.\
        /// The button that brings the rest of a list.
        show_more,
        /// Değişen değerin eskisi; ekran okuyucuda okunur.\
        /// The old one of a changed value; read by the screen reader.
        changed_from,
        /// Değişen değerin yenisi; ekran okuyucuda okunur.\
        /// The new one of a changed value; read by the screen reader.
        changed_to,
        /// Akış noktasının türü.\
        /// A kind of flow step.
        step_approve,
        /// Akış noktasının türü.\
        /// A kind of flow step.
        step_sign,
        /// Akış noktasının türü.\
        /// A kind of flow step.
        step_review,
        /// Akış noktasının türü.\
        /// A kind of flow step.
        step_inform,
        /// Akışın başı.\
        /// The start of a flow.
        flow_start,
        /// Akışın sonu.\
        /// The end of a flow.
        flow_end,
        /// İki noktanın arasındaki düğme.\
        /// The button between two steps.
        flow_add,
        /// Seçili nokta yokken panelde yazar.\
        /// Written in the panel while no step is chosen.
        flow_pick,
        /// Panelin başlığı.\
        /// The title of the panel.
        flow_edit,
        /// Geçilen noktanın panelinde yazar.\
        /// Written in the panel of a passed step.
        flow_locked,
        /// Noktanın durumu.\
        /// The state of a step.
        flow_done,
        /// Belgenin beklediği nokta.\
        /// The step where the document waits.
        flow_current,
        /// Noktanın durumu.\
        /// The state of a step.
        flow_waiting,
        /// Panelin yazı kutusu.\
        /// The text box of the panel.
        flow_name,
        /// Noktanın türü.\
        /// The kind of the step.
        flow_kind,
        /// Noktadaki kişiler.\
        /// The people at the step.
        flow_people,
        /// Kişisi olmayan nokta.\
        /// A step without people.
        flow_no_people,
        /// Birkaç kişili noktanın kuralı.\
        /// The rule of a step with several people.
        flow_answer,
        /// Birinin yanıtı yeter.\
        /// One answer is enough.
        flow_anyone,
        /// Herkesin yanıtı gerekir.\
        /// Everyone has to answer.
        flow_everyone,
        /// Kaç günde yanıtlanacağı.\
        /// In how many days an answer is expected.
        flow_days,
        /// Sayının birimi.\
        /// The unit of the number.
        day_unit,
        /// Gün sayısı.\
        /// A number of days.
        day_count,
        /// Belgenin döneceği yer.\
        /// Where the document goes back to.
        flow_back,
        /// Dönülecek nokta seçilmemiş.\
        /// No step to go back to is chosen.
        flow_author,
        /// Dönülecek nokta.\
        /// The step to go back to.
        flow_back_to,
        /// Konsolun komut kutusu.\
        /// The command box of a console.
        write_command,
        /// Günlükte yalnız geliştiriciyi ilgilendiren satırın düzeyi.\
        /// The level of a log line that concerns only the developer.
        level_debug,
        /// Üst çubuk.\
        /// The title bar.
        title_bar,
        /// Gezinme paneli.\
        /// The navigation pane.
        navigation_pane,
        /// Çalışma alanı.\
        /// The workspace.
        workspace,
        /// Ayrıntı paneli.\
        /// The details pane.
        details_pane,
        /// Alt panel.\
        /// The bottom pane.
        bottom_pane,
        /// Durum çubuğu.\
        /// The status bar.
        status_bar,
        /// Gizli gezinme panelini gösteren düğme.\
        /// The button that shows the hidden navigation pane.
        show_navigation,
        /// Gezinme panelini gizleyen düğme.\
        /// The button that hides the navigation pane.
        hide_navigation,
        /// Gezinme panelini ince şeride indiren düğme.\
        /// The button that shrinks the navigation pane to a thin strip.
        shrink_navigation,
        /// İnce gezinme panelini genişleten düğme.\
        /// The button that widens the thin navigation pane.
        widen_navigation,
        /// Gizli ayrıntı panelini gösteren düğme.\
        /// The button that shows the hidden details pane.
        show_details,
        /// Ayrıntı panelini gizleyen düğme.\
        /// The button that hides the details pane.
        hide_details,
        /// Ayrıntı panelini ince şeride indiren düğme.\
        /// The button that shrinks the details pane to a thin strip.
        shrink_details,
        /// İnce ayrıntı panelini genişleten düğme.\
        /// The button that widens the thin details pane.
        widen_details,
        /// Gizli alt paneli gösteren düğme.\
        /// The button that shows the hidden bottom pane.
        show_bottom,
        /// Alt paneli gizleyen düğme.\
        /// The button that hides the bottom pane.
        hide_bottom,
        /// Alt paneli ince şeride indiren düğme.\
        /// The button that shrinks the bottom pane to a thin strip.
        shrink_bottom,
        /// İnce alt paneli genişleten düğme.\
        /// The button that widens the thin bottom pane.
        widen_bottom,
        /// Girilen bilgilerin bir bölümü kabul edilmedi.\
        /// Some of the information entered was not accepted.
        fault_invalid_input,
        /// Oturum kapanmış.\
        /// The session has ended.
        fault_sign_in_required,
        /// Kullanıcının izni yok.\
        /// The user is not allowed.
        fault_not_allowed,
        /// Kayıt yok.\
        /// There is no such record.
        fault_not_found,
        /// Aynı kayıt zaten var.\
        /// The same record already exists.
        fault_already_exists,
        /// Kaydı başka kayıtlar kullanıyor; silinemez.\
        /// Other records use this one; it cannot be deleted.
        fault_in_use,
        /// E-postası veya parolası yanlış giriş.\
        /// A sign-in with a wrong e-mail or password.
        fault_wrong_sign_in,
        /// Kaydı başkası değiştirmiş.\
        /// Someone else changed the record.
        fault_changed_by_other,
        /// Kısa sürede çok istek.\
        /// Too many requests in a short time.
        fault_too_many_requests,
        /// Bağlantı veya hizmet kısa süre yok.\
        /// The connection or the service is gone for a short time.
        fault_temporary,
        /// Beklenmeyen hata.\
        /// An unexpected error.
        fault_unexpected,
        /// Kullanıcının destek isterken söyleyeceği kod.\
        /// The code the user tells when asking for help.
        fault_code,
        /// Duran uygulamayı yeniden açan düğme.\
        /// The button that opens the stopped app again.
        reopen,
        /// Bir kaydın veya uygulamanın geçmişi.\
        /// The history of a record or of the app.
        history,
        /// Değişiklik izinde işi yapan.\
        /// The one who did it, in the record of changes.
        who,
        /// Değişiklik izinde ne yapıldığı.\
        /// What was done, in the record of changes.
        action,
        /// Değişiklik izinde kaydın bölümü.\
        /// The section of the record, in the record of changes.
        subject,
        /// Değişiklik izindeki kayıt.\
        /// The record, in the record of changes.
        record,
        /// Değişiklik izinde işin zamanı.\
        /// The time of the work, in the record of changes.
        when,
        /// Kayıt ekleme işinin adı.\
        /// The name of the work of adding a record.
        action_added,
        /// Kayıt değiştirme işinin adı.\
        /// The name of the work of changing a record.
        action_changed,
        /// Kayıt silme işinin adı.\
        /// The name of the work of deleting a record.
        action_deleted,
        /// Kurumu destek için açma işinin adı.\
        /// The name of the work of opening a tenant for support.
        action_support,
        /// Bir kişinin verisini silme işinin adı.\
        /// The name of the work of erasing the data of a person.
        action_erased,
        /// Kişinin adından sonra gelen cümle; `{ $subject }` bölümün adıdır.\
        /// The sentence after the name of the person; `{ $subject }` is the name of the section.
        did_add,
        /// Kişinin adından sonra gelen cümle; `{ $subject }` bölümün adıdır.\
        /// The sentence after the name of the person; `{ $subject }` is the name of the section.
        did_change,
        /// Kişinin adından sonra gelen cümle; `{ $subject }` bölümün adıdır.\
        /// The sentence after the name of the person; `{ $subject }` is the name of the section.
        did_delete,
        /// Destek veren kişinin adından sonra gelen cümle.\
        /// The sentence after the name of the person who gives support.
        did_support,
        /// Bir kişinin verisini silen kişinin adından sonra gelen cümle.\
        /// The sentence after the name of the one who erased the data of a person.
        did_erase,
        /// Destek veren kişinin adı.\
        /// The name of a person who gives support.
        support_person,
        /// Kendiliğinden çalışan işin adı.\
        /// The name of a job that runs by itself.
        background_job,
        /// Değişiklik izinde değeri yazılmayan alan.\
        /// A field whose value is not written in the record of changes.
        hidden_value,
        /// Değişiklik izinde, kişinin verisi silindiği için değeri kalmayan alan.\
        /// A field in the record of changes whose value is gone because the data of the person was erased.
        erased_value,
        /// Gizli ayarın değeri var; değerin kendisi gösterilmez.\
        /// A secret setting has a value; the value itself is not shown.
        secret_saved,
        /// Gizli ayarın değeri yok.\
        /// A secret setting has no value.
        secret_missing,
        /// Ayarın değerinin nereden geldiği.\
        /// Where the value of a setting comes from.
        from_default,
        /// Ayarın değerinin nereden geldiği.\
        /// Where the value of a setting comes from.
        from_system,
        /// Ayarın değerinin nereden geldiği.\
        /// Where the value of a setting comes from.
        from_tenant,
        /// Ayarın kendi değerini bırakan düğme.\
        /// The button that lets go of the own value of a setting.
        back_to_default,
        /// Ayarın kendi değerini bırakan düğme.\
        /// The button that lets go of the own value of a setting.
        back_to_system,
        /// Sistem yöneticisinin kurumlara sınır çizdiği düğme ve pencere.\
        /// The button and window where the system administrator sets a limit for tenants.
        tenant_limit,
        /// Kurumlara kapatılan ayar.\
        /// A setting closed to the tenants.
        closed_to_tenants,
        /// Kurumlara açık bırakılan seçenekler.\
        /// The options left open to the tenants.
        open_options,
        /// Kurumlara çizilen sayı sınırı.\
        /// The number limit set for the tenants.
        tenants_between,
        /// Kurumlara açık bırakılan seçeneklerin yazısı.\
        /// The text of the options left open to the tenants.
        tenants_only,
        /// Ayarın veya alanın değeri.\
        /// The value of a setting or a field.
        value,
        /// Girişte sorulan kodun başlığı.\
        /// The title of the code asked for while signing in.
        second_step,
        /// Kodun nereden okunacağı: doğrulama uygulaması.\
        /// Where to read the code: the authenticator app.
        code_from_app,
        /// Kodun nereden okunacağı: telefona gelen ileti.\
        /// Where to read the code: a message on the phone.
        code_from_sms,
        /// Kodun nereden okunacağı: e-posta.\
        /// Where to read the code: an e-mail.
        code_from_email,
        /// Kod kutusunun başlığı.\
        /// The title of the code box.
        one_time_code,
        /// Kodu gönderen düğme.\
        /// The button that sends the code.
        verify,
        /// Kodu bir daha isteyen düğme.\
        /// The button that asks for the code once more.
        send_code_again,
        /// Kodun yola çıktığını söyleyen yazı.\
        /// The text that says the code is on its way.
        code_sent,
        /// Öteki yola geçen düğme.\
        /// The button that goes to another way.
        use_app,
        /// Öteki yola geçen düğme.\
        /// The button that goes to another way.
        use_sms,
        /// Öteki yola geçen düğme.\
        /// The button that goes to another way.
        use_email,
        /// Kurumu seçtiren kartın başlığı.\
        /// The title of the card that asks for the organization.
        choose_tenant,
        /// Kurum seçme başlığının altındaki cümle.\
        /// The sentence below the heading of choosing the organization.
        choose_tenant_detail,
        /// Doğrulama uygulamasını kuran kartın başlığı.\
        /// The title of the card that sets up the authenticator app.
        set_up_app,
        /// Doğrulama uygulamasının nasıl kurulacağı.\
        /// How to set up the authenticator app.
        set_up_app_detail,
        /// Karekodun ekran okuyucudaki adı.\
        /// The name of the QR code for a screen reader.
        qr_code,
        /// Karekod okutulamıyorsa yazılacak anahtar.\
        /// The key typed when the QR code cannot be scanned.
        setup_key,
        /// Yeni parola kutusunun ve kartının başlığı.\
        /// The title of the new password box and card.
        new_password,
        /// Parola değişince ne olacağı.\
        /// What happens when the password changes.
        new_password_detail,
        /// Parola değişti; giriş ekranında görünür.\
        /// The password changed; it is seen on the sign-in screen.
        password_changed,
        /// Davet kartının altındaki cümle; `tenant` davet eden kurumdur.\
        /// The sentence of the invitation card; `tenant` is the organization that invites.
        invited_by,
        /// Daveti kabul eden düğme ve kartın başlığı.\
        /// The button that accepts the invitation and the title of the card.
        accept_invite,
        /// Davet edilenin hesabı varsa görünen cümle.\
        /// The sentence seen if the invited person has an account.
        invite_has_account,
        /// Açık oturumlar listesinin başlığı.\
        /// The title of the list of open sessions.
        open_sessions,
        /// Listedeki kendi oturumu.\
        /// The own session in the list.
        this_device,
        /// Ne olduğu anlaşılmayan cihaz.\
        /// A device that is not recognized.
        unknown_device,
        /// Oturumun son kullanıldığı an.\
        /// When the session was last used.
        last_used,
        /// Bir oturumu kapatan düğme; `device` cihazın adıdır.\
        /// The button that closes a session; `device` is the name of the device.
        close_session,
        /// Bu cihaz dışındaki oturumları kapatan düğme.\
        /// The button that closes the sessions of other devices.
        close_other_sessions,
        /// Değişiklik izinde hesapların bölümü.\
        /// The section of the accounts in the record of changes.
        accounts,
        /// Değişiklik izinde davetlerin bölümü.\
        /// The section of the invitations in the record of changes.
        invites,
        /// Değişiklik izindeki olay.\
        /// An event in the record of changes.
        event_signed_in,
        /// Değişiklik izindeki olay.\
        /// An event in the record of changes.
        event_sign_in_failed,
        /// Değişiklik izindeki olay.\
        /// An event in the record of changes.
        event_sessions_closed,
        /// Değişiklik izindeki olay.\
        /// An event in the record of changes.
        event_reset_asked,
        /// Değişiklik izindeki olay.\
        /// An event in the record of changes.
        event_second_added,
        /// Değişiklik izindeki olay.\
        /// An event in the record of changes.
        event_second_removed,
        /// Değişiklik izindeki olay.\
        /// An event in the record of changes.
        event_invited,
        /// Değişiklik izindeki olay.\
        /// An event in the record of changes.
        event_invite_withdrawn,
        /// Değişiklik izindeki olay.\
        /// An event in the record of changes.
        event_invite_accepted,
        /// Değişiklik izindeki olay.\
        /// An event in the record of changes.
        event_identity_added,
        /// Değişiklik izindeki olay.\
        /// An event in the record of changes.
        event_identity_removed,
        /// Değişiklik izinde kim olduğu bilinmeyen kişi.\
        /// A person in the record of changes who is not known.
        not_signed_in,
        /// Giriş yolunun adı.\
        /// The name of a way to sign in.
        way_app,
        /// Giriş yolunun adı.\
        /// The name of a way to sign in.
        way_sms,
        /// Giriş yolunun adı.\
        /// The name of a way to sign in.
        way_external,
        /// Değişiklik izinde alanın adı.\
        /// The name of a field in the record of changes.
        field_method,
        /// Değişiklik izinde alanın adı.\
        /// The name of a field in the record of changes.
        field_way,
        /// Değişiklik izinde alanın adı.\
        /// The name of a field in the record of changes.
        field_device,
        /// Değişiklik izinde alanın adı.\
        /// The name of a field in the record of changes.
        field_address,
        /// Değişiklik izinde alanın adı.\
        /// The name of a field in the record of changes.
        field_tenant,
        /// Değişiklik izinde alanın adı.\
        /// The name of a field in the record of changes.
        field_service,
        /// Değişiklik izinde alanın adı.\
        /// The name of a field in the record of changes.
        field_reason,
        /// Değişiklik izinde alanın adı.\
        /// The name of a field in the record of changes.
        field_count,
        /// Değişiklik izinde alanın adı.\
        /// The name of a field in the record of changes.
        field_open,
        /// Değişiklik izinde alanın adı.\
        /// The name of a field in the record of changes.
        field_system,
        /// Oturumun neden kapandığı.\
        /// Why a session was closed.
        reason_signed_out,
        /// Oturumun neden kapandığı.\
        /// Why a session was closed.
        reason_closed,
        /// Oturumun neden kapandığı.\
        /// Why a session was closed.
        reason_used_twice,
        /// Oturumun neden kapandığı.\
        /// Why a session was closed.
        reason_password_changed,
        /// Oturumun neden kapandığı.\
        /// Why a session was closed.
        reason_account_closed,
        /// Oturumun neden kapandığı.\
        /// Why a session was closed.
        reason_account_ended,
        /// Oturumun neden kapandığı.\
        /// Why a session was closed.
        reason_membership_ended,
        /// Oturumun neden kapandığı.\
        /// Why a session was closed.
        reason_rules_changed,
        /// Oturumun neden kapandığı.\
        /// Why a session was closed.
        reason_service_closed,
        /// Uygulamanın modülleri.\
        /// The modules of the app.
        modules,
        /// Kapatılamayan modülün notu.\
        /// The note of a module that cannot be closed.
        always_open,
        /// Rollerin başlığı.\
        /// The title of the roles.
        roles,
        /// Tek rol.\
        /// A single role.
        role,
        /// Rol formundaki ad.\
        /// The name in the form of a role.
        role_name,
        /// Rolün düzeyi.\
        /// The level of a role.
        role_level,
        /// Düzeyin açıklaması.\
        /// The explanation of the level.
        role_level_help,
        /// İzinlerin başlığı.\
        /// The title of the permissions.
        permissions,
        /// Tek izin.\
        /// A single permission.
        permission,
        /// İznin hangi kayıtlarda geçtiği.\
        /// On which records a permission holds.
        extent,
        /// İznin verilmediği.\
        /// That a permission is not given.
        extent_none,
        /// İznin kişinin kendi kayıtlarında geçtiği.\
        /// That a permission holds on the person's own records.
        extent_own,
        /// İznin kişinin biriminde geçtiği.\
        /// That a permission holds in the unit of the person.
        extent_unit,
        /// İznin bütün kayıtlarda geçtiği.\
        /// That a permission holds on all records.
        extent_all,
        /// Kurumun üyeleri.\
        /// The members of the organization.
        members,
        /// Kişi davet eden düğme.\
        /// The button that invites a person.
        invite,
        /// Kurumun birimleri.\
        /// The units of the organization.
        units,
        /// Kişinin veya kaydın birimi.\
        /// The unit of a person or a record.
        unit,
        /// Birim formundaki ad.\
        /// The name in the form of a unit.
        unit_name,
        /// Birimin altında durduğu birim.\
        /// The unit another unit is below.
        unit_above,
        /// Menü satırının değiştirilmediği.\
        /// That a menu row was not changed.
        menu_as_ready,
        /// Menü satırını görmek için gereken izin; `{ $name }` izindir.\
        /// The permission needed to see a menu row; `{ $name }` is the permission.
        menu_needs,
        /// Hazır yönetici rolünün adı.\
        /// The name of the ready administrator role.
        administrator,
        /// Hazır yönetim modülünün adı.\
        /// The name of the ready management module.
        management,
        /// Rol yönetme izninin adı.\
        /// The name of the permission to manage roles.
        manage_roles,
        /// Üye yönetme izninin adı.\
        /// The name of the permission to manage members.
        manage_members,
        /// Birim yönetme izninin adı.\
        /// The name of the permission to manage units.
        manage_units,
        /// Menü düzenleme izninin adı.\
        /// The name of the permission to edit the menu.
        manage_menu,
        /// Modül açma izninin adı.\
        /// The name of the permission to open modules.
        manage_modules,
        /// İzdeki bölüm: rollerin izinleri.\
        /// The section in the record of changes: the permissions of roles.
        role_permissions,
        /// İzdeki bölüm: üyelerin rolleri.\
        /// The section in the record of changes: the roles of members.
        member_roles,
        /// İzdeki bölüm: üyelerin birimleri.\
        /// The section in the record of changes: the units of members.
        member_units,
        /// İzdeki bölüm: paylaşılan kayıtlar.\
        /// The section in the record of changes: the shared records.
        shared_records,
        /// İzdeki bölüm: davetle verilen roller.\
        /// The section in the record of changes: the roles that come with an invitation.
        invite_roles,
        /// Açık olup olmadığını tutan alan.\
        /// The field that holds whether something is open.
        is_open,
        /// Satırın menüdeki sırası.\
        /// The place of a row in the menu.
        order,
    }
    "tr" = "texts/words/tr.ftl",
    "en" = "texts/words/en.ftl",
    "ar" = "texts/words/ar.ftl",
}

turevia_locale::texts! {
    /// Ay ve gün adları.\
    /// Names of months and days.
    pub struct CalendarWords {
        /// Ocak.\
        /// January.
        january,
        /// Şubat.\
        /// February.
        february,
        /// Mart.\
        /// March.
        march,
        /// Nisan.\
        /// April.
        april,
        /// Mayıs.\
        /// May.
        may,
        /// Haziran.\
        /// June.
        june,
        /// Temmuz.\
        /// July.
        july,
        /// Ağustos.\
        /// August.
        august,
        /// Eylül.\
        /// September.
        september,
        /// Ekim.\
        /// October.
        october,
        /// Kasım.\
        /// November.
        november,
        /// Aralık.\
        /// December.
        december,
        /// Pazartesi.\
        /// Monday.
        monday,
        /// Salı.\
        /// Tuesday.
        tuesday,
        /// Çarşamba.\
        /// Wednesday.
        wednesday,
        /// Perşembe.\
        /// Thursday.
        thursday,
        /// Cuma.\
        /// Friday.
        friday,
        /// Cumartesi.\
        /// Saturday.
        saturday,
        /// Pazar.\
        /// Sunday.
        sunday,
        /// Pzt.\
        /// Mon.
        mon,
        /// Sal.\
        /// Tue.
        tue,
        /// Çar.\
        /// Wed.
        wed,
        /// Per.\
        /// Thu.
        thu,
        /// Cum.\
        /// Fri.
        fri,
        /// Cmt.\
        /// Sat.
        sat,
        /// Paz.\
        /// Sun.
        sun,
    }
    "tr" = "texts/calendar/tr.ftl",
    "en" = "texts/calendar/en.ftl",
    "ar" = "texts/calendar/ar.ftl",
}

turevia_locale::texts! {
    /// Sunucuyu kuran kişinin gördüğü cümleler: eksik veya yanlış ayar ve örnek ayar dosyası.\
    /// The sentences the person who installs the server sees: missing or wrong settings and the
    /// sample settings file.
    pub struct SetupWords {
        /// Uygulama açılamadı; düzeltilecek ayarların başlığı.\
        /// The app could not start; the heading of the settings to correct.
        failed,
        /// Zorunlu ayar verilmemiş.\
        /// A required setting is not given.
        missing,
        /// Değer türüne uymuyor; `{ $expected }` beklenendir.\
        /// The value does not fit its type; `{ $expected }` is what is expected.
        wrong,
        /// Gizli değer türüne uymuyor; değer yazılmaz.\
        /// A secret value does not fit its type; the value is not written.
        wrong_secret,
        /// Gizli değer komut satırında verilmiş.\
        /// A secret value is given on the command line.
        secret_on_command_line,
        /// Dosya veya gizli bilgi hizmeti okunamadı.\
        /// A file or the secret service could not be read.
        unreadable,
        /// Ayar dosyasının bir satırı bozuk.\
        /// A line of the settings file is broken.
        broken_file,
        /// Tanınmayan ayar adı.\
        /// A setting name that is not known.
        unknown,
        /// Komut satırı.\
        /// The command line.
        command_line,
        /// Ortam değişkeni.\
        /// An environment variable.
        environment,
        /// Dosya.\
        /// A file.
        file,
        /// Uygulamanın bağladığı gizli bilgi hizmeti.\
        /// The secret service the app has connected.
        service,
        /// Yazı beklenir.\
        /// Text is expected.
        expect_text,
        /// Aralıktaki tam sayı beklenir.\
        /// A whole number in a range is expected.
        expect_range,
        /// Doğru veya yanlış beklenir.\
        /// True or false is expected.
        expect_yes_no,
        /// Süre beklenir.\
        /// A duration is expected.
        expect_duration,
        /// Sayılanlardan biri beklenir.\
        /// One of the listed values is expected.
        expect_choice,
        /// Örnek ayar dosyasının ilk satırı.\
        /// The first line of the sample settings file.
        sample_heading,
        /// Örnek dosyada ayarın türü.\
        /// The type of a setting in the sample file.
        sample_expected,
        /// Örnek dosyada zorunlu ayar.\
        /// A required setting in the sample file.
        sample_required,
        /// Örnek dosyada gizli ayar.\
        /// A secret setting in the sample file.
        sample_secret,
        /// Veritabanı uygulamadan eski.\
        /// The database is older than the app.
        schema_old,
        /// Veritabanı uygulamadan yeni.\
        /// The database is newer than the app.
        schema_new,
        /// Veritabanında başka bir güncelleme sürüyor.\
        /// Another update is running on the database.
        schema_busy,
        /// Yeni sürüme geçilemedi.\
        /// The database could not move to the new version.
        schema_failed,
    }
    "tr" = "texts/setup/tr.ftl",
    "en" = "texts/setup/en.ftl",
    "ar" = "texts/setup/ar.ftl",
}

impl CalendarWords {
    /// Türkçe adlar.\
    /// Turkish names.
    pub const TURKISH: Self = <Self as Texts>::ALL[0].1;
    /// İngilizce adlar.\
    /// English names.
    pub const ENGLISH: Self = <Self as Texts>::ALL[1].1;
    /// Arapça adlar.\
    /// Arabic names.
    pub const ARABIC: Self = <Self as Texts>::ALL[2].1;

    /// Ayın adı ve yılı: “Aralık 2026”.\
    /// Name of the month and the year: “December 2026”.
    #[must_use]
    pub fn month(&self, date: Date) -> String {
        let name = self.months()[usize::from(date.month() - 1)];
        format!("{name} {}", date.year())
    }

    /// Ayların adları, ocaktan aralığa.\
    /// The names of the months, from January to December.
    #[must_use]
    pub const fn months(&self) -> [&'static str; 12] {
        [
            self.january,
            self.february,
            self.march,
            self.april,
            self.may,
            self.june,
            self.july,
            self.august,
            self.september,
            self.october,
            self.november,
            self.december,
        ]
    }

    /// Günün adı.\
    /// Name of the day.
    #[must_use]
    pub const fn day(&self, day: Weekday) -> &'static str {
        match day {
            Weekday::Monday => self.monday,
            Weekday::Tuesday => self.tuesday,
            Weekday::Wednesday => self.wednesday,
            Weekday::Thursday => self.thursday,
            Weekday::Friday => self.friday,
            Weekday::Saturday => self.saturday,
            Weekday::Sunday => self.sunday,
        }
    }

    /// Günün kısa adı.\
    /// Short name of the day.
    #[must_use]
    pub const fn short_day(&self, day: Weekday) -> &'static str {
        match day {
            Weekday::Monday => self.mon,
            Weekday::Tuesday => self.tue,
            Weekday::Wednesday => self.wed,
            Weekday::Thursday => self.thu,
            Weekday::Friday => self.fri,
            Weekday::Saturday => self.sat,
            Weekday::Sunday => self.sun,
        }
    }

    /// Takvimde bir günün ekran okuyucuda okunan adı: “25 Aralık 2026, Cuma”.\
    /// The name of a day in the calendar as read by the screen reader: “25 December 2026, Friday”.
    #[must_use]
    pub fn full_day(&self, date: Date) -> String {
        let (month, day) = (self.month(date), self.day(date.weekday()));
        format!("{} {month}, {day}", date.day())
    }
}

impl Words {
    /// Türkçe sözler.\
    /// Turkish words.
    pub const TURKISH: Self = <Self as Texts>::ALL[0].1;
    /// İngilizce sözler.\
    /// English words.
    pub const ENGLISH: Self = <Self as Texts>::ALL[1].1;
    /// Arapça sözler.\
    /// Arabic words.
    pub const ARABIC: Self = <Self as Texts>::ALL[2].1;
}

impl Words {
    /// Yapılamayan işin kullanıcıya gösterilecek cümlesi. Uygulamanın kendi türünde `None`.\
    /// The sentence to show the user for work that could not be done. `None` for the app's own kind.
    ///
    /// ```
    /// use turevia_messages::Words;
    /// use turevia_validation::Kind;
    ///
    /// assert_eq!(Words::ENGLISH.fault(Kind::NotFound), Some("The record was not found."));
    /// assert_eq!(Words::ENGLISH.fault(Kind::Custom("stock_empty")), None);
    /// ```
    #[must_use]
    pub const fn fault(&self, kind: Kind) -> Option<&'static str> {
        Some(match kind {
            Kind::InvalidInput => self.fault_invalid_input,
            Kind::SignInRequired => self.fault_sign_in_required,
            Kind::NotAllowed => self.fault_not_allowed,
            Kind::NotFound => self.fault_not_found,
            Kind::AlreadyExists => self.fault_already_exists,
            Kind::InUse => self.fault_in_use,
            Kind::WrongSignIn => self.fault_wrong_sign_in,
            Kind::ChangedByOther => self.fault_changed_by_other,
            Kind::TooManyRequests => self.fault_too_many_requests,
            Kind::Temporary => self.fault_temporary,
            Kind::Unexpected => self.fault_unexpected,
            _ => return None,
        })
    }

    /// Hata kodunun satırı; kod yoksa `None`.\
    /// The line of the error code; `None` if there is no code.
    #[must_use]
    pub fn fault_line(&self, fault: &Fault, locale: &Locale) -> Option<String> {
        let code = fault.code.as_deref()?;
        Some(fill(self.fault_code, locale, &[("code", code.into())]))
    }

    /// Hatanın tek cümlesi: bir alan kabul edilmediyse onun nedeni, yoksa hatanın türü. Giriş kartı gibi tek
    /// uyarısı olan yerlerde kullanılır.\
    /// One sentence for a fault: the reason of a field if one was not accepted, otherwise the kind of the fault.
    /// It is used where there is a single warning, such as the sign-in card.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_messages::Words;
    /// use turevia_validation::{Code, Error, Fault, Kind};
    ///
    /// let words = Words::of(&Locale::TURKISH);
    /// let weak = Fault::new(Kind::InvalidInput).field("password", Error::new(Code::LeakedPassword));
    /// assert!(words.reason(&weak, &Locale::TURKISH).contains("sız"));
    /// let wrong = Fault::new(Kind::WrongSignIn);
    /// assert_eq!(words.reason(&wrong, &Locale::TURKISH), words.fault_wrong_sign_in);
    /// ```
    #[must_use]
    pub fn reason(&self, fault: &Fault, locale: &Locale) -> String {
        let messages = Messages::of(locale);
        let mut fields = fault.fields.iter();
        let field = fields.find_map(|(_, error)| messages.text(error, locale));
        let kind = || self.fault(fault.kind).unwrap_or(self.fault_unexpected);
        field.unwrap_or_else(|| kind().to_owned())
    }
}

impl Messages {
    /// Türkçe cümleler.\
    /// Turkish messages.
    pub const TURKISH: Self = <Self as Texts>::ALL[0].1;
    /// İngilizce cümleler.\
    /// English messages.
    pub const ENGLISH: Self = <Self as Texts>::ALL[1].1;
    /// Arapça cümleler.\
    /// Arabic messages.
    pub const ARABIC: Self = <Self as Texts>::ALL[2].1;

    const fn sentence(&self, code: Code) -> Option<&'static str> {
        Some(match code {
            Code::Required => self.required,
            Code::TooShort => self.too_short,
            Code::TooLong => self.too_long,
            Code::InvalidEmail => self.invalid_email,
            Code::InvalidPhone => self.invalid_phone,
            Code::InvalidIdentityNumber => self.invalid_identity_number,
            Code::InvalidIban => self.invalid_iban,
            Code::InvalidTaxNumber => self.invalid_tax_number,
            Code::InvalidPlate => self.invalid_plate,
            Code::InvalidPostalCode => self.invalid_postal_code,
            Code::InvalidCardNumber => self.invalid_card_number,
            Code::InvalidOneTimeCode => self.invalid_one_time_code,
            Code::InvalidNumber => self.invalid_number,
            Code::TooSmall => self.too_small,
            Code::TooLarge => self.too_large,
            Code::InvalidDate => self.invalid_date,
            Code::InvalidTime => self.invalid_time,
            Code::InvalidDateTime => self.invalid_date_time,
            Code::InvalidColor => self.invalid_color,
            Code::TooFew => self.too_few,
            Code::TooMany => self.too_many,
            Code::FileTooLarge => self.file_too_large,
            Code::WrongFileType => self.wrong_file_type,
            Code::NotAccepted => self.not_accepted,
            Code::LeakedPassword => self.leaked_password,
            Code::WrongOneTimeCode => self.wrong_one_time_code,
            Code::TooEarly => self.too_early,
            Code::TooLate => self.too_late,
            _ => return None,
        })
    }

    /// Hatanın cümlesi. Uygulamanın kendi kodunda `None` döner; onun cümlesini uygulama yazar.\
    /// The message of the error. `None` comes back for the app's own code; the app writes that
    /// message.
    #[must_use]
    pub fn text(&self, error: &Error, locale: &Locale) -> Option<String> {
        let sentence = self.sentence(error.code)?;
        let limit = match error.limit {
            Some(Limit::Length(length)) => i64::try_from(length).unwrap_or(i64::MAX).into(),
            Some(Limit::Number { value, decimals }) => {
                Value::Text(locale.numbers.format(value, decimals))
            }
            Some(Limit::Date(date)) => Value::Text(locale.dates.format(date)),
            Some(Limit::Time(time)) => Value::Text(locale.times.format(time)),
            Some(Limit::DateTime(moment)) => Value::Text(locale.format_date_time(moment)),
            Some(Limit::Bytes(bytes)) => Value::Text(locale.numbers.format_bytes(bytes)),
            _ => Value::Text(String::new()),
        };
        let example = match (error.code, error.limit) {
            (Code::InvalidNumber, Some(Limit::Decimals(decimals))) => {
                example_number(locale, decimals)
            }
            (Code::InvalidNumber, _) => example_number(locale, 0),
            (Code::InvalidPlate, _) => "34 ABC 123".to_owned(),
            (Code::InvalidEmail, _) => self.email_example.to_owned(),
            (Code::InvalidPhone, _) => "+90 312 000 00 00".to_owned(),
            (Code::InvalidColor, _) => "#1A2B3C".to_owned(),
            (code, _) => example_moment(locale, code),
        };
        let values = [("limit", limit), ("example", Value::Text(example))];
        Some(fill(sentence, locale, &values))
    }
}

/// Örnek bir gün, saat veya ikisi.\
/// An example day, time or both.
fn example_moment(locale: &Locale, code: Code) -> String {
    let (Some(date), Some(time)) = (Date::new(2026, 12, 25), Time::new(14, 30)) else {
        return String::new();
    };
    match code {
        Code::InvalidTime => locale.times.format(time),
        Code::InvalidDateTime => locale.format_date_time(DateTime::new(date, time)),
        _ => locale.dates.format(date),
    }
}

/// İki işareti de gösteren örnek sayı: `1.234,50`, basamaksız sayıda `1.234`.\
/// An example number that shows both marks: `1.234,50`, or `1.234` for a number without decimals.
fn example_number(locale: &Locale, decimals: u8) -> String {
    // On beşten çok basamak `i64` içine sığmaz; örnek için o kadarı yeter.
    // More than fifteen decimals do not fit in `i64`; that many is enough for an example.
    let decimals = decimals.min(15);
    let unit = 10_i64.pow(decimals.into());
    locale.numbers.format(1_234 * unit + unit / 2, decimals)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dil değişince iki dosya türünün adı da değişmeli ve uzantılar aynı kalmalı.
    /// Üç dilin menü seçeneklerini karşılaştırır.\
    /// Changing the language should update both labels and keep the file extensions.
    /// Compare the menu options in all three languages.
    #[test]
    fn export_labels_follow_the_language() {
        let labels = [Locale::TURKISH, Locale::ENGLISH, Locale::ARABIC].map(|locale| {
            let words = Words::of(&locale);
            assert!(words.export_excel.contains(".xlsx"));
            assert!(words.export_pdf.contains(".pdf"));
            (words.export_excel, words.export_pdf)
        });
        for (index, (excel, pdf)) in labels.iter().enumerate() {
            for (other_excel, other_pdf) in &labels[..index] {
                assert_ne!(excel, other_excel);
                assert_ne!(pdf, other_pdf);
            }
        }
    }

    /// Karşılığı olmayan hata kullanıcıya boş veya kalıp olarak görünür. Her dilde her hata kodu
    /// sınır değeriyle yazdırılır; cümlenin dolu olduğuna ve sınırı söylediğine bakılır.
    /// An error without a sentence is shown to the user empty or as a pattern. Every error code is
    /// written with its limit in every language; the sentence is checked to be filled and to tell
    /// the limit.
    #[test]
    fn every_code_has_a_sentence_in_every_language() {
        let day = Date::new(2026, 12, 25).unwrap();
        for (id, messages) in Messages::ALL {
            for code in Code::ALL {
                let limit = match code {
                    Code::TooShort | Code::TooLong | Code::TooFew | Code::TooMany => {
                        Some(Limit::Length(3))
                    }
                    Code::FileTooLarge => Some(Limit::Bytes(5_242_880)),
                    Code::TooSmall | Code::TooLarge => Some(Limit::Number {
                        value: 3,
                        decimals: 0,
                    }),
                    Code::TooEarly | Code::TooLate => Some(Limit::Date(day)),
                    _ => None,
                };
                let error =
                    limit.map_or(Error::new(*code), |limit| Error::with_limit(*code, limit));
                let text = messages.text(&error, &Locale::ENGLISH).unwrap();
                assert!(
                    !text.is_empty() && !text.contains('{'),
                    "{id} {code:?}: {text}"
                );
                if limit.is_some() {
                    assert!(text.contains(['3', '5']), "{id} {code:?}: {text}");
                }
            }
        }
    }

    /// Cümledeki sınır, kullanıcının yazacağı biçimde olmalı; yoksa örneğe uyan yazı da reddedilir.
    /// Aynı sınır üç dilde yazdırılır ve tam cümle karşılaştırılır.
    /// The limit in the sentence must be in the style the user has to type; otherwise text that
    /// follows the example is refused too. The same limit is written in three languages and whole
    /// sentences are compared.
    #[test]
    fn limits_are_written_for_the_locale() {
        let error = Error::with_limit(
            Code::TooLarge,
            Limit::Number {
                value: 123_450,
                decimals: 2,
            },
        );
        for (messages, locale, sentence) in [
            (
                Messages::TURKISH,
                Locale::TURKISH,
                "1.234,50 veya daha küçük bir sayı yazın.",
            ),
            (
                Messages::ENGLISH,
                Locale::ENGLISH,
                "Enter 1,234.50 or a smaller number.",
            ),
            (
                Messages::ARABIC,
                Locale::ARABIC,
                "اكتب رقمًا لا يزيد على \u{2066}1,234.50\u{2069}.",
            ),
        ] {
            assert_eq!(messages.text(&error, &locale).unwrap(), sentence);
        }
        assert_eq!(
            Messages::TURKISH
                .text(&Error::new(Code::InvalidDate), &Locale::TURKISH)
                .unwrap(),
            "Tarihi 25.12.2026 biçiminde yazın."
        );
    }

    /// Saatin ve günün adı da cümlede dile uymalı. İngilizce saat hatası, tarih ve saat örneği,
    /// Türkçe ve Arapça gün adları yazdırılır.
    /// The time and the name of the day must fit the language in a sentence too. An English time
    /// error, a date and time example, and Turkish and Arabic day names are written.
    #[test]
    fn times_and_sizes_are_written_for_the_locale() {
        let time = Time::new(9, 0).unwrap();
        let early = Error::with_limit(Code::TooEarly, Limit::Time(time));
        let english = |error| Messages::ENGLISH.text(&error, &Locale::ENGLISH).unwrap();
        assert_eq!(english(early), "Enter 9:00 AM or later.");
        assert_eq!(
            english(Error::new(Code::InvalidDateTime)),
            "Enter the date and time like 12/25/2026 2:30 PM."
        );
        let day = Date::new(2026, 12, 25).unwrap();
        assert_eq!(CalendarWords::TURKISH.full_day(day), "25 Aralık 2026, Cuma");
        assert_eq!(CalendarWords::ARABIC.month(day), "ديسمبر 2026");
    }

    /// Okunamayan sayıda kullanıcı doğrusunun nasıl yazıldığını görmeli. Hata farklı kesir
    /// basamaklarıyla yazdırılır ve örnek sayının buna uyduğuna bakılır.
    /// With an unreadable number the user must see how to write it. The error is written with
    /// different decimals and the example number is seen to follow them.
    #[test]
    fn an_unreadable_number_shows_how_to_write_it() {
        let text = |decimals, messages: Messages, locale| {
            let error = Error::with_limit(Code::InvalidNumber, Limit::Decimals(decimals));
            messages.text(&error, &locale).unwrap()
        };
        assert_eq!(
            text(2, Messages::TURKISH, Locale::TURKISH),
            "Sayıyı 1.234,50 biçiminde yazın."
        );
        assert_eq!(
            text(0, Messages::TURKISH, Locale::TURKISH),
            "Sayıyı 1.234 biçiminde yazın."
        );
        assert_eq!(
            text(1, Messages::ENGLISH, Locale::ENGLISH),
            "Enter the number like 1,234.5."
        );
        assert!(text(18, Messages::ARABIC, Locale::ARABIC).contains("1,234.5"));
    }

    /// Uygulama hazır cümleyi değiştirebilmeli, kendi hatasına yanlış bir hazır cümle çıkmamalı.
    /// Bir cümle değiştirilir, uygulamanın kendi kodu ve hazır olmayan bir dil sorulur.
    /// An app must be able to change a ready sentence, and its own error must not get a wrong ready
    /// one. A sentence is changed, and a code of the app and a language that is not ready are asked
    /// for.
    #[test]
    fn an_app_changes_a_sentence_and_keeps_its_own_codes() {
        let own = Messages {
            required: "Boş bırakmayın.",
            ..Messages::TURKISH
        };
        let text = |code| own.text(&Error::new(code), &Locale::TURKISH);
        assert_eq!(text(Code::Required).unwrap(), "Boş bırakmayın.");
        assert_eq!(text(Code::Custom("taken")), None);
        let german = Locale {
            id: "de",
            ..Locale::TURKISH
        };
        assert_eq!(Messages::of(&german), &Messages::ENGLISH);
    }
}
