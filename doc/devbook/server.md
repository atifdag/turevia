# Sunucu

Uygulamanın sunucu tarafını kuran paketlerin sözleşmesidir. Turevia seçenek sunar, uygulama seçer: bir parçayı kullanmayan uygulama onu derlemez.

## Kurulum ayarları

`turevia-config`, uygulamanın açılırken okuduğu değerleri verir. Çalışırken değişen ayarlar bu paketin işi değildir.

- **Tanım.** Her ayarın adı, açıklaması, türü ve varsayılanı kodda bir kez yazılır. Ad küçük harf, rakam ve `_` ile yazılır, bölümler noktayla ayrılır. Ortamda aynı ada dönüşen iki ayar ve türüne uymayan varsayılan, uygulamanın ilk çalıştırılışında durdurur; bunlar kodun hatasıdır.
- **Sıra.** Komut satırı, ortam, gizli bilgi hizmeti, ayar dosyası, varsayılan. İlk bulunan geçerlidir; değerler birleştirilmez, liste de bütünüyle tek yerden gelir.
- **Ayar dosyası.** TOML ile yazılır. Kodda verilen yerde dosya yoksa sorun sayılmaz; kuran kişinin `--config` veya ortam değişkeniyle istediği dosya yoksa uygulama açılmaz.
- **Hata.** Eksik, yanlış ve okunamayan her şey birlikte, ayarın adı, bulunan değer, beklenen ve yeriyle söylenir; uygulama yarım açılmaz. Bozuk dosyada satırın sırası yazılır, satırın kendisi yazılmaz, çünkü gizli değer taşıyabilir.
- **Tanınmayan ad.** Açılışı durdurmaz, yeriyle birlikte uyarı olur.
- **Gizli değer.** `Secret` hiçbir yazımda değerini göstermez; hata cümlesi de değeri vermez. Komut satırında verilen gizli değer reddedilir, çünkü bilgisayarın öteki kullanıcıları görebilir. Değer, yeri `_file` ekiyle verilen ayrı bir dosyadan veya uygulamanın bağladığı hizmetten okunabilir.
- **Örnek dosya.** Tanımlardan üretilir ve yine aynı okuyucuyla okunur. Varsayılanı olan satırlar kapalı, zorunlu satırlar boş ve açıktır; boş bırakılan zorunlu ayar verilmemiş sayılır.

Kuran kişinin gördüğü bütün cümleler `turevia-messages` paketindeki `SetupWords` takımındadır ve üç dilde hazırdır.

## Günlük

`turevia-log`, `tracing` ile yazılan satırları toplar; kendi yazma yolunu kurmaz, böylece kullanılan öteki kütüphanelerin satırları da aynı günlüğe girer. Kimin neyi değiştirdiğinin kalıcı kaydı değildir.

- **İstek numarası.** 12 işaretlidir ve karışan harfleri içermez, çünkü kullanıcı onu telefonda okuyabilir. Dışarıdan gelen numara yalnız harf, rakam ve `-` taşıyorsa kabul edilir. Gizli değildir, yetki vermez.
- **Kendiliğinden gelen bilgi.** İstek, kullanıcı, kurum ve modül işin başında verilir, içindeki satırlara eklenir; içteki değer dıştakinin yerine geçer. Yalnız hatalar yazılırken de bu bilgi kalır. Kullanıcı ve kurum, kaydın numarasıyla yazılır; ad ve e-posta yazılmaz.
- **Gizli değer.** Bilinen adlar ve uygulamanın verdiği adlar, değer saklanmadan önce yıldızlanır. Yazının içindeki `ad=değer` ve adresteki parola da temizlenir. Formun değerleri hata ayıklama yazımında görünmez.
- **Düzey.** Genel düzey ve kod yolu başına düzey vardır; en uzun uyan yol geçerlidir. Uygulama durdurulmadan değişir.
- **Yazma.** Satırlar ayrı bir işte yazılır; istek yazmayı beklemez. Yer kalmazsa satır bırakılır ve kaç satırın yazılamadığı günlüğe geçer. Yazılamayan yer uygulamayı durdurmaz.
- **Biçim.** Düz yazı ve JSON. Satır sonu, denetim işareti ve yazının yönünü değiştiren işaret görünür yazılır; dışarıdan gelen bir yazı yeni satır ekleyemez. Zaman her yerde UTC'dir.
- **Dosya.** Her gün ve dosya dolunca yenisi açılır, belirlenen sayıdan eskisi silinir; klasördeki başka dosyaya dokunulmaz. Dosyayı yalnız uygulamanın kullanıcısı okur.
- **Veritabanı.** `database` özelliğiyle `turevia_log` tablosuna yazılır; tablonun sürümü uygulamanınkinden ayrıdır. Yazan iş kendi bağlantısını açar ve kendi komutlarını günlüğe yazmaz. Saklama süresi dolan satırlar saatte bir silinir. Uzun değer kesilir, satır kaybolmaz.
- **Dış toplama hizmeti.** OpenTelemetry'nin JSON yazımıyla gönderilir. Hizmet kapalıyken satırlar sınırlı sayıda bekletilir.

## Hatalar

Yapılamayan iş her yerde `turevia-validation` paketindeki `Fault` ile anlatılır: tür, kabul edilmeyen alanlar, hata kodu ve gerekiyorsa bekleme süresi. Sorgu, tablo adı ve iç adres için yeri yoktur. Yanıta çevirmek `turevia-api` paketinin işidir; bu paket ekranda ve sunucuda ortaktır, ağ isteği göndermez ve sunucu kütüphanesine bağlanmaz.

- **Yanıt.** JSON ile yazılır: `kind`, `code`, `wait` ve `fields`. Ekran tanımadığı türü beklenmeyen hata, tanımadığı alan kodunu `not_accepted` sayar; eski ekran yeni sunucuyla çalışmayı sürdürür. Yazı hata yanıtı değilse tür durum sayısından anlaşılır; hiç yanıt gelmemesi geçici hatadır.
- **Durum sayısı.** Geçersiz girdi ve uygulamanın kendi türü 422, giriş gerekli 401, izin yok 403, bulunamadı 404, zaten var ve kullanımda 409, başkası değiştirdi 412, çok istek 429, beklenmeyen 500, geçici 503.
- **Hata kodu.** İsteğin numarasıdır. `turevia-log` paketindeki `fault` ayrıntıyı günlüğe yazar, yanıta yalnız türü ve kodu koyar.
- **Gösterim.** Alan hatası alanın altında, kısa süren hata bildirimde, yüklenemeyen sayfa içeriğin yerinde görünür. Hata bildirimi kullanıcı kapatana kadar kalır. Oturum düşünce giriş ekranı sayfanın üstüne açılır.
- **Yeniden deneme.** Yalnız geçici hatada yapılır. Bekleme her seferinde iki katına çıkar ve yarısı kadar rastgele değişir; böylece kapanan hizmet açılınca bütün ekranlar aynı anda gelmez. Hizmet süre verdiyse ondan erken denenmez.
- **İstek anahtarı.** 24 işaretlidir, tahmin edilemez ve iş başlarken bir kez üretilir.
- **Beklenmeyen hata.** Web'de duran sayfanın üstüne hata ekranı gelir; masaüstünde ve sunucuda `Crash::catch` işi durdurur, uygulama açık kalır. Android'de uygulama kapanmadan önce hata saklanır; iPhone'da yalnız sistem kütüphanelerinin hatası saklanabilir.
- **Cihazdan gelen bildirim.** En çok 20 bildirim saklanır, her yazı 4000 harfte kesilir. Gönderirken eklenen bildirim silinmez. Sunucu gelen yazıyı güvenilmez sayar: uzun ve bozuk yazıyı okumaz.

## Veritabanı

`turevia-db` tabloları tanımlar, sorguyu kurar, bağlantıları paylaştırır ve tabloları yeni sürüme geçirir; hiçbir veritabanına bağlanmaz. Bağlantıyı `turevia-postgres`, `turevia-sqlserver` ve `turevia-sqlite` açar. Aynı uygulama hangisiyle çalışacağını kurulum ayarından seçebilir.

- **Tanım.** Tablo ve sütun sabittir, adları derlenirken denetlenir: küçük harf, rakam ve `_`. Tanımdaki çelişki uygulamanın ilk çalıştırılışında durdurur. Veritabanına özgü tür yoktur; kesirli sayı en küçük birimle, an milisaniyeyle tutulur.
- **Değer.** Komutun yazısına değer eklenmez, hep ayrı gönderilir. `Sql` ile yazılan komutun yazısı yalnız sabit olabilir. Uzunluk ve zorunluluk veritabanına gitmeden denetlenir.
- **Arama ve sıra.** Veritabanının dil ayarına bırakılmaz. Aranan sütunun yanında `{ad}_search`, sıralananın yanında `{ad}_sort` sütunu tutulur; ikisini de `turevia-locale` hazırlar. Yardımcı sütun sonradan eklenince eski kayıtlar için güncellemede doldurulur. Boşlar her iki yönde sondadır ve sıra anahtarla tamamlanır.
- **Birlikte yapılan iş.** `commit` çağrılmadan bırakılan iş geri alınır. Veritabanında başarısız olan komuttan sonra iş bitmiş sayılır: sonraki komut çalışmaz, `commit` hata verir. Hiç gönderilmeyen yanlış değer ve bulunamayan kayıt işi bozmaz.
- **Bağlantılar.** En çok 10 bağlantı açılır. Yanıtı alınmamış bağlantı yeniden kullanılmaz; 30 saniye boş duran bağlantı verilmeden önce yoklanır. Süresi dolan iş geçici hatadır. Günlüğe komutun yazısı ve süresi düşer, değerleri düşmez.
- **Hata.** Tür ortak takımdandır. Tekrar eden sütun, dizinin adından anlaşılır: `uq_{tablo}_{sütunlar}`. Hatanın ayrıntısındaki kayıt değeri alınmaz.
- **Sürüm.** Tabloların sürümü tanımlardaki en büyük `since`, `until` veya adım sayısıdır ve `turevia_schema` tablosunda durur. Uygulama açılırken yalnız denetler; tabloları yöneticinin komutu değiştirir. Her sürüm tek işte yazılır: ekle, adımları çalıştır, yardımcı sütunları doldur, çıkar, sürümü yaz. Güncelleme hakkı ayrı bir bağlantıda tutulur; ikinci güncelleme beklemeden reddedilir.
- **Şifreli bağlantı.** Başka bilgisayardaki sunucuya varsayılan olarak şifreli bağlanılır ve sertifika denetlenir; denetimi kapatan bir seçenek yoktur.
- **Yeni veritabanı.** `Driver`, `Connection` ve `Dialect` yazılır, `suite` özelliğindeki ortak takımdan geçirilir. Takım geçmeden o veritabanı desteklenir sayılmaz.

Ortak takım SQLite'ta olağan sınamalarla koşulur. Öteki ikisi gerçek sunucu ister; takım kendine boş bir veritabanı açar ve sonunda siler:

```bash
docker run -d --rm --name turevia-test-postgres -e POSTGRES_PASSWORD=Turevia-Test-1 -p 127.0.0.1:55432:5432 postgres:18
docker run -d --rm --name turevia-test-sqlserver -e ACCEPT_EULA=Y -e MSSQL_SA_PASSWORD=Turevia-Test-1 -p 127.0.0.1:51433:1433 mcr.microsoft.com/mssql/server:2025-latest
```

`src` klasöründe:

```bash
TUREVIA_TEST_POSTGRES='postgres://postgres:Turevia-Test-1@localhost:55432/postgres' cargo test -p turevia-postgres -- --include-ignored
TUREVIA_TEST_SQLSERVER='sqlserver://sa:Turevia-Test-1@localhost:51433/master' cargo test -p turevia-sqlserver -- --include-ignored
docker stop turevia-test-postgres turevia-test-sqlserver
```

## Kurumlar

Kurum ayrımı `turevia-db` içindedir; sorguyu kuran ve tabloyu kuran kod aynı yerde olmazsa biri kurumu unutabilir.

- **Tür.** `Table`, `Select` ve `Write` kime ait olduklarını türlerinde taşır (`Common`, `Tenanted`). `Db` yalnız ortak, `TenantDb` yalnız kuruma ait olanı kabul eder. İkisiyle de çalışacak parça `Access` ile yazılır; `Listing` ve `Keys` böyledir.
- **Kurum sütunu.** Adı `tenant_id`'dir, paket ekler ve okunan kayıtta göstermez. Koşul en dışa yazılır; uygulamanın “veya” ile genişlettiği koşul kurumun dışına çıkamaz. Sütun, ayrı veritabanında da durur: yanlış veritabanı açılırsa kayıt görünmez.
- **Anahtar.** Kayıt numarası (`Id`) tek başına anahtardır ve kurumun listesi için `tenant_id` ile başlayan ayrı dizin kurulur. Anahtar numara değilse kurum da anahtara girer. Tek olan sütunun dizini kurumla başlar.
- **Bağ.** Veritabanının bağ kuralı kaydın kimin olduğuna bakmaz. `links_tenant` ile bağlanan değer yazılmadan önce aynı kurumda aranır. Kaydın kurumu hiç değişmediği için arada yalnız silinme olabilir; onu bağ kuralı yakalar.
- **Yanıt.** Başka kurumun kaydı, olmayan kayıt ve kapalı kurum aynı “bulunamadı” hatasını verir.
- **Kurumu açmak.** `Tenant` yalnız `turevia_tenants` tablosundan okunan kayıttan kurulur. Yollar `Across` türündedir; yeni yol eklemek bu depoda yapılan bir karardır.
- **Sınama.** `suite::tenants`, aynı senaryoyu ortak tabloda ve ayrı veritabanlarında koşar. Kurum kayıtlarına dokunan yeni her parça iki kurumlu sınamayla gelir.

## Değişiklik izi

İzi `turevia-audit` tutar. `turevia-db` yalnız bir yazmanın kayıtta ne yaptığını söyler (`Write::before`, `Write::change`); nereye yazılacağını bilmez.

- **Eski değer.** Yazmadan önce aynı işin içinde okunur. Etkilenen kayıt sayısı okunanla aynı değilse araya izsiz bir değişiklik girmiştir ve iş geri alınır.
- **Sıra.** Her kurumun tek satırlık bir baş kaydı (`turevia_tenant_audit_head`) vardır. İş başlarken bu satırı değiştirir ve bitene kadar tutar; aynı kurumun izli işleri böylece sıraya girer. Kilit iş başlarken alınır; sonradan alınsaydı iki iş birbirini bekleyip kalabilirdi.
- **Özet.** Kayıtta yazılan yazıların SHA-256 özetidir; önceki özet ve her parçanın uzunluğu da katılır. İlk kaydın önceki özeti kurumun numarasıdır. Sütun eklenecekse yalnız sona ve boş değeri özete katılmadan eklenir; yoksa eski kayıtlar bozuk görünür.
- **Yazılar.** Özet, veritabanından okununca değişmeyen yazılar üzerinden alınır. Bu yüzden sondaki boşluk önceden atılır.
- **Ekran.** Paketin liste bölümü veritabanı olmadan derlenir; tablolar ve yazma `database` özelliğinin arkasındadır. Ekran parçaları (`HistoryView`, `SettingsView`) bu pakete bağlı değildir: hazır kayıtları alır, izi ve ayarları onlara uygulama bağlar. Adlar sunucuda yazılır; izde yalnız numaralar durur.
- **Destek.** `Tenants::watched`, destek açılışını izin yazıldığı yere bağlar. Adresten ve kayıttan açılış her istekte olduğu için yalnız günlüğe yazılır.

## Ayarlar

`turevia-settings` paketinin tanım, değer ve form bölümü ekranda da çalışır; tablolar `database` özelliğinin arkasındadır. Tarayıcı için veritabanı olmadan derlendiğine `cargo xtask check features` bakar.

- **Saklama.** Değer, okunur bir yazı olarak durur (`45`, `18.50`, `true`); iz de aynı yazıyı gösterir. Sistemin satırı değeri ve kurumlara çizdiği sınırı, kurumun satırı yalnız değeri tutar.
- **Okuma.** Sınır yazarken de okurken de uygulanır; sonradan daralan sınırın dışında kalan değer silinmez ama kullanılmaz. Okunamayan sınır ayarı kuruma kapatır.
- **Sistemin değeri.** Çizilen sınırın içinde olmak zorundadır; yoksa kendi değeri olmayan kurum sınırın dışında çalışırdı.
- **Form.** Yalnız değişen değer yazılır. Hepsi yazılsaydı kurum, sistemin sonraki değişikliklerini izlemez olurdu.

## Şifreli alan ve kişisel veri

Şifreleme `turevia-db` içindedir, çünkü sorguyu kuran kod şifreli sütunu bilmezse değeri açık yazabilir. Hesabı `aws-lc-rs` yapar; bu depoda şifreleme yazılmaz.

- **Değerin biçimi.** İlk bayt biçimin sürümü, sonraki dört bayt anahtarın numarasıdır; ardından tek kullanımlık sayı ve AES-256-GCM ile şifrelenmiş değer gelir. Her tablonun sütunu için ana anahtardan HKDF ile ayrı anahtar çıkar. Değer kuruma ve kaydın anahtarına bağlanır; bu yüzden şifreli sütunu olan kaydın anahtarı değişmez ve yazma kaydı anahtarıyla seçer.
- **Özet.** `matched` sütunun yanında `<ad>_match` sütunu durur. HMAC-SHA256 özetine kurum da katılır; iki kurumdaki aynı değer aynı özeti vermez. Anahtar değişirken aranan değer bütün anahtarlarla özetlenir; tekillik de o sırada sorguyla denetlenir.
- **Anahtar değişimi.** `reseal` kayıtları anahtar sırasıyla parça parça okur, eski numaralı değerleri yeniden yazar. Yeni numaralıyı atladığı için yarıda kalınca baştan çağrılabilir.
- **Kişi.** `person` sütunu kaydın kime ait olduğunu söyler; kişisel sütunu olup `person` sütunu olmayan tablo kurulurken uygulama durur. Silinecek tabloların listesi elle tutulmaz, tanımdan çıkar.
- **İz.** Kişisel değerler iz kaydında ayrı sütunda durur. Zincire değerin kendisi değil, rastgele bir sayıyla birlikte alınmış özeti girer; değer silinince zincir bütün kalır ve özetten değer tahmin edilemez.
- **Gizli ayar.** Değeri taşıyan tür `turevia-config` paketindeki `Secret` türüdür; yazdırılınca yıldız görünür. Ayar ekranına değerin yalnız var olup olmadığı gider.
- **Sınama.** `suite::sealed` ve `suite::resealed` veritabanındaki ham baytlara bakar; `turevia-privacy` takımı silinen kişinin değerlerini bütün tablolarda ve izde arar.

## Liste, form ve istek anahtarı

Ekrandaki tablo ve form, sunucuda da aynı tanımla çalışır. Yazıları `turevia-api` hazırlar ve okur, soruyu `turevia-server` veritabanından yanıtlar, `turevia-axum` bunları Axum'a bağlar. Başka bir sunucu kütüphanesi ilk ikisini kendi bağlar.

- **Soru.** Sunucu, tablonun bildirmediği sütunu, süzülmeyen ve sıralanmayan sütunu, en büyük sayfadan büyük sayfayı ve uzun aramayı reddeder. `Listing` ekrandaki her sütunun veritabanındaki karşılığını açılışta denetler; eksik veya türü tutmayan bağ uygulamayı durdurur.
- **Sıra.** Seçilen sütundan sonra birincil anahtar eklenir; eşit değerli kayıtlar sayfalar arasında yinelenmez ve kaybolmaz.
- **Sayı.** Uyan kayıtlar en çok 10.000'e kadar sayılır; sınır aşılınca yanıt “bundan çok” der. Sonraki sayfanın olup olmadığı, bir kayıt fazla okunarak anlaşılır.
- **Form.** Ekran, alanların okunmuş değerini ve dilini gönderir; sunucu kuralları yeniden çalıştırır. Sunucunun bulduğu hata alanın adıyla döner. Form, seçenek listesini bilmez; seçilen değerin listede olduğunu uygulama `check` ile denetler.
- **İstek anahtarı.** Anahtar, sahibiyle ve isteğin içeriğinin özetiyle saklanır. Aynı anahtar başka içerikle gelirse istek reddedilir. Veritabanında tutulan anahtarın yanıtı kayıtla aynı işte yazılır; iş geri alınırsa anahtar da boşalır.
- **Kayıt tutan örnek.** `src/examples/records`, aşamanın kabul örneğidir: `server` SQLite'ta 12.500 müşteri tutar, `web` onları listeler ve düzenler. Örneğe girişle girilir; girişten parola yenilemeye kadar bütün yol hazır parçalarla kurulur. İki taraf da örnek uygulamanın ortak tablosunu ve formunu kullanır.

## Sınama araçları

`turevia-testing` uygulamayı yazanın sınamaları içindir; bu depodaki masaüstü sınamaları da aynı ekran yardımcısını kullanır.

- **Örnek veri.** Sözler `names.rs` içinde dil dil durur. Aynı başlangıç değeri aynı veriyi verir; listeye söz eklemek veya sırayı değiştirmek üretilen veriyi değiştirir. Telefon, IBAN ve kimlik numarası gerçek birine denk gelme olasılığı düşsün diye sabit bir başla üretilir; yine de denk gelmeyeceği garanti edilmez ve kılavuz bunu söyler.
- **Saat.** `Clock`, `turevia-db` içindedir; süreye bakan paket saati dışarıdan alır. `Stamp::now` yalnız saatin kendisinde, kimlik üretirken, sürüm kaydında ve günlükte çağrılır.
- **Geçici veritabanı.** Sunucudaki veritabanı, sınama yarıda kalsa da silinir. Bunu denetleyen sınama iki gerçek sunucu ister:

```bash
cargo test -p turevia-testing --all-features --test database -- --include-ignored
```

- **Masaüstü ekranı.** `turevia-desktop` bu pakete yalnız sınamalarında, sürüm yazmadan yol ile bağlanır; iki paket birbirini beklemeden yayımlanır.

## Hesap ve oturum

`turevia-account` ana veritabanında durur; kurum ayrımı olan uygulamada hesap kurumlara `turevia_members` tablosuyla bağlanır. Kararların nedenleri:

- **Anahtar yerine özeti.** Giriş ve yenileme anahtarı, yarım giriş, davet, parola yenileme ve kod tablolarda yalnız SHA-256 özetiyle durur. Anahtarlar 32 rastgele bayttır, bu yüzden yavaş özet gerekmez; altı haneli kod ise kısa ömrü ve deneme sınırıyla korunur. Özetin başına amacı yazılır; bir iş için verilen anahtar başka işte geçmez.
- **Yavaş özet yalnız parolada.** Argon2id, varsayılanı 19 MiB ve iki tur. Aynı anda hesaplanan özet sayısı çekirdek sayısıyla sınırlıdır; yoksa giriş sayfası sunucunun belleğini bitirmek için kullanılır. Hesap bulunmasa da örnek bir özet hesaplanır, süre farkı hesabı ele vermez.
- **Deneme, denenmeden önce sayılır.** `tries::take` sayacı karşılaştırıp yazar, sonra parolaya bakılır. Aynı anda gelen yüz istek bu yüzden sınırı aşamaz. Anahtar özetlenir; yazılan e-posta tabloda durmaz.
- **Yenileme anahtarı bir kez geçer.** İkinci kez gelen anahtar çalınmış sayılır ve oturum kapanır. Bağlantısı sık kopan telefonlar için `Times::repeat` kısa bir pencere açar; o pencerede bile yalnız henüz kullanılmamış yeni anahtarın yerine yenisi verilir.
- **Adımlar sunucuda.** `turevia_half_sign_ins` bitmemiş girişi tutar, ekran yalnız anahtarını bilir. `Accounts::next` her adımdan sonra kuralları baştan okur ve eksik adımı söyler; oturum yalnız oradan açılır.
- **İkinci adımı kurmak.** `setting_up`, kişi kodunu başka yoldan alabiliyorsa hata verir. Yoksa parolayı bilen saldırgan, e-posta koduna uğramadan kendi telefonunu ekleyebilirdi.
- **Kurallar yalnız sıkılaşır.** Kurumun kuralı sistemin kuralıyla kesiştirilerek okunur; sistem sonradan daralırsa kurumun eski satırı onu genişletemez.
- **Dış hizmet.** Kişi hizmete giderken sunucu yalnız bir anahtarın özetini saklar; `state`, `nonce` ve PKCE yazısı o anahtardan çıkar. Kimlik yazısının imzası, vereni, alıcısı, süresi ve `nonce` değeri denetlenir. Kabul edilen imza yolları RS256, PS256, ES256, ES384 ve EdDSA'dır; `none` ve paylaşılan gizli bilgiyle imza hiç denenmez. Hizmetin anahtarları günde bir, tanınmayan anahtar gelince en sık dakikada bir okunur. İstek yalnız `https` ile gider ve yönlendirme izlenmez.
- **Kurumun kendi yöntemi.** Hizmeti kurum yönetiyorsa o hizmetin yöneticisi istediği kişinin adına kimlik üretebilir. Bu yüzden oturum `is_bound` diye işaretlenir: başka kuruma geçemez ve `Session::owner` hesabı değiştirmesine izin vermez. Uygulamanın kendi yönteminde aynı işi `Method::of_tenant` yapar.
- **Birleştirme yok.** Hizmetten gelen e-posta eldeki hesapla eşleşse de kimlik hesaba eklenmez. Kimlik ya giriş yapmış kişinin isteğiyle ya da yeni hesap açan davetle eklenir.
- **Sekmeler sırayla yeniler.** Yenileme anahtarı bir kez geçtiği için web'deki `use_renewal`, aynı sitenin sekmelerini tarayıcının kilidiyle sıraya koyar. Sırası gelen sekme çerezdeki yeni anahtarı kullanır. Kilidi olmayan tarayıcıda sekmeler birlikte yenilerse oturum kapanabilir; uygulama `Times::repeat` ile kısa bir pencere açar.
- **Çerez ve anahtar.** `turevia-axum` tarayıcıya anahtarı hiç göstermez: giriş ve yenileme anahtarı `HttpOnly` ve `SameSite=Lax` çerezlerde gider, yenileme çerezi yalnız `/account/renew` yoluna gönderilir. `x-turevia-keys` başlığını gönderen uygulama anahtarları yanıtta alır. Çerezle gelen yenilemenin yanıtı bu başlık olsa da anahtar taşımaz; sayfaya sızan kod böylece anahtar elde edemez.
- **Masaüstünde ve telefonda anahtar.** Yenileme anahtarı işletim sisteminin şifreli kasasında, giriş anahtarı yalnız bellekte durur. Yenileme isteği başladıktan sonra isteyen ekran kapansa da biter; yeni anahtar yazılmadan kesilseydi eskisi ikinci kez gider ve oturum kapanırdı. Android'de süre, telefonun saatiyle değil açılıştan beri geçen süreyle ölçülür. Sınaması `SessionTest.kt` dosyasındadır; kasanın kendisi her sistemde gerçek kasayla denenir.
- **Başka sitenin isteği.** `GET` dışındaki her istekte `Sec-Fetch-Site`, o yoksa `Origin` ile `Host` karşılaştırılır. Çerezin `SameSite` ayarı alt alan adlarını ayırmadığı için yetmez.
- **Önemli iş yeniden sorulur.** İkinci adımı eklemek, kaldırmak ve dış kimliği değiştirmek için oturum son on dakikada açılmış olmalıdır; değilse parola istenir.
- **Sınama.** `tests/service.rs` sahte bir hizmetle imzayı, alıcıyı, süreyi ve karışık dönüşleri dener. `tests/suite.rs` üç veritabanında aynı takımı koşar: beş ayrı nedenle başarısız girişin aynı yanıtı, aynı anda gelen denemeler, yenileme anahtarının ikinci kullanımı, ikinci adımı atlatma yolları ve kullanılmış bağlantılar.

## İzin, rol ve menü

`turevia-access` kararı `Guard` ile tek yerde verir. Tabloların iki kopyası vardır: kurumlarınki kurumun veritabanında, kurum ayrımı olmayan uygulamanın ve sistem yöneticilerininki ortak veritabanındadır. Kararların nedenleri:

- **Karar yazımla aynı işte.** `Guard::begin` izi tutulan işi başlatır, kişinin rollerini o işin içinde okur. Rolleri değiştiren işler de izli olduğu için aynı kurumda sıraya girerler; geri alınan rolle yazım yapılamaz. Roller bu yüzden ortak veritabanında değil kurumun veritabanında durur.
- **Kodda ad, veritabanında yalnız atama.** İzin, modül ve hazır rol kodda tanımlıdır; tabloda yalnız adları durur. Tanımı kalkan izin sayılmaz, modülü kapalı olan rol kişide durur ama geçmez.
- **Kimse kendinde olmayanı veremez.** `Tree::may_give` rolün her iznini verenin izniyle ve kapsamıyla karşılaştırır. Birim kapsamı, rolü alacak kişinin birimiyle denetlenir; rolün izinleri genişletilirken o rolü taşıyan herkes, kişinin birimi değiştirilirken bütün rolleri yeniden karşılaştırılır. Yoksa dar yetkili yönetici, rolü veya birimi dolaşarak geniş yetki verebilirdi.
- **Birim ağacı hazır durur.** Hangi birimin hangisinin altında olduğu `turevia_tenant_unit_tree` tablosundadır ve birim değişince yeniden kurulur. Liste, birimlerin numaraları gönderilmeden `Column::is_in` ile süzülür; birim sayısı arttıkça sorgu büyümez.
- **Paylaşım rolün yerine geçmez.** Paylaşılan kayıt yalnız kapsamı genişletir; kişinin rolü izni vermiyorsa kayıt kapalı kalır. Her izin ayrı satırdır.
- **Üyelik iki yerde.** Giriş, kişinin kurumlarını ortak veritabanından bilmek zorundadır; rol ise kurumdadır. Önce roller yazılır, sonra üyelik uydurulur. Arada kesilirse kişi ya giremez ya da girip hiçbir şey yapamaz; fazladan yetki oluşmaz ve aynı istek yinelenince düzelir.
- **Davetin rolleri.** Davet ortak veritabanında, rolleri kurumun veritabanında bekler ve `Accounts::accepted_by` ile kişiye geçer. Rollerin verilebilirliği davet edilirken denetlenir.
- **Form sunucuda yeniden kurulur.** `Book` hem ekranda hem sunucuda aynı formu üretir. Sunucu, kişinin şimdiki izinleriyle yeni bir `Book` hazırlar ve isteği onunla denetler. Boşaltılan alan istekte bulunmadığı için formdaki eski değerler okumadan önce temizlenir; yoksa boşaltma kaydedilmez.
- **Veremeyeceği izin kaybolmaz.** Rolde duran ama kişinin veremediği izin ekranda görünür ve aynen geri gönderilir; yoksa rolün adını değiştirmek bile o izni silerdi.
- **Sınama.** `tests/suite.rs` üç veritabanında aynı takımı koşar: eksik koşulların her biri, yetkisini aşan atamalar, kapsam dışındaki kaydın listede ve sayıda görünmemesi, birimin taşınması, geri alınan rol ve menü.
