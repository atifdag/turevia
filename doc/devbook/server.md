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
