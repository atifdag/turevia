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
- **Dış toplama hizmeti.** OpenTelemetry'nin JSON yazımıyla gönderilir. Hizmet kapalıyken satırlar sınırlı sayıda bekletilir.
