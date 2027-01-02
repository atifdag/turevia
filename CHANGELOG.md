# Değişiklik listesi

Tamamlanan işlerin kaydıdır. Her sürümde neyin değiştiğini ve kullananın ne yapması gerektiğini anlatır. En yeni sürüm üsttedir.

## Yayımlanmayanlar

### Eklenenler

- Para hesabı: `turevia-locale` paketinde `Money`. Toplama, çıkarma, adet ve yüzdeyle çarpma, bölme, eşit ve ağırlıklı paylara ayırma, kurla çevirme. Kuruş kaybolmaz, farklı para birimleri karışmaz; yuvarlama yolunu siz seçersiniz.
- IBAN: `IbanRule` kuralı ve `Field::iban` alanı. Yazarken dörderli kümelere ayrılır, uzunluğu ülkesine göre denetlenir. Numaranın tamamı görünsün diye bütün satırı kaplar; `wide` ile değişir.
- Türkiye için vergi numarası, plaka ve posta kodu, her ülke için kart numarası: `TaxNumberRule`, `PlateRule`, `PostalCodeRule`, `CardNumberRule` ve aynı adlı form alanları.
- İş günü ve vade hesabı: `turevia-locale` paketinde `WorkDays`. Hafta sonu ve tatiller kuruma göre belirlenir.
- Bir alanın bütün satırı kaplayıp kaplamadığını söyleyen `Kind::is_wide`.
- Tercihlerin saklanması: kullanıcının dili, teması ve görünümü sonraki açılışta gelir. Web'de `use_preferences`, masaüstünde `Preferences` ile `FileStore`, Android'de `rememberTureviaPreferences`, iPhone'da `TureviaPreferences`. Kendi saklama yerinizi `Store` veya telefonlarda `TureviaStore` ile verebilirsiniz.
- Android ve iPhone'da tabloya ad verilince sütunlar ve sayfa boyu saklanır.
- Form taslağı: yarım kalan form saklanır ve sonraki açılışta kullanıcıya sorulur; kapalı gelir. Parola, tek kullanımlık kod, kart numarası ve dosyalar saklanmaz; başka alanı `Field::private` ile dışarıda bırakırsınız. `remove_drafts` bütün taslakları siler.
- Yeni paket `turevia-config`: uygulamanın açılırken okuduğu ayarlar. Değer komut satırından, ortamdan, gizli bilgi hizmetinden veya ayar dosyasından gelir; eksik ve yanlış değerlerin hepsi birlikte, üç dilde söylenir. Örnek ayar dosyası kodla üretilir. Paket şimdilik depodan alınır; kılavuzda [Kurulum ayarları](doc/userbook/tr/config.md) sayfası anlatır.
- Yeni paket `turevia-log`: `tracing` satırlarına istek numarasını, kullanıcıyı, kurumu ve modülü ekler, gizli değerleri yıldızlar; düzey çalışırken modül başına değişir; ekrana, dönen dosyaya, veritabanına veya OpenTelemetry toplayıcısına yazar; veritabanındaki satırlar `LogSearch` ile aranır. Şimdilik depodan alınır; kılavuzda [Günlük tutmak](doc/userbook/tr/log.md) sayfası anlatır.
- Ortak hata türleri: `turevia-validation` paketinde `Fault`, `Kind` ve `Retry`. Her türün cümlesi üç dilde hazırdır. Dört ortamda sayfada `FaultView`, `Ui::fault` ve `TureviaFault`, bildirimde `Notice::fault` ve `notices.show`, formda `receive` ile gösterilir.
- Beklenmeyen hatada uygulama yerine hata ekranı ve hata kodu: web'de `catch_crashes`, masaüstünde `Crash::catch`, telefonlarda `TureviaCrashes`.
- Yeni paket `turevia-api`: sunucunun hata yanıtı, istek anahtarı ve cihazda oluşan hatanın sunucuya bildirilmesi. Şimdilik depodan alınır; kılavuzda [Hata yönetimi](doc/userbook/tr/faults.md) sayfası anlatır.
- Yeni paket `turevia-db`: tek tanımdan tablolar, yazı yazmadan kurulan sorgular, birlikte yapılan işler ve sürümlü tablo değişikliği. `turevia-postgres`, `turevia-sqlserver` ve `turevia-sqlite` paketleriyle üç veritabanında aynı sonucu verir. Şimdilik depodan alınır; kılavuzda [Veritabanı](doc/userbook/tr/database.md) sayfası anlatır.
- Yeni paket `turevia-testing`: kurallardan geçen uydurma veri, geçici veritabanı, sahte ileti kutusu, elle ilerletilen saat ve bellekte açılıp ekran okuyucunun gördüğüyle denetlenen masaüstü ekranı. Şimdilik depodan alınır; kılavuzda [Uygulamayı sınamak](doc/userbook/tr/testing.md) sayfası anlatır.
- Kayıtları sunucuda duran tablo: arama, filtre, sıralama ve sayfa değiştikçe yalnız açık sayfa istenir; bekleme, hata, “Yeniden dene” ve istenirse “Daha fazla göster” düğmesi hazır gelir. Ortak davranış `turevia-data` paketinde `Remote`, `Answer`, `Total` ve `Gather` ile; web'de `Records`, masaüstünde `TableView::remote` ve `ask_records`, telefonlarda `PhoneTable::from_server` ile kullanılır. Kılavuzda [Tabloyu ve formu sunucuya bağlamak](doc/userbook/tr/records.md) sayfası anlatır.
- Sunucudaki bütün kayıtları dışa aktarma: web'de `ExportRecords`, masaüstünde `all_records`, telefonlarda tablonun kendisini alan `TureviaExport`; rapor `Report::of_answer` ile hazırlanır.
- Yeni paketler `turevia-server` ve `turevia-axum`: tablonun sorusunu veritabanından yanıtlar, formu sunucuda yeniden denetler, yinelenen kayıt isteğini bir kez işler ve bunları Axum'a bağlar. Şimdilik depodan alınır.
- `turevia-api` paketinde `write_query`, `read_query`, `write_answer`, `read_answer`, `write_form` ve `read_form`; `turevia-form` paketinde `Form::take`.
- `turevia-db` paketinde `Filter::chosen`, `Filter::between`, `Filter::days` ve `Filter::search`: tablonun filtrelerini sorguya çevirir.
- `turevia-db` paketinde kurum ayrımı: `TenantTable` ile tanımlanan tabloya yalnız bir kurum adına açılan `TenantDb` ile ulaşılır, kurumu belli olmayan sorgu derlenmez. Kurumlar ortak tabloları paylaşır veya her birinin kendi veritabanı olur; uygulamanın kodu değişmez. Liste ve istek anahtarları da kurum adına çalışır. Kılavuzda [Kurumları ayırmak](doc/userbook/tr/tenants.md) sayfası anlatır.
- Yeni paket `turevia-audit`: kimin, neyi, ne zaman ve neyden neye değiştirdiğini değişiklikle aynı işte yazar; iz yazılamazsa değişiklik de geri alınır. Kayıtlar birbirine bağlıdır, sonradan silinen veya değiştirilen kayıt denetimde bulunur. Kılavuzda [Değişiklik izi](doc/userbook/tr/audit.md) sayfası anlatır. Şimdilik depodan alınır.
- `turevia-db` paketinde `Column::secret`: değeri izde görünmeyecek sütun. `Write::before` ve `Write::change` bir yazmanın kayıtta neyi değiştireceğini söyler.
- Yeni paket `turevia-settings`: uygulamanın çalışırken değişen ayarları. Her ayar kodda bir kez tanımlanır; değeri kurumdan, yoksa sistemden, o da yoksa varsayılandan okunur, sistem kurumlara sınır çizer, formu tanımdan kendiliğinden çıkar ve her değişikliğin izi tutulur. Kılavuzda [Ayarlar](doc/userbook/tr/settings.md) sayfası anlatır. Şimdilik depodan alınır.
- `turevia-db` paketinde şifreli sütun: `Column::sealed` ile işaretlenen değer veritabanında şifreli durur, `matched` ile tam eşleşmeyle aranır ve tek olabilir. Anahtarı `Keyring` tutar; `Schema::reseal` ve `Tenants::reseal` eski değerleri yeni anahtara geçirir.
- Yeni paket `turevia-privacy`: kişisel diye işaretlenen sütunlar üzerinden bir kişinin bütün verisini dışa verir ve siler, açık rızayı metnin sürümüyle kaydeder. Silinen değerler izden de gider, iz bozulmaz. Kılavuzda [Şifreli alan ve kişisel veri](doc/userbook/tr/privacy.md) sayfası anlatır. Şimdilik depodan alınır; şifreleme henüz bağımsız gözden geçirilmedi.
- Yeni paket `turevia-account`: hesap, kurum üyeliği, parolayla giriş, deneme sınırı ve oturum. İkinci adım doğrulama uygulaması, SMS veya e-posta koduyla; davet ve parola yenileme tek kullanımlık bağlantıyla yapılır. Giriş kurallarını sistem koyar, kurum yalnız sıkılaştırır; uygulama kurum dizini gibi kendi yöntemini ekler. Microsoft, Google ve OpenID Connect konuşan öteki hizmetlerle girilir; sistemin ve her kurumun kendi hizmetleri olabilir. Her yöntem ayrı özellikle (`password`, `authenticator`, `codes`, `external`) açılır. Kılavuzda [Hesap ve giriş](doc/userbook/tr/account.md) sayfası anlatır. Henüz bağımsız gözden geçirilmedi; şimdilik depodan alınır.
- `turevia-axum` paketinde hazır giriş yolları: `Gate` girişi, ikinci adımı, kurum seçmeyi, yenilemeyi, açık oturumları, parola yenilemeyi, daveti ve dış hizmetten dönüşü karşılar; `Signed` her istekte oturumu bulur. Tarayıcıda anahtarlar sayfadaki kodun okuyamadığı çerezde durur ve başka sitenin isteği geri çevrilir, telefonda yanıtın içinde gelir. Yazıları `turevia-api` paketinde `SignInStep`, `SessionInfo`, `Returned` ve `Fields` taşır. Yöntemler `password`, `authenticator`, `codes` ve `external` özellikleriyle açılır.
- Yeni paket `turevia-access`: modüller, izinler, roller, birimler ve menü kodda bir kez bildirilir, kimin neyi yapabileceğine sunucuda tek yerde karar verilir. Karar yazımla aynı işte yeniden verilir; rolü az önce alınan kişi yazamaz. İzin kişinin kendi kayıtlarına veya birimine daraltılabilir, kaydın sahibi onu başkasına açabilir. Kimse kendinde olmayan izni veremez. Şimdilik depodan alınır.
- `turevia-access` paketinde `OwnAccess`: ekranın, kişinin yapamayacağı işin düğmesini ve menü satırını gizlemesi için izinleri ve menüsü. `Book`: modül, rol, üye, birim ve menü ekranlarının kayıtları ve formları; ekran ile sunucu aynı formu kurar.
- `turevia-axum` paketinde `access` özelliğiyle hazır yetki yolları: `AccessRoutes` kişinin izinlerini verir ve yönetim ekranlarının isteklerini karşılar.
- `turevia-db` paketinde `Column::is_in`: değeri başka tablonun kayıtlarında geçenleri getiren koşul; `Schema::after`: tabloları başka takımın tablolarına bağlanan takım.
- `turevia-account` paketinde `Accounts::accepted_by`: davet kabul edilince uygulamanın yapacağı iş. `Accounts::invite` artık davetin numarasını verir. `Accounts::some` numaraları bilinen hesapları getirir.
- `turevia-account` paketinde hesapların adlarını veren `Accounts::names` ve oturumun “açık kalsın” seçimini taşıyan `Opened::stay`.
- `turevia-db` paketinde numaraları bilinen kurumları veren `Tenants::some` ve hatanın bekleme süresini taşıyan `Error::wait`.
- `wrong_sign_in` hata türü ile `leaked_password` ve `wrong_one_time_code` hata kodları. Cümleleri kendi dilinizde yazıyorsanız `fault_wrong_sign_in`, `leaked_password` ve `wrong_one_time_code` sözlerini de ekleyin.
- Web'de girişin sonraki adımları: doğrulama kodu (`CodeForm`), kurum seçme (`TenantChoice`), karekodla doğrulama uygulaması kurma (`AuthenticatorSetup`), yeni parola (`NewPasswordForm`), davet (`InvitationForm`) ve açık oturumlar (`DeviceList`). `use_renewal` oturumu süresi dolmadan yeniler; açık sekmeler sırayla yeniler.
- Masaüstünde ve telefonlarda girişin sonraki adımları: doğrulama kodu, kurum seçme, karekodla doğrulama uygulaması kurma, parola yenileme, yeni parola, davet ve açık oturumlar. Masaüstünde web'dekilerle aynı adları taşır (`CodeForm`, `TenantChoice`, `AuthenticatorSetup`, `ResetForm`, `NewPasswordForm`, `InvitationForm`, `DeviceList`), telefonlarda `TureviaCodeCard`, `TureviaTenantChoice`, `TureviaAuthenticatorSetup`, `TureviaResetCard`, `TureviaNewPasswordCard`, `TureviaInvitationCard` ve `TureviaDevices`. Karekodu masaüstünde `Ui::qr_code`, telefonlarda `TureviaQrCode` çizer.
- Oturumu süresi dolmadan yenileyen parçalar: masaüstünde `Renewal` ile `session_clock`, telefonlarda `TureviaSession`. Anahtarlar işletim sisteminin şifreli kasasında durur: masaüstünde `vault` özelliğiyle gelen `Vault`, telefonlarda `TureviaVault`.
- Bu kartların formları ve yazıları `turevia-screens` paketindedir: `sign_in_form`, `code_form`, `reset_form`, `new_password_form`, `invitation_form`. Telefonlar sunucunun yanıtlarını `read_sign_in`, `read_open_sessions` ve `read_fields` ile okur, isteği `write_fields` ile yazar.
- `turevia-locale` paketinde `DateTime::from_unix`: 1970'ten bu yana geçen milisaniyeyi gün ve saate çevirir. Masaüstünde `Row::top` satırın öğelerini üstten hizalar.
- `turevia-screens` paketinde karekod çizen `QrCode`, açık oturumun satırı `SignedDevice` ve tarayıcının adını okunur yapan `device_name`; web'de `QrCodeView`. `turevia-shell` paketinde `renew_after` ve `renew_again_after`.
- `turevia-messages` paketinde girişin sonraki adımlarının, açık oturumların ve hesap olaylarının sözleri; hatayı tek cümleyle anlatan `Words::reason`. Değişiklik izi hesap olaylarını, alanlarını ve nedenlerini kullanıcının diliyle yazar. Sözleri kendi dilinizde yazıyorsanız yeni sözleri de ekleyin.
- Akıllı telefon simgesi.
- Gizli ayar: `Setting::secret` ile tanımlanan parola veya hizmet anahtarı şifreli durur; ekranda, izde ve günlükte görünmez.
- Gizli ayarın ve silinen kişisel verinin sözleri (`secret_saved`, `secret_missing`, `erased_value`, `action_erased`, `did_erase`). Cümleleri kendi dilinizde yazıyorsanız bunları da ekleyin.
- Hazır değişiklik listesi: kişiye, işleme, bölüme, kayda ve güne göre süzülür, her satırda alanların eski ve yeni değeri görünür; bir kaydın sayfasında yalnız o kaydın geçmişini gösterir. Web'de ve masaüstünde `HistoryView`, telefonlarda `TureviaHistory`. `turevia-audit` paketinde `History`, sunucu için `LISTED` ve `name_rows`; veritabanı bölümü artık `database` özelliğiyle açılır.
- Hazır ayar ekranı: modüllere ayrılmış ayarlar, değerin nereden geldiği, kendi değerini bırakma ve kurumlara sınır çizme düğmeleri. Web'de ve masaüstünde `SettingsView`, telefonlarda `TureviaSettings`. `turevia-settings` paketinde `Current::groups`, `limit_form` ve `limits`; iz listesinde ayarların okunur yazısı için `Settings::history_text`.
- `turevia-db` paketinde `Zone`: bir bölgenin saati. `Listing::zone` ile sunucudaki liste o bölgenin gününe göre süzülür.
- Gün ve saat sütunu (`Column::date_time`) günle süzülebilir; `ColumnKind::is_day` eklendi.
- Filtre çubuğu arama kutusu olmadan kullanılabilir: web'de, Android'de ve iPhone'da `search`, masaüstünde `without_search`.
- Sekiz simge: `Icon::Card`, `Contacts`, `Link`, `Money`, `Restaurant`, `Shield`, `SignOut` ve `Users`. Simge adlarını tek tek eşleştiren kodunuz varsa bunları da ekleyin.
- Menüde basılamayan başlık ve satırın altında küçük yazı: web'de ve masaüstünde `MenuItem::heading` ile `detail`, telefonlarda `TureviaMenuItem.heading` ve `detail`. Hesap menüsünün üstüne kişinin adı ve adresi yazılabilir.
- Kayıtlarını SQLite'ta tutan örnek: `src/examples/records`.
- İz ve ayar ekranlarının sözleri (`who`, `when`, `action`, `subject`, `did_change`, `from_default`, `tenant_limit` ve ötekiler). Cümleleri kendi dilinizde yazıyorsanız `turevia-messages` paketindeki `words` dosyasının yeni satırlarını ekleyin.
- `export_cut` sözü: dışa aktarma sınırı aşılınca görünür. Cümleleri kendi dilinizde yazıyorsanız bunu da ekleyin.
- `in_use` hata türü: başka kayıtların kullandığı, bu yüzden silinemeyen kayıt. Cümleleri kendi dilinizde yazıyorsanız `fault_in_use` sözünü de ekleyin.
- `turevia-locale` paketinde `folded` ve `SortKey::text`: veritabanında aranacak ve sıralanacak yazıyı hazırlar.
- `not_accepted` hata kodu: sunucunun kabul etmediği, nedeni tanınmayan alan. Hata cümlelerini kendi dilinizde yazıyorsanız bunu ve `fault_…`, `reopen` sözlerini de dosyanıza ekleyin.
- Yer tutuculu yazıya `String` de verilebilir.
- Kılavuzda [Tercihler ve taslaklar](doc/userbook/tr/store.md) sayfası.
- Tek kullanımlık kod: `OneTimeCodeRule` kuralı ve `Field::one_time_code` alanı. Telefon ve tarayıcı, SMS'le gelen kodu önerir.
- Doğrulama uygulamasının kodu: `AuthenticatorKey` kodu sunucuda hesaplar ve denetler, karekoda konacak bağlantıyı verir. Bu parça henüz bağımsız gözden geçirilmedi.
- `invalid_iban`, `invalid_tax_number`, `invalid_plate`, `invalid_postal_code`, `invalid_card_number` ve `invalid_one_time_code` hata kodları. Hata cümlelerini kendi dilinizde yazıyorsanız bunları da dosyanıza ekleyin.
- `Keyboard` ve telefonlardaki `FieldKeyboard` türüne `Capitals` ile `Code`. Kotlin'de veya Swift'te `FieldKeyboard` değerlerini tek tek ele alıyorsanız bu ikisini de ekleyin.

### Değişenler

- Formun okunmuş değerleri (`Values`) hata ayıklama yazımında (`{:?}`) yalnız alan adlarını gösterir; kullanıcının yazdığı günlüğe düşmez.

### Düzeltilenler

- Masaüstü paketi `gpu` açılmadan da derlenir; o zaman ekranı işlemci çizer. Iced'in `tiny-skia` özelliğini ayrıca açmanız gerekmez.
- iPhone'da form penceresi gibi kayan bir bölümdeki açma düğmesinin sağ kenarı kesik çizilmez.
- Web'de “sayfaya geç” bağlantısı adresi değiştirmez; yolunu `#/…` ile yazan uygulamada başka sayfaya geçilmez.
- Web'de üst çubuktaki ve giriş ekranındaki geniş amblem kareye sıkıştırılmaz: yüksekliği sabittir, eni kendi biçiminden gelir.

## 0.1.4

Bütün paketler aynı sürüme geçer. Birini güncelliyorsanız ötekileri de 0.1.4 yapın.

### Eklenenler

- Kullanım kitabında [sıfırdan başlama sayfası](doc/userbook/tr/start.md): boş klasörden web sayfası, masaüstü, Android ve iPhone uygulaması kurmak. Komutlar, kodun tamamı ve kodun içindeki açıklamalar üç dilde de vardır.
- Kullanım kitabının bütün kod örneklerinde, sayfanın dilinde yazılmış açıklamalar.

### Düzeltilenler

- Masaüstünde yazı kutularında Arapça gibi sağdan sola yazının imleci yanlış harfte duruyor, seçimin zemini görünmüyor veya yanlış yerde çiziliyordu. Tek satırlık kutuda sol ve sağ ok da ters yöne gidiyordu.
- Masaüstünde sağdan sola dilde uzun metin kutusundaki Latin satırlar sola dayanıyordu; artık sağa dayanır.

## 0.1.3

Bütün paketler aynı sürüme geçer. Birini güncelliyorsanız ötekileri de 0.1.3 yapın.

### Eklenenler

- Masaüstünde yazı kutularının sağ tık menüsü: kes, kopyala, yapıştır ve tümünü seç. Tek satırlık kutuda, uzun metinde, parolada, kod ve konsol kutusunda kendiliğinden bulunur; menü tuşu ve Shift+F10 ile de açılır. Kutuyu `ContextMenu` ile sardıysanız kutunun üstünde artık bu menü açılır.
- Masaüstünde `Naming::compact`: yazı ve seçim kutusu düğmelerle aynı boyda, 36 piksel çizilir.
- Masaüstünde `Part` ile sarılan öğenin durumu verilebilir: `selected`, `checked`, `expanded`, `value`, `level` ve `disabled`. Ekran okuyucunun yazdığı `on_write` ile alınır; yazı kutuları bunu kendisi alır.
- Kilitli ve kilidi açık simgeleri: `Icon::Lock` ve `Icon::Unlock`.
- `cut` ve `paste` sözleri. Kendi dilinizi eklediyseniz karşılıklarını dosyanıza yazın.

### Düzeltilenler

- Masaüstünde `bare` verilen onay kutusu ve açma kapama, etiketini yine de yazıyordu.
- Masaüstünde açık seçim listesinde Home ve End ilk ve son seçeneğe gitmiyordu.
- Masaüstünde kilitli tek satırlık yazı kutusu klavyeyle yine de değişiyor, değiştirilemediği ekran okuyucuya bildirilmiyordu.
- Masaüstünde düğme, ortak ölçüden 2 piksel alçak çiziliyordu; artık 36 pikseldir.

## 0.1.2

Bütün paketler aynı sürüme geçer. Birini güncelliyorsanız ötekileri de 0.1.2 yapın.

### Eklenenler

- Açılan seçim listesinin başındaki boş satır web, masaüstü, Android ve iPhone'da kapatılabilir, “Seçin” yerine kendi metniniz yazılabilir: web ve masaüstünde `empty_row` ve `empty_text`, Android ve iPhone'da `emptyRow` ve `emptyText`. İkisi hem `Select` kutusunda hem form alanında bulunur. Verilmezse liste eskisi gibi çalışır.

### Değişenler

- Onay akışındaki adım türü ve geri dönüş listesi ile notların etiket süzgecinde işe yaramayan “Seçin” satırı kalktı.
- Web'de dar ekranda üst çubuğun `tools` bölümündeki simgeli düğmenin yalnız simgesi görünür, adı ekran okuyucuda okunur.

### Düzeltilenler

- Web parçalarının kendi ölçü ve renkleri ile PDF için yazdırılan tablonun biçimi, `style-src 'self'` diyen güvenlik politikasında uygulanmıyordu.
- Web'de uzun metin kutusunda kayan satır etiketin altına giriyordu.
- Web'de telefon genişliğinde üst çubuğa eklenen rozet yanındaki düğmeye yapışıyordu.

## 0.1.1

Bütün paketler aynı sürüme geçer. Birini güncelliyorsanız ötekileri de 0.1.1 yapın.

### Değişenler

- Web, masaüstü, Android ve iPhone uygulamalarında dışa aktarma seçenekleri seçili dilde görünür. Kendi çevirinizi kullanıyorsanız `export_excel` ve `export_pdf` başlıklarını ekleyin.
- `turevia-locale`: `ParseDateError` ve `ParseTimeError` yazıya çevrilince Türkçe cümle yerine `invalid_date` ve `invalid_time` kısa kodunu verir. `DateTime` okunamayınca `ParseTimeError` yerine yeni `ParseDateTimeError` döner; kodu `invalid_date_time`, tarih de saat de yanlış olsa aynıdır. `DateTime` okuyan kodunuzda hata türünün adını değiştirin. Kullanıcıya göstereceğiniz cümleyi çeviri dosyanızdan seçin.
- Paketlerin belgeleri ne işe yaradıklarını, bölümlerini ve çalışan örnekleri Türkçe ve İngilizce anlatır. Seçim sayısının ve dosyanın `Rule` ile değil doğrudan `check` ile denetlendiği düzeltildi.

## 0.1.0

İlk sürüm: web, Windows, macOS, Linux, Android ve iPhone için aynı kurallarla çalışan arayüz parçaları. Türkçe, İngilizce ve Arapça hazır gelir. Başlangıç için [kullanım kitabına](doc/userbook/tr/index.md), sistem koşulları için [platformlar belgesine](doc/devbook/platforms.md) bakın.

### Eklenenler

- `turevia-locale`: Türkçe, İngilizce ve Arapçanın yönü, sayı, para, tarih ve saat yazımı; takvim hesabı; I, ı, İ ve i harflerini ayırmayan arama; dilin alfabesine göre sıralama. Uygulama kendi dilini ekleyebilir.
- `turevia-validation`: metin, e-posta, telefon, T.C. kimlik numarası, sayı, para, tarih, saat ve renk kuralları; seçim sayısı, dosya boyutu ve türü denetimi. Alana girince, yazarken ve alandan çıkınca yazıyı düzenler, imlecin yerini korur; sayı ve tarihi Türkçe, İngilizce, Arapça veya uygulamanın verdiği yazımla okur.
- `turevia-messages`: Türkçe, İngilizce ve Arapça hazır hata cümleleri ve “Kaydet”, “Vazgeç”, “Bugün” gibi ortak sözler, ay ve gün adları. Yazılar her dil için bir Fluent (`.ftl`) dosyasındadır; uygulama onları değiştirebilir, kendi yazılarını ve yeni dil ekleyebilir. Sayıya göre değişen cümleler desteklenir.
- `turevia-form`: metinden dosyaya 18 türde alanın değeri ve hatası; ne zaman hata görüneceği, gönderme, sunucudan dönen hata, adımlar ve kaydedilmemiş değişiklik. Açılan liste, takvim ve sürgünün klavye davranışı. Ekran kütüphanesi bilmez.
- `turevia-data`: tablonun aranması, süzülmesi, birden çok sütuna göre sıralanması, sayfaları, satır seçimi ve sütun ayarları; sunucudan sayfa sayfa gelen kayıtlar için sorgu; altı grafik türünün ölçüleri, değişim yüzdesi ve eğilim çizgisi; ağaç, konum yolu, pano ve yerinde düzenlenen hesap tablosu.
- `turevia-export`: tablonun ve hesap tablosunun gerçek değerlerle Excel dosyasına yazılması; yazdırılacak rapor ve onun web ile masaüstünde ortak sayfası.
- `turevia-shell`: gezinme menüsü, menüler, komut paleti, kısayollar ve paneller; bildirimlerin sırası.
- `turevia-screens`: iş panosu, takvim, akış, onay akışı, sohbet, e-posta, not, kayan kartlar, kod düzenleyicisi, konsol ve günlüğün davranışı.
- `turevia-theme`: açık ve koyu hâlleriyle Turevia, Bahar, Yaz, Güz ve Kış temaları, ölçüler ve 61 simge, grafik serilerinin renkleri. Uygulamanın temasının okunurluğunu denetler; CSS, Kotlin ve Swift karşılıklarını üretir.
- `turevia-fonts`: temaların yazı tipleri, TTF ve WOFF2: Turevia Sans ve Turevia Serif. İkisinde de Latin ve Arapça harfler, eşit genişlikte rakamlar ve ₺ vardır; `cargo xtask fonts` onları açık lisanslı kaynaklardan üretir.
- `turevia-web`: Leptos ile düğme, simgeli düğme, yan yana seçim düğmesi, ipucu, kart, cam çubuk, ayırma çizgisi, kaydırma alanı ve simge; etiketi içinde duran kutularıyla ve sütunlu yerleşimiyle form, bütün alan türlerinin kutuları, aranan liste, takvim, saat listesi, aranan ve sıralanan iki liste arasında taşıma, dosya seçme, adımlar ve bilgi listesi; bildirim, uyarı şeridi, pencere, onay penceresi, ilerleme çizgisi, yükleniyor yazısı, taslak, rozetler ve boş liste açıklaması; tablo, filtre çubuğu, grafikler, özet kartı, ağaç, konum yolu, özet panosu, hesap tablosu, dışa aktarma menüsü ve pencere açan düğme; gezinme menülü uygulama çerçevesi, komut paleti, menüler, üst çubuk için hazır dil ve tema menüsü, sekmeler, paneller ve ayarlar; giriş, kayıt, parola yenileme, açılış, hakkında ve tanıtım ekranları; iş panosu, takvim, akış, sohbet, e-posta, notlar, kayan kartlar, kişi kartı ve etiketler. Telefon genişliğinde tablo liste olur, dokunma alanları büyür. Aynı kaynak sunucuda ve tarayıcıda çizilir.
- Web tanıtım sayfasının arkasında sessiz video dönebilir. Köşedeki düğme onu kapatır; az hareket isteyen kullanıcıya video inmez, ilk karesi görünür.
- Web iş panosunda kartlar sorumluların resimleriyle ve aramayla süzülür; kartta numara, öncelik, biten adım ve yorum sayısı görünür. Akışta kişi, ilgili kayıt, değişen değerler ve yorum yer alır; eski kayıtlar düğmeyle gelir.
- Web'de belgenin geçeceği onay, imza, inceleme ve bilgilendirme noktaları çizim üstünde düzenlenir: `FlowEditor`. Kuralları `turevia-screens` paketindeki `Flow` taşır; süren akışta geçilen noktalar kilitlidir.
- Yaz, Güz ve Kış temalarının web zemininde küçük mevsim çizimleri durur; `Theme::motifs` ile değiştirilir veya kaldırılır. Bahar'da menüsü olmayan sayfaların zeminini pembe çiçekli bir fotoğraf kaplar; uygulama `output::picture` ile istediği temaya kendi fotoğrafını verebilir.
- Web'deki beş temaya ayrı üst çubuk ve menü çizimleri eklendi; menüdeki çizim `Theme::scene`, çubuğun renkleri ve çizimi `Theme::bar` ile değiştirilir. Komut araması geniş ekranda kısayoluyla görünür. Ana sekmeler tema rengini taşır, alt sekmeler içerikle birleşir.
- Müşteriler ekranına müşteri grupları, adresler ve iletişim kişileri sekmeleri eklendi. Tablo araçları ve sabit Ayarlar satırı düzenlendi.
- `turevia-desktop`: Iced ile aynı parçalar; Tab ile gezinme, ekran okuyucu bağı, yazı boyutu ve hareket ayarları, Windows 11 ve macOS'te cam zemin. Formun bütün kutuları, aranan ve çoklu seçim listeleri, takvim, saat listesi, renk penceresi, iki liste arasında taşıma, dosya bırakma alanı, adımlar ve bilgi listesi; bildirimler, uyarı şeridi, pencere, onay penceresi, ilerleme çizgisi, bekleme parçaları, rozetler ve boş liste açıklaması; altı türde grafik ve özet kartı; menü, ağaç ve konum yolu; tablo, filtre çubuğu ve silme penceresi; özet panosu; hesap tablosu ve dışa aktarma menüsü; kendi pencere başlığını çizen, gezinme menülü uygulama çerçevesi, komut paleti, ikili düğme, sağ tık menüsü, dil ve görünüm menüleri, sekmeler, açılıp kapanan bölüm, paneller ve kısayollar; giriş, açılış, ayarlar ve hakkında ekranları; hepsi klavyeyle, ekran okuyucuyla ve sağdan sola dilde çalışır.
- Masaüstünde hazır ekranlar: iş panosu, takvim, akış, onay akışı, sohbet, e-posta, notlar, kişiler ve kayan kartlar. Yalnız masaüstünde ayrıca satır numaralı ve renkli kod düzenleyicisi, konsol ve günlük listesi bulunur.
- Android ve iPhone'da hazır ekranlar: iş panosu, takvim, akış, onay akışı, sohbet, e-posta, notlar, kişiler ve kayan kartlar. Pano kartı basılı tutularak sürüklenir; geniş ekranda liste ile açılan yan yana durur.
- Web örnek uygulamasına aramalı yardım, bize yazın formu ve satır satır girilen satış teklifi eklendi.
- Bildirimlerin yeri, dolu, çerçeveli veya yumuşak görünüşü ve kapatma düğmesi dört platformda seçilir.
- Kayan kartlar istenirse genişliğe sığdığı kadar yan yana durur ve kendiliğinden geçer; bir düğme durdurur. Web renk seçicisi hazır renkleri de gösterir.
- Android: Jetpack Compose ile aynı parçalar. Formun bütün kutuları, aranan listeler, iki liste arasında taşıma, sistemin takvimi, saati ve dosya penceresi, renk penceresi, adımlar ve bilgi listesi; bildirimler, uyarı şeridi, pencere, onay penceresi, ilerleme çizgisi, bekleme parçaları, rozetler ve boş liste açıklaması; altı türde grafik ve özet kartı; aranan, süzülen, sıralanan ve sayfalara bölünen kayıt listesi, ağaç ve konum yolu, hücre hücre düzenlenen hesap tablosu, Excel ve PDF'e dışa aktarma; gezinme menüsü veya alt çubuğuyla uygulama çerçevesi, menüler, ikili düğme, basılı tutunca açılan menü, sekmeler, açılıp kapanan bölüm, giriş, açılış, ayarlar ve hakkında ekranları; yazılanlar ve bildirimler ekran döndürülünce kalır. Kurallar, hazır sözler ve uygulamanın çeviri dosyaları `turevia-mobile` köprüsüyle Rust'tan gelir; `tools/phone` Kotlin kodunu, temaları ve kitaplığı tek komutla hazırlar.
- iPhone: SwiftUI ile aynı parçalar. Formun bütün kutuları, aranan listeler, sistemin takvimi, saati, renk ve dosya penceresi, adımlar ve bilgi listesi; bildirimler, uyarı şeridi, pencere, onay penceresi, ilerleme çizgisi, bekleme parçaları, rozetler ve boş liste açıklaması; altı türde grafik ve özet kartı; aranan, süzülen, sıralanan ve sayfalara bölünen kayıt listesi, ağaç ve konum yolu, hücre hücre düzenlenen hesap tablosu, Excel ve PDF'e dışa aktarma; gezinme menüsü veya alt çubuğuyla uygulama çerçevesi, menüler, ikili düğme, basılı tutunca açılan menü, sekmeler, açılıp kapanan bölüm, giriş, açılış, ayarlar ve hakkında ekranları. Kuralları ve sözleri Android'le aynı köprüden alır.
- Arayüz, uygulama dil vermezse işletim sisteminin veya tarayıcının dilinde açılır; o dil hazır değilse İngilizce kullanılır.
- `examples/gallery`: örnek uygulamanın web, masaüstü, Android ve iPhone sürümleri. Web sürümünde profil sayfası ile müşteri, aday, fırsat, görüşme ve kampanya ekranları, belge ekleyip onay akışı başlatma ve süren akışlar da bulunur.
- `turevia`: her paketi kendi adındaki özellikle açan giriş paketi.
- `cargo xtask demo web|desktop|android|ios`: örnek uygulamayı tek komutla derleyip çalıştırır.
- `gpu` özelliği: masaüstünde ekranı ekran kartı çizer; program yalnız hedef sistemin sürücülerini taşır (Windows'ta Vulkan ve DirectX 12, macOS'te Metal, Linux'ta Vulkan ve OpenGL). Kart kullanılamazsa işlemci çizer.
- `cargo xtask build web`: örnek uygulamanın sunucu istemeyen, yayımlanacak web sayfasını derler.
- `cargo xtask build desktop`: dağıtılacak masaüstü programını bulunulan sistem için derler.
- `cargo xtask book`: üç dildeki kullanım kitabını mdBook ile derler; içindekiler, arama ve sağdan sola Arapça ile tarayıcıda açar.
- `cargo xtask shots web|android`: örnek uygulamanın görüntülerini alır; web'de beş genişlikte, Android'de verilen adımları yaparak.
- `cargo xtask tools`: Windows, Ubuntu ve macOS'ta hangi bölümün çalışılabileceğini ve eksik araçları gösterir.
- `tools/browser`: örnek uygulamayı Playwright ile Chrome, Firefox ve WebKit'te baştan sona sınar.
- `cargo xtask check`: biçim, uyarı, test, kitap, özellik, lisans ve belge kurallarının denetimi.
- Üç dilde kullanım kitabının dil, görünüm, doğrulama, form, veri, uygulama çerçevesi, hazır ekranlar, web, masaüstü, Android ve iPhone sayfaları. Yeni sayfanın örnekleri testlere kendiliğinden girer.
- `Theme::glass_cover`: masaüstünde camın örtücülüğünü temanın kendi renklerinden bulur. Uygulamanın yazdığı tema da kendi değerini alır.
- `Ui::on_glass`: doğrudan camın üstünde duran yazılar için görünüm; ikincil yazı orada ana yazının rengini alır.
- Çerçevenin bölgelerine değişmeyen kimlik verildi: `Region` ile `title-bar`, `navigation`, `workspace`, `details`, `bottom`, `status-bar`. Ekran okuyucuya, web'de `data-region` özelliğine ve komut aramasına aynı kimlik gider.
- Web'de ve masaüstünde `AppFrame` ayrıntı paneli ile alt panel taşır: `details` ve `bottom`. Web'de panel `FramePane` ile verilir. Örnek uygulamada Veri sayfasında görünür.
- `FrameLayout` ve `Room`: gezinme, ayrıntı ve alt panelin ortak kuralları. Üçü de üst çubuktaki düğmesiyle, kısayoluyla ve aramadan gösterilip gizlenir, kendi düğmesiyle incelir, kenarından boyutlanır, içeri çekilince önce incelir sonra kapanır. Kısayollar Ctrl+B, Ctrl+Alt+B ve Ctrl+J.
- Paneller kısa bir kaymayla açılıp kapanır; masaüstünde ekran kartı kullanılıyorsa hareketi o çizer. Sistemde hareket azaltılmışsa kayma olmaz.
- `Panel::NAVIGATION`, `Panel::DETAILS` ve `Panel::BOTTOM` olağan ölçüleri verir; `with_strip` paneli ince şeride indirilebilir yapar.
- Sade tema (`Theme::PLAIN`): boyalı çubuğu, manzarası ve deseni yoktur; işletim sisteminin yazı tipini ve vurgu rengini kullanır. Masaüstünde vurgu rengini `settings` verir, `Theme::with_accent` okunur hâle getirip uygular.
- `Icon::PanelStart`, `Icon::PanelEnd` ve `Icon::PanelBottom`: panel düğmelerinin simgeleri; web, masaüstü, Android ve iPhone'da.
- `Icon::Building`: kurum simgesi; web, masaüstü, Android ve iPhone'da.
- Masaüstünde `AppFrame::switcher`: üst çubukta adın yanında, aramanın önünde duran seçim menüsü; kurum, şube veya çalışma alanı seçtirir. Yeri yetmezse yalnız simgesi kalır.
- Web'de `AppFrame` için `switcher`, `Button` için `end_icon`; seçim menüsü masaüstündekiyle aynı yerde durur.
- Web ve masaüstü örnek uygulamalarına kurum menüsü eklendi.
- Kitaptaki örneklerde ekranda görünen sabit etiketler kaldırıldı; örnekler yazıyı seçili dilden, örnek uygulamanın yazı takımından alıyor.
- Kaynak koddaki açıklama örneklerinde ve geliştirme belgelerindeki örneklerde de sabit etiket kalmadı; yazılar hazır sözlerden ve seçili dilden alınıyor.

### Değişenler

- Web'de ve masaüstünde sekmeler sadeleşti: seçili ana sekme dolu kutu yerine altındaki çizgiyle, alt sekme hafif zeminle belli olur. Sekmenin içeriği artık çerçeveli bir kutuda değil, doğrudan çalışma alanında durur; içeriğinizin zemine gerek duyan parçalarını `Card` içine koyun. Android'de ana sekmeleri sistemin kendi sekme parçası çizer, iPhone'da sekmeler sistemin seçim çubuğu gibi görünür; ikisinde de içerik çerçevesizdir.
- Masaüstünde ayar satırının seçimi 320 yerine en çok 360 piksel yer kaplar.
- Web'de ve masaüstünde üst çubuktakiler alttaki bölgelere hizalanır ve panellerle birlikte kayar. Yer azaldıkça önce yazılar gizlenir, düğmeler kalır; telefon kadar dar yerde panel düğmeleri de gizlenir ve paneller komut aramasından açılır.
- Web'de `MenuButton`, masaüstündeki gibi yazısının sonunda ok gösterir. Üst çubukta panel düğmeleri ve araçlar iki ayrı grupta durur.
- `NavWidth` kaldırıldı. Masaüstünde `nav_width` yerine `navigation(Panel, ...)` kullanın; Ctrl+B artık üç hâl arasında dönmez, gezinme panelini gösterir veya gizler.
- Sade tema `Theme::ALL` listesinin ilk sırasındadır; web'de seçim yapılmamışsa o görünür. Eski görünüşü korumak için listede kendi temanızı başa yazın.
- `Theme::bar` artık `Option<Bar>`; kendi temanızda çubuğu `Some(Bar { .. })` ile verin. Yeni `follows_accent` alanı ana rengin sistemden gelip gelmediğini söyler.
- Gezinme menüsünün ekrandaki ve ekran okuyucudaki adı “Gezinme paneli” oldu.
- Masaüstünde cam belirginleşti. Pencere zemini artık sabit yüzde 80 değil, temanın izin verdiği kadar örter: ana yazının her görüntünün önünde okunduğu en düşük değer, hazır temalarda yüzde 58 ile 62 arası. Durum çubuğu pencerenin camında durur. Doğrudan camda duran ikincil yazılarınızı `Ui::on_glass` ile yazın.
- Masaüstünde gezinme paneline yuvarlak çerçeve ve kendi tema zemini verildi. Cam açıkken panel hafifçe saydamdır. Alttaki sabit yerler ince bir çizgiyle ayrılır ve daha alçak satırlarda durur.
- Masaüstünde `AppFrame` çalışma alanını kendi opak zemininde ve yuvarlak çerçevede gösterir. Sayfa başlığını ve sekmeleri artık `Ui::on_glass` ile yazmanız gerekmez.
- Windows'ta arkada kalan pencere camını korur. Bunun için `glass` işlevini pencereden ayrılınca da çağırın.
- `gpu` özelliği Iced'in `web-colors` özelliğini açar: ekran kartı yarı saydam renkleri web'deki ve işlemcinin çizdiği gibi karıştırır. Yarı saydam renklerin ve yazının tonu biraz değişir.
- Masaüstünde üst çubuktaki tema çizimi, yarısı sığmıyorsa görünmez.
- Gezinme menüsünde başka sayfaya geçince yalnız o sayfanın bölümü açık kalır, ötekiler kapanır; seçili satır görünen alanın dışında kalırsa menü ona kayar. Web, masaüstü, Android ve iPhone'da aynıdır. Bölümü elle açmak ötekileri kapatmaz.
- `Navigation::show` artık öteki bölümleri kapatır. Bölümlerin açık kalmasını isteyen uygulama `show` yerine `toggle` kullanır.
- Çeviri dosyaları iki yerde toplandı: hazır sözler `turevia-messages` içinde, örnek uygulamanın ve kitaptaki örneklerin yazıları tek takımda. Kitabın kendi çeviri dosyaları silindi. Örnek uygulamada hazır sözü veya birbirini yineleyen yazılar silindi; hazır söz `Words` içinden alınıyor. Denetim, başka yerdeki çeviri dosyasını ve iki kez çevrilen sözü bulur.
- Deponun `Cargo.toml` ve `Cargo.lock` dosyaları ile `examples` klasörü `src` altına alındı; bütün derleme çıktıları `src/target` klasörüne yazılır. Depoda `cargo` komutları `src` içinde, `cargo xtask` kökte çalıştırılır. Turevia'yı kullanan uygulamalarda bir şey değişmez.
- Android kitaplığı Android SDK 37.2 ve derleme araçları 37.0.0 ile derlenir. İkisi de Android SDK klasöründe kurulu olmalıdır; en düşük Android sürümü değişmedi.

### Düzeltilenler

- Ubuntu'da Sade tema sistemde seçilen yazı tipini almıyor, başlıklar ve düğmeler tırnaklı bambaşka bir yazı tipiyle çiziliyordu. Yazı tipi artık GNOME ayarından okunur ve kalın yazılar da onunla çizilir. Bunun için pencereyi `window_settings` ile açın.
- Web'de sohbetin en sonundayken iletiler art arda gelince yazışma bazen sona kaymıyor, yeni ileti görünmüyordu. Artık yalnız kullanıcı yukarı kaydırınca okuduğu yerde kalır.
- Masaüstünde giriş kartında alanın altındaki hata yazısı alttaki kutunun altında kalıyordu. Alanlar artık öteki formlardaki aralıkla diziliyor, tek satırlık hata aradaki boşluğa sığıyor.
- Web'de menüde ve saat listesinde ok tuşunun hemen ardından Enter'a basınca bir önceki satır seçilebiliyordu.
- Web'de açılan küçük pencere, menü, ağaç veya sütun düzeni hemen kapanınca sayfa hata verebiliyordu.
- Android ve iPhone'da menü yeniden açılınca, aşağıda kalan seçili satır görünmüyordu. Menü artık her açılışta seçili satıra kayar.
- iPhone'da uygulamanın dili Türkçe veya İngilizceyken tarih penceresi açılınca uygulama kapanabiliyordu.
- iPhone'da işaretlenen liste satırlarının boş yerine dokunmak satırı seçmiyordu.
- iPhone'da bildirimler ekran okuyucuya düz yazı olarak tanıtılmıyordu.
- Android'de kayıt listesinin ve hesap tablosunun adı bütün tabloyu kaplıyor, ekran okuyucu ekrandan uzun bir alanda duruyordu. Ad artık tablonun üstündeki düğme sırasında başlık olarak okunur.
- Android'de TalkBack harici klavyeyle kullanılırken sayfanın bütünü bir durak sayılıyor, sonraki düğme ve grafiklerin bir kısmı atlanıyordu. Kaydırma alanı artık TalkBack açıkken durak değildir.
- Android'de değeri okunmamış grafikte TalkBack anlamsız bir sayı söylüyordu. Artık değer seçilmesini söyler.
- Android'de TalkBack, seçenekleri kutusuz duran alanların altındaki boş açıklama satırında duruyor, arayarak seçilen kutunun liste açtığını söylemiyordu.
- Android'de TalkBack iş panosunda yan yana iki sütunun kartlarını karıştırarak okuyor, sekme ve seçenek gruplarının adını sayfanın sonunda söylüyordu. Artık her grup kendi içinde ve adıyla başlayarak okunur.
- Masaüstünde ekran okuyucuyla basılan düğmenin açtığı menü veya bölüm, başka bir işlem yapılana kadar görünmüyordu.
- Masaüstünde ipucu olan bir düğmeye ekran okuyucuyla basınca açılan pencere hemen kapanabiliyor veya uygulama çökebiliyordu.
- macOS'te VoiceOver dolu tabloyu, takvimi ve hesap tablosunu boş sanıyor, içine girmiyordu. Artık satır satır gezilir; hücrede sütunun adı da okunur.
- macOS'te VoiceOver bölümün, menünün ve listenin açık olup olmadığını, menüde açık sayfayı, sütunun sıralama yönünü ve alanın hatalı olduğunu okumuyor, başlığa “Heading” diyordu.
- Masaüstünde pencere büyüyünce veya yazı ölçeği küçülünce üst çubuk dar düzende kalıyor, düğmeler ilk tıklamada yanlış yerde oluyordu.
- Masaüstünde dil ve görünüm menüsünde ok tuşlarıyla gezerken ekran okuyucu gelinen satırı değil hep işaretli satırı okuyordu.
- Masaüstünde odak kapalı bir seçim kutusundayken Esc pencereyi kapatmıyordu.
- Masaüstünde ekranı işlemci çizerken gölgeler üst üste biniyor, menüde gezdikçe ekran kararıyordu. İşlemciyle çizimde artık gölge yoktur.
- Linux'ta Orca metin kutusundaki yazıyı, seçim kutusunda ve hesap tablosunda değeri okumuyordu. Yazı harf harf gezilir, imlecin yeri ve seçili harfler de okunur.
- Linux'ta Orca açılan bölümün kapalı olduğunu, menüde açık sayfayı, sütunun sıralama yönünü ve alanın hatalı olduğunu okumuyordu. Tabloda satıra girince satırın bilgileri de okunur.
- Windows'ta ekran okuyucu hesap tablosunda açık veya kapalı olan hücrenin durumunu, menüde açık sayfayı ve alanın hatalı olduğunu öğrenemiyordu. Metin kutusundaki yazı da artık harf harf gezilir, imlecin yeri ve seçili harfler okunur.
- Windows'ta ekran okuyucunun kendi komutuyla menü, seçim kutusu ve bölüm açılıp kapanmıyordu.
- Android'de ve iPhone'da üst çubuktaki düğmeler sayfadaki kartların kenarına hizalandı.
- Web'de ve masaüstünde tema menüsündeki Sade noktası, sistemde başka vurgu rengi seçilse de mavi kalıyordu. Artık sistemin rengini gösterir. Yeni `Theme::accent` alanı verilen rengi hatırlar.
- Üst çubuğu boyasız temalarda düğmelerin arkasındaki gri zemin ve çizgisi web, Android ve iPhone'da masaüstündeki gibi açıldı. Payı `Theme::bar_tint` verir.
- Web'de giriş, kayıt ve parola yenileme ekranlarında hata yazısının alttaki kutunun altında kalması düzeltildi. Alanların altındaki açıklama ve hata yazıları alana yaklaştırıldı.
- Web'de ve masaüstünde giriş düğmeleri metin kutularıyla aynı yüksekliğe getirildi. Masaüstünde düğmelerin yazı ve simgeleri dikeyde ortalandı.

### Bilinen sınırlar

- Masaüstünde Excel dosyası İndirilenler klasörüne yazılır; kütüphane kaydetme penceresi açmaz.
- Masaüstünde kişinin resmi yerine adının baş harfleri görünür.
- Masaüstünde ekranı işlemci çizerken üst çubuğun gölgesi zamanla koyulaşabilir. Kusur Iced'in işlemciyle çizim bölümündedir.
- Hesap tablosu formül hesaplamaz.

### Denenen sistemler

- Doğrulama kuralları ve hata cümleleri: Windows 11 ve Ubuntu 24.04.
- Web parçaları: Chrome, Firefox ve Safari'nin motoru WebKit.
- Masaüstü parçaları: Windows 11, macOS ve Ubuntu 24.04, gerçek pencerede.
- Android parçaları: Android 16, sanal telefonda; dokunma ve klavyeyle.
