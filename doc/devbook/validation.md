# Doğrulama

Her kuralın üç işi vardır:

1. **Yazarken düzeltme:** Alana girmeyecek karakteri ayıklar ve rakamları gruplar.
2. **Okuma:** Yazılanı saklanacak değere çevirir veya hata kodu döndürür.
3. **Düzgün yazma:** Kullanıcı alandan çıkınca doğru değeri alışılmış biçimde gösterir.

| Kural | Doğru sayılan | Saklanan değer |
| --- | --- | --- |
| Zorunlu alan | Boşluk dışında en az bir karakter | Baştaki ve sondaki boşlukları atılmış metin |
| Metin uzunluğu | Verilen en az ve en çok karakter sayısının arası | Metin |
| E-posta | Adı ve alan adı olan, en çok 254 karakterlik adres | `ad@ornek.com` |
| Telefon | Ülke kodu, alan kodu ve numara. Ülke kodu yazılmazsa Türkiye sayılır. | `+902120000000` |
| T.C. kimlik numarası | Son iki rakamı ötekilerle tutan 11 rakam | 11 rakam |
| Sayı | Dilin ondalık ve binlik işaretleriyle yazılmış, sınırlar içindeki sayı | Kesir basamaklarıyla birlikte tam sayı: iki basamakta `1.234,50` için `123450` |
| Tarih | Takvimde bulunan, verilen ilk ve son günün arasındaki gün | Yıl, ay ve gün |

- Zorunlu olmayan boş alan hata değildir. Yalnız boşluk ve görünmeyen karakter içeren alan boş sayılır.
- Başka dilin işaretleriyle yazılan sayı çevrilmez, reddedilir. Çok uzun sayı okunamadı sayılmaz, sınır hatası alır.
- Kullanıcı alana girince sayının binlik işaretleri kalkar, çıkınca geri gelir. Yazarken veya yapıştırırken konan işarete dokunulmaz; `12.5` yazısındaki noktayı atmak sayıyı sessizce `125` yapardı. Sıfırla başlayan `0.500` binlik sayılmaz, reddedilir. Sayı alanı harfi ayıklamaz; harfi atılan `1e5` sessizce `15` olurdu. Hata alandan çıkınca görünür.
- Alana sığmayan yapıştırılmış yazı kesilmez, reddedilir. Kesilen numara veya adres başkasınınki olabilir.
- Dil değişince okunabilen sayı ve tarih yeni yazıma çevrilir; sınırı aşan değer de çevrilir.
- En küçük sınırı en büyüğünden büyük olan kural, açık bir iletiyle programı durdurur.
- Arap rakamları (`١٢٣` ve `۱۲۳`) sayı, tarih, telefon ve kimlik numarasında okunur.
- Türkiye ve Kuzey Amerika telefonlarında ülke kodundan sonra 10 rakam beklenir. 444'lü yedi rakamlı numaralar geçerlidir. Öteki ülkelerde yalnız uzunluk denetlenir: ülke koduyla birlikte 7 ile 15 rakam. Alan ve operatör kodlarının listesi tutulmaz. 112 gibi kısa numaralar kabul edilmez.
- Telefon yazarken gruplanır: Türkiye'de `0312 000 00 00`, 444'lü numarada `444 1 000`, Kuzey Amerika'da `+1 202 555 0100`. Öteki ülkelerde kullanıcının ayırdığı kalır. Alandan çıkınca ülke kodu eklenir: `+90 312 000 00 00`.
- Telefonun başındaki `00`, `+` sayılır. `+` yalnız başta yazılır, `(0)` ve `+90` sonrasındaki sıfır atılır. En çok 15 rakam yazılır; dolu kutunun ortasına yazılan rakam sondakini silmez. Okurken fazla rakam veya harf atılmaz, numara reddedilir.
- E-postanın alan adında en az bir nokta bulunur. Türkçe ve başka alfabelerdeki harfler kabul edilir. Büyük ve küçük harfler yazıldığı gibi saklanır.
- Sayı ve tarih yazımı seçilen dilden gelir. Türkçede `1.234,50` ve `25.12.2026`, İngilizcede `1,234.50` ve `12/25/2026`, Arapçada `1,234.50` ve `25/12/2026` yazılır. Uygulama başka bir yazım da verebilir.
- Bugünün tarihini paket kendisi okumaz, uygulama verir.
- E-postanın, telefonun ve kimlik numarasının yalnız biçimi denetlenir; gerçekten var olduğu bilinmez.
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
| `invalid_number` | Yazılan sayı okunamadı | Kesir basamaklarının sayısı |
| `too_small`, `too_large` | Sayı sınırın dışında | Sınır |
| `invalid_date` | Tarih okunamadı veya takvimde yok | |
| `too_early`, `too_late` | Tarih sınırın dışında | Sınır |

Yayımlanan bir kodun adı ve anlamı değişmez. Yeni kod eklenebilir; Rust'taki tür, kullanan kodun bozulmaması için yeni değere açık tanımlanır.

## Uygulamanın kendi kuralları

Uygulama kendi kuralını ve hata kodunu Rust ile ekler. İki tür kural vardır:

- **Alan kuralı** yalnız kendi alanının okunan değerini görür. Alanın hazır denetiminden sonra çalışır.
- **Form kuralı** bütün alanları görür ve hatayı seçtiği alana yazar. “Bitiş, başlangıçtan önce olamaz.” gibi denetimler içindir. İlgili alanlardan birinden çıkınca ve gönderirken çalışır.

Uygulamanın kuralı değeri yalnız kabul eder veya reddeder; yazılanı düzeltmez. Kotlin ile kural yazılmaz.

## Hazır cümleler

`turevia-messages` her kod için Türkçe, İngilizce ve Arapça birer cümle verir. Cümle sorunun nasıl düzeltileceğini söyler: “Bu alanı doldurun.”, “En az 3 karakter yazın.” Uygulama istediği kodun cümlesini değiştirebilir. Bir dilde cümlesi eksik olan kod derlemeyi durdurur. Uygulamanın eklediği kodun cümlesini uygulama verir.

## Başka diller

Türkçe, İngilizce ve Arapça hazır gelir, liste kapalı değildir. Bir dil; sayı yazımından, tarih yazımından ve yazı yönünden oluşur. Uygulama kendi dilini bu üç bilgiyle tanımlar, hata cümlelerini de kendisi verir. Cümlelerden biri eksikse uygulama derlenmez.
