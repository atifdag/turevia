# Doğrulama

Yazı okuyan her kuralın üç işi vardır:

1. **Yazarken düzeltme:** Alana girmeyecek karakteri ayıklar ve rakamları gruplar.
2. **Okuma:** Yazılanı saklanacak değere çevirir veya hata kodu döndürür.
3. **Düzgün yazma:** Kullanıcı alandan çıkınca doğru değeri alışılmış biçimde gösterir.

Seçim sayısında ve dosyada okunacak yazı yoktur; bu iki kural yalnız `check` ile sınırları denetler.

| Kural | Doğru sayılan | Saklanan değer |
| --- | --- | --- |
| Zorunlu alan | Boşluk dışında en az bir karakter | Baştaki ve sondaki boşlukları atılmış metin |
| Metin uzunluğu | Verilen en az ve en çok karakter sayısının arası; parolada baştaki ve sondaki boşluk da sayılır | Metin |
| E-posta | Adı ve alan adı olan, en çok 254 karakterlik adres | `ad@ornek.com` |
| Telefon | Ülke kodu, alan kodu ve numara. Ülke kodu yazılmazsa Türkiye sayılır. | `+902120000000` |
| T.C. kimlik numarası | Son iki rakamı ötekilerle tutan 11 rakam | 11 rakam |
| IBAN | Uzunluğu ülkesine uyan, denetim rakamları tutan numara; listede olmayan ülkede 15 ile 34 karakter | Boşluksuz ve büyük harfli |
| Vergi numarası | Son rakamı ötekilerle tutan 10 rakam; istenirse T.C. kimlik numarası da | Rakamlar |
| Plaka | 01 ile 81 arası il kodu, bir ile üç harf ve rakamlar; Q, W, X ve Türkçeye özgü harfler olmaz | `34ABC123` |
| Posta kodu | İl koduyla başlayan 5 rakam | 5 rakam |
| Kart numarası | Son rakamı tutan 12 ile 19 rakam; uygulama değeri saklamaz | Boşluksuz rakamlar |
| Tek kullanımlık kod | Hane sayısı tutan rakamlar; verilmezse altı hane | Boşluksuz rakamlar |
| Sayı | Dilin ondalık ve binlik işaretleriyle yazılmış, sınırlar içindeki sayı | Tam sayı |
| Para | Birimin işaretiyle veya işaretsiz yazılmış, sınırlar içindeki tutar | Tam sayı; lirada kuruş |
| Tarih | Takvimde bulunan, verilen ilk ve son günün arasındaki gün | Yıl, ay ve gün |
| Saat | 00:00 ile 23:59 arasında, sınırlar içindeki saat | Saat ve dakika |
| Tarih ve saat | Aralarında boşluk bulunan tarih ve saat | İkisi birlikte |
| Renk | `#1A2B3C`, `1a2b3c` veya kısa yazımıyla `#abc` | `#1A2B3C` |
| Seçimler | Verilen en az ve en çok sayının arasında seçenek | Seçeneklerin kısa adları |
| Dosyalar | Sayısı, boyutu ve uzantısı uygun dosyalar | Dosyaların adı ve boyutu |

- Zorunlu olmayan boş alan hata değildir. Yalnız boşluk ve görünmeyen karakter içeren alan boş sayılır.
- Çok uzun sayı okunamadı sayılmaz, sınır hatası alır.
- Kullanıcı alana girince sayının binlik işaretleri kalkar, çıkınca geri gelir. Yazarken veya yapıştırırken konan işarete dokunulmaz; `12.5` yazısındaki noktayı atmak sayıyı sessizce `125` yapardı. Sayı ve para kutusunda tuşla basılan harf yazılmaz. Yapıştırılan yazının harfi ayıklanmaz, yazı kalır ve hata alır; harfi atılan `1e5` sessizce `15` olurdu. Hata alandan çıkınca görünür.
- Tarih ve saat yazarken ayırıcı kendiliğinden konur: `2512` yazan `25.12.` görür. Kullanıcının koyduğu ayırıcı yinelenmez, silinen ayırıcı geri gelmez.
- Dosyanın yalnız adındaki uzantıya bakılır; içeriğini sunucu denetler.
- Alana sığmayan yapıştırılmış yazı kesilmez, reddedilir. Kesilen numara veya adres başkasınınki olabilir.
- Dil değişince okunabilen sayı ve tarih yeni yazıma çevrilir; sınırı aşan değer de çevrilir.
- En küçük sınırı en büyüğünden büyük olan kural, açık bir iletiyle programı durdurur.
- Türkiye ve Kuzey Amerika telefonlarında ülke kodundan sonra 10 rakam beklenir. 444'lü yedi rakamlı numaralar geçerlidir. Öteki ülkelerde yalnız uzunluk denetlenir: ülke koduyla birlikte 7 ile 15 rakam. Alan ve operatör kodlarının listesi tutulmaz. 112 gibi kısa numaralar kabul edilmez.
- Telefon yazarken gruplanır: Türkiye'de `0312 000 00 00`, 444'lü numarada `444 1 000`, Kuzey Amerika'da `+1 202 555 0100`. Öteki ülkelerde kullanıcının ayırdığı kalır. Alandan çıkınca ülke kodu eklenir: `+90 312 000 00 00`.
- Telefonun başındaki `00`, `+` sayılır. `+` yalnız başta yazılır, `(0)` ve `+90` sonrasındaki sıfır atılır. En çok 15 rakam yazılır; dolu kutunun ortasına yazılan rakam sondakini silmez. Okurken fazla rakam veya harf atılmaz, numara reddedilir.
- E-postanın alan adında en az bir nokta bulunur. Bütün alfabelerin harfleri ve onlara bağlı işaretler kabul edilir. Büyük ve küçük harfler yazıldığı gibi saklanır. Kutuda boşluk tuşu yazmaz; yapıştırılan adresin başındaki ve sonundaki boşluk atılır, ortasındaki kalır ve hata alır, çünkü onu atmak iki sözcüğü birleştirip başka bir adres yapardı.
- Sayı, tarih ve rakamlar [seçilen dilin yazımıyla](locale.md) okunur ve yazılır.
- IBAN yazarken dörderli kümelere, altı ve daha çok haneli tek kullanımlık kod ortadan ikiye ayrılır. Türkçe klavyedeki `ı` ve `İ`, IBAN'da `I` sayılır.
- E-postanın, telefonun, kimlik numarasının ve IBAN'ın yalnız biçimi denetlenir; gerçekten var olduğu bilinmez.
- Doğrulama uygulamasının kodu RFC 6238'e göre hesaplanır: SHA-1, 30 saniye, altı hane. Bir önceki ve bir sonraki kod da kabul edilir; kullanılan kod ikinci kez kabul edilmez. Anahtarı üretmek, şifreleyerek saklamak ve deneme sayısını sınırlamak uygulamanın işidir.
- İstemcideki doğrulama sunucudaki denetimin yerini tutmaz.

## Hata kodları

Hata; kodu ve gerekiyorsa sınır değerini taşır. Kullanıcının yazdığı bilgiyi taşımaz, böylece hata kaydına kişisel veri girmez.

| Kod | Anlamı | Taşıdığı değer |
| --- | --- | --- |
| `required` | Zorunlu alan boş | |
| `too_short`, `too_long` | Metin kısa veya uzun | Sınır |
| `invalid_email` | E-posta biçimi yanlış | |
| `invalid_phone` | Telefon biçimi yanlış | |
| `invalid_identity_number` | Kimlik numarası yanlış | |
| `invalid_iban` | IBAN yanlış | |
| `invalid_tax_number` | Vergi numarası yanlış | |
| `invalid_plate` | Plaka yanlış | |
| `invalid_postal_code` | Posta kodu yanlış | |
| `invalid_card_number` | Kart numarası yanlış | |
| `invalid_one_time_code` | Tek kullanımlık kodun hane sayısı yanlış | Hane sayısı |
| `invalid_number` | Yazılan sayı okunamadı | Kesir basamaklarının sayısı |
| `too_small`, `too_large` | Sayı sınırın dışında | Sınır |
| `invalid_date` | Tarih okunamadı veya takvimde yok | |
| `invalid_time` | Saat okunamadı | |
| `invalid_date_time` | Tarih ve saat birlikte okunamadı | |
| `too_early`, `too_late` | Tarih veya saat sınırın dışında | Sınır |
| `invalid_color` | Renk okunamadı | |
| `too_few`, `too_many` | Az veya çok seçenek ya da dosya seçildi | Sınır |
| `file_too_large` | Dosya büyük | En büyük boyut |
| `wrong_file_type` | Dosyanın türü uygun değil | |
| `not_accepted` | Sunucu kabul etmedi; uygulamanın bu sürümü nedenini tanımıyor | |

Yayımlanan bir kodun adı ve anlamı değişmez. Yeni kod eklenebilir; Rust'taki tür, kullanan kodun bozulmaması için yeni değere açık tanımlanır.

## Uygulamanın kendi kuralları

Uygulama kendi kuralını ve hata kodunu Rust ile ekler. İki tür kural vardır:

- **Alan kuralı** yalnız kendi alanının okunan değerini görür. Alanın hazır denetiminden sonra çalışır.
- **Form kuralı** bütün alanları görür ve hatayı seçtiği alana yazar. “Bitiş, başlangıçtan önce olamaz.” gibi denetimler içindir. İlgili alanlardan birinden çıkınca ve gönderirken çalışır.

Uygulamanın kuralı değeri yalnız kabul eder veya reddeder; yazılanı düzeltmez. Kotlin ile kural yazılmaz.

## Hazır cümleler

`turevia-messages` her kod için Türkçe, İngilizce ve Arapça birer cümle verir. Cümle sorunun nasıl düzeltileceğini söyler: “Bu alanı doldurun.”, “En az 3 karakter yazın.” Uygulama istediği kodun cümlesini değiştirebilir. Cümleler çeviri dosyalarında durur. Uygulamanın eklediği kodun ve dilin cümlelerini uygulama verir.
