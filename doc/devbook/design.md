# Turevia 0.1.0 tasarımı

Turevia, Rust ile web, masaüstü ve telefon uygulaması geliştirenler için açık kaynak bir kütüphane ailesidir. Bu belge ilk sürümde nelerin bulunduğunu, parçaların nasıl ayrıldığını ve sürümün ne zaman tamam sayılacağını anlatır.

## Amaç

Bir geliştirici form alanının kuralını bir kez yazar. Aynı kural tarayıcıda, Windows'ta ve Android'de aynı sonucu verir. Yalnız doğrulama isteyen bir servis hiçbir ekran kütüphanesi indirmez.

Genel amaçlı doğrulama paketlerinden farkı üç noktadadır:

- Türkiye'ye özgü bilgileri tanır: T.C. kimlik numarası, telefon, sayı ve tarih yazımı.
- Her hata için hem değişmeyen bir kod hem de Türkçe, İngilizce ve Arapça hazır cümle verir.
- Doğrulama ile form ekranı arasındaki davranışı da üstlenir: hatanın ne zaman görüneceği, odağın nereye gideceği, ikinci gönderimin nasıl engelleneceği.

## Kapsam

### İlk sürümde olanlar

- Doğrulama: zorunlu alan, metin uzunluğu, e-posta, telefon, T.C. kimlik numarası, sayı ve tarih.
- Hata kodları ve üç dilde hazır hata cümleleri.
- Form davranışı.
- Dört ekran parçası: metin kutusu, onay kutusu, düğme ve bunları etiket, açıklama ve hatayla birleştiren form alanı.
- Açık ve koyu görünüm, sağdan sola yazılan dillerde doğru yerleşim.
- Web, Windows ve Android'de çalışan aynı profil formu örneği.
- Türkçe, İngilizce ve Arapça kullanım kitabı.

### İlk sürümde olmayanlar

- iPhone, macOS ve Linux uygulamaları.
- Takvim penceresi, seçim listesi, tablo ve menü. Sayı ve tarih metin kutusuna yazılır.
- Sunucuda çizilen web sayfası.
- Ağ istekleri, oturum açma, önbellek ve veritabanı.
- Yeni bir çizim altyapısı.

### Kaçınılacak sonuçlar

- Aynı kuralın iki yerde yazılması.
- Doğrulama paketinin bir ekran kütüphanesine bağlanması.
- Denenmemiş bir platformun destekleniyor diye duyurulması.

## Temel ilkeler

| İlke | Bu projedeki karşılığı |
| --- | --- |
| Tek doğru kaynak (SSOT) | Her kural, hata kodu, cümle, renk ve sürüm numarası tek dosyada tanımlanır. Öteki yerler onu okur veya ondan üretilir. |
| Tekrar etmeme (DRY) | Ekran her platformda ayrı çizilir. Doğrulama ve form davranışı ekran koduna yazılmaz. |
| Açık sorumluluklar (SOLID) | Her paketin tek görevi vardır. Bağımlılık hep ekrandan kurala doğrudur; kural ekranı bilmez. |

Bugün aynı görünen iki işlem farklı nedenlerle değişecekse birleştirilmez. Ortak bir paket, en az iki kullanıcısı varsa açılır.

## Değerlendirilen yollar

| Yol | Kazancı | Bedeli |
| --- | --- | --- |
| Her platforma kendi ekranı, ortak kurallar | Ekran bulunduğu sistemin alışkanlıklarına uyar. Bir ekran kütüphanesi değişirse yalnız o paket yeniden yazılır. | Her ekran parçası üç kez yazılır. Android ekranı Kotlin ile yazılır ve crates.io'dan kurulamaz. |
| Dioxus ile tek ekran kodu | Ekran bir kez, yalnız Rust ile yazılır. | Bütün platformlar tek kütüphaneye bağlanır. |
| İlk sürümde yalnız web ve Windows | Her şey Rust ile yazılır ve crates.io'dan kurulur. | Telefon vaadi ilk sürümde karşılanmaz. |

Birinci yol seçildi. İlk sürümde dört ekran parçası bulunduğu için ayrı yazmanın yükü küçüktür; asıl emek isteyen kurallar ve form davranışı ortaktır.

## Depo düzeni

```text
crates/
  turevia-validation/   kurallar ve hata kodları
  turevia-messages/     hazır hata cümleleri
  turevia-form/         form davranışı
  turevia-theme/        renkler ve ölçüler
  turevia-web/          web ekran parçaları
  turevia-desktop/      masaüstü ekran parçaları
  turevia-android/      kuralları Kotlin'e açan köprü
  turevia/              seçilen paketleri tek adla veren giriş paketi
android/                Kotlin ekran parçaları
examples/profile/       örnek form: ortak tanım, web, desktop, android
tools/                  denetim ve derleme betikleri
doc/devbook/            geliştirme belgeleri, Türkçe
doc/userbook/           kullanım kitabı: tr, en, ar
```

Depoda tek bir Cargo çalışma alanı ve tek bir `Cargo.lock` bulunur.

### Paketler

| Paket | Görevi | Bağlı olduğu Turevia paketleri | Yayın |
| --- | --- | --- | --- |
| `turevia-validation` | Yazılanı okur, düzeltir ve denetler; hatayı kodla bildirir | Yok | crates.io |
| `turevia-messages` | Hata kodunu seçilen dilde cümleye çevirir | validation | crates.io |
| `turevia-form` | Alanların değerini, görünen hatayı ve gönderme durumunu tutar | validation | crates.io |
| `turevia-theme` | Renkleri ve ölçüleri tanımlar; CSS ve Kotlin karşılıklarını üretir | Yok | crates.io |
| `turevia-web` | Leptos ile yazılan ekran parçaları | validation, form, theme | crates.io |
| `turevia-desktop` | Iced ile yazılan ekran parçaları | validation, form, theme | crates.io |
| `turevia-android` | UniFFI ile kuralları, formu ve cümleleri Kotlin'e açar | validation, messages, form | Yayımlanmaz |
| `turevia` | Paketleri özellik adıyla açar; kendi kodu yoktur | Seçilenler | crates.io |

`turevia-validation`, `turevia-messages`, `turevia-form` ve `turevia-theme` başka üreticinin paketine bağlı değildir. Kütüphane paketleri içinde Leptos'a yalnız `turevia-web`, Iced'e yalnız `turevia-desktop`, UniFFI'ye yalnız `turevia-android` bağlıdır.

Giriş paketinin özellikleri `validation`, `messages`, `form`, `web` ve `desktop` adlarını taşır. Hiçbiri kendiliğinden açık değildir. `web` ve `desktop`, `form` özelliğini de açar.

## Doğrulama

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

- Zorunlu olmayan boş alan hata değildir.
- Arap rakamları (`١٢٣` ve `۱۲۳`) sayı, tarih, telefon ve kimlik numarasında okunur.
- Türkiye ve Kuzey Amerika telefonlarında ülke kodundan sonra 10 rakam beklenir. 444'lü yedi rakamlı numaralar geçerlidir. Öteki ülkelerde yalnız uzunluk denetlenir: ülke koduyla birlikte 7 ile 15 rakam. Alan ve operatör kodlarının listesi tutulmaz. 112 gibi kısa numaralar kabul edilmez.
- E-postanın alan adında en az bir nokta bulunur. Türkçe ve başka alfabelerdeki harfler kabul edilir. Büyük ve küçük harfler yazıldığı gibi saklanır.
- Sayı ve tarih yazımı seçilen dilden gelir. Türkçede `1.234,50` ve `25.12.2026`, İngilizcede `1,234.50` ve `12/25/2026`, Arapçada `1,234.50` ve `25/12/2026` yazılır. Uygulama başka bir yazım da verebilir.
- Bugünün tarihini paket kendisi okumaz, uygulama verir.
- E-postanın, telefonun ve kimlik numarasının yalnız biçimi denetlenir; gerçekten var olduğu bilinmez.
- İstemcideki doğrulama sunucudaki denetimin yerini tutmaz.

### Hata kodları

Hata; kodu ve gerekiyorsa sınır değerini taşır. Kullanıcının yazdığı bilgiyi taşımaz, böylece hata kaydına kişisel veri girmez.

| Kod | Anlamı | Taşıdığı değer |
| --- | --- | --- |
| `required` | Zorunlu alan boş | |
| `too_short`, `too_long` | Metin kısa veya uzun | Sınır |
| `invalid_email` | E-posta biçimi yanlış | |
| `invalid_phone` | Telefon biçimi yanlış | |
| `invalid_identity_number` | Kimlik numarası yanlış | |
| `invalid_number` | Yazılan sayı okunamadı | |
| `too_small`, `too_large` | Sayı sınırın dışında | Sınır |
| `invalid_date` | Tarih okunamadı veya takvimde yok | |
| `too_early`, `too_late` | Tarih sınırın dışında | Sınır |

Yayımlanan bir kodun adı ve anlamı değişmez. Yeni kod eklenebilir; Rust'taki tür, kullanan kodun bozulmaması için yeni değere açık tanımlanır.

### Uygulamanın kendi kuralları

Uygulama kendi kuralını ve hata kodunu Rust ile ekler. İki tür kural vardır:

- **Alan kuralı** yalnız kendi alanının okunan değerini görür. Alanın hazır denetiminden sonra çalışır.
- **Form kuralı** bütün alanları görür ve hatayı seçtiği alana yazar. “Bitiş, başlangıçtan önce olamaz.” gibi denetimler içindir. İlgili alanlardan birinden çıkınca ve gönderirken çalışır.

Uygulamanın kuralı değeri yalnız kabul eder veya reddeder; yazılanı düzeltmez. Kotlin ile kural yazılmaz.

### Hazır cümleler

`turevia-messages` her kod için Türkçe, İngilizce ve Arapça birer cümle verir. Cümle sorunun nasıl düzeltileceğini söyler: “Bu alanı doldurun.”, “En az 3 karakter yazın.” Uygulama istediği kodun cümlesini değiştirebilir. Bir dilde cümlesi eksik olan kod derlemeyi durdurur. Uygulamanın eklediği kodun cümlesini uygulama verir.

### Başka diller

Türkçe, İngilizce ve Arapça hazır gelir, liste kapalı değildir. Bir dil; sayı yazımından, tarih yazımından ve yazı yönünden oluşur. Uygulama kendi dilini bu üç bilgiyle tanımlar, hata cümlelerini de kendisi verir. Cümlelerden biri eksikse uygulama derlenmez.

## Form davranışı

Davranış `turevia-form` paketindedir ve ekran kütüphanesi bilmez. Üç platformun ekranı da aynı olayları iletir ve aynı durumu gösterir.

```rust
let mut form = Form::new(Locale::TURKISH, [
    Field::text("name").required(),
    Field::email("email").required(),
    Field::phone("phone"),
    Field::checkbox("news"),
]);

form.write("email", "ad@");   // kullanıcı yazdı
form.leave("email");          // kullanıcı alandan çıktı
form.error("email");          // görünecek hata: invalid_email
form.submit();                // değerler veya odaklanacak ilk hatalı alan
form.finish(saved);           // kayıt bitti: başarılı veya başarısız
```

Örnek, tasarlanan kullanımı gösterir. Adlar korunur; dönüş türlerinin ayrıntısı geliştirirken belirlenir.

- Kullanıcı bir alana ilk kez yazarken hata görünmez. Alandan çıkınca denetlenir.
- Hatası görünen alan yazdıkça yeniden denetlenir ve düzeldiği anda hata kalkar.
- Gönderirken bütün alanlar denetlenir. Hata varsa hepsi görünür ve odak ilk hatalı alana gider.
- Tek satırlık kutuda Enter, gönderme düğmesinin işini yapar.
- Kayıt sürerken ikinci gönderim başlamaz ve alanlar değiştirilemez.
- Kayıt başarısız olursa yazılanlar korunur ve yeniden gönderilebilir. Hatanın metnini uygulama verir.
- Sunucudan dönen alan hatası `form.reject("email", kod)` ile alana yazılır; kullanıcı alanı değiştirince kalkar.
- Dil değişince hata kodu aynı kalır, cümle değişir. Doğru okunan sayı ve tarih yeni dilin yazımına çevrilir.
- Hata ayıklama çıktısında alanların değeri görünmez.

## Ekran parçaları

| Parça | Davranışı |
| --- | --- |
| Metin kutusu | Etiketi kutu doluyken de görünür. Bilginin türüne uygun ekran klavyesini açar. Yazılan düzeltilince imleç aynı iki karakterin arasında kalır. |
| Onay kutusu | Etikete dokununca ve boşluk tuşuyla değişir. |
| Düğme | Olağan, pasif ve bekleyen hâlleri vardır. Beklerken basılmaz ve beklediğini ekran okuyucuya bildirir. |
| Form alanı | Etiketi, açıklamayı ve hatayı kutuya bağlar. Hata varsa açıklamanın yerini alır. Hata yalnız renkle anlatılmaz. |

- Parçaların içinde hazır yazı yoktur; yazıyı uygulama verir.
- Her parça tek başına kullanılabilir. Kendi doğrulamasını yazan uygulama değeri, hatayı ve olay işleyicisini doğrudan verir; `turevia-form` kullanmak zorunda değildir.
- Her parça klavyeyle ve ekran okuyucuyla kullanılır.
- Web'de tarayıcının kendi form öğeleri, Android'de Material parçaları kullanılır.
- Iced ekran okuyucuya bilgi vermez. `turevia-desktop` bu bağı AccessKit ile kurar ve gerekli sistem çağrılarını tek bir dosyada toplar. Öteki paketlerde elle yazılmış `unsafe` kod bulunmaz.
- Windows'ta ekran okuyucu, Arapça yerleşim ve klavye kullanımı sürümün zorunlu koşuludur. Iced'in yayımlanmış sürümü kullanılır, kopyası çıkarılıp değiştirilmez. Metin kutusunda imlecin yerinin ve seçili harflerin okunmaması kabul edilen sınırdır ve kitapta yazar.

## Görünüm

Renkler ve ölçüler `turevia-theme` içinde Rust sabiti olarak tanımlanır. Web'in CSS değişkenleri ve Android'in Kotlin renkleri bu sabitlerden üretilir; masaüstü onları doğrudan kullanır.

- Bir açık, bir koyu görünüm bulunur. Seçilmemişse sistemin ayarına uyulur.
- Uygulama vurgu rengini değiştirebilir.
- Yazı ile zemini arasındaki karşıtlık en az 4,5'e 1'dir ve testle denetlenir.
- Sistemin yazı tipi kullanılır; depoda yazı tipi dosyası bulunmaz.

## Platformlar

| Platform | Kütüphane | Denendiği yer |
| --- | --- | --- |
| Web | Leptos, WebAssembly | Chrome ve Firefox |
| Windows | Iced | Windows 11, 64 bit |
| Android | Jetpack Compose, UniFFI | Android 11 ve üstü; ARM telefon ve Intel tabanlı sanal telefon |

Android parçaları `android/` klasöründe bir Gradle kitaplığıdır. Kotlin paketinin adı `io.github.atifdag.turevia` olur. Bir Android uygulaması şöyle kurulur:

1. Uygulama depoyu sürüm etiketiyle indirir.
2. Form tanımını ve kendi kurallarını küçük bir Rust paketinde yazar. Bu paket `turevia-android` üzerine kurulur ve UniFFI'yi kendisi de ekler. Aynı form tanımı web ve masaüstü uygulamasında da kullanılır.
3. Depodaki derleme betiği bu paketi Android için derler ve Kotlin kodunu üretir.
4. Uygulama ekranını Kotlin ile, `android/` klasöründeki parçalarla kurar.

Bunun için bilgisayarda Rust, Android SDK, NDK, JDK ve Gradle bulunur. Derlenmiş hazır kitaplık dağıtılmaz. Örnek uygulama aynı yolu izler, adımları kullanım kitabı anlatır.

Belgelerde her platformun durumu ayrı yazılır: denendi, yalnızca derlendi veya desteklenmiyor.

## Örnek uygulama

Profil formunda ad, e-posta, isteğe bağlı telefon, isteğe bağlı doğum tarihi ve bildirim tercihi bulunur. Alanların tanımı, etiketleri ve sahte kayıt işlemi ortak pakettedir; üç uygulama yalnız ekranı çizer. Kayıt hiçbir yere gönderilmez. Kısa bir bekleme ve istenirse hata üretir. Dil ve görünüm uygulamanın içinden değişir.

## Belgeler ve dil

- Kod açıklamaları, README ve `doc/devbook` sade Türkçeyle, Türkçe karakterlerle yazılır. Gereksiz teknik terim kullanılmaz.
- Koddaki adlar İngilizcedir.
- `doc/userbook` Türkçe, İngilizce ve Arapçadır. Kaynak metin Türkçedir. Bir özellik değiştiğinde üç dil aynı işte güncellenir.
- README'nin başında İngilizce ve Arapça kitabın bağlantısı bulunur.
- Kitaptaki Rust örnekleri testlerle birlikte derlenir.

## Lisans

Proje `MIT OR Apache-2.0` ile dağıtılır; kullanan ikisinden birini seçer. Telif sahibi Atıf DAĞ'dır. Lisans metinleri depo kökünde ve yayımlanan her paketin içinde bulunur. Katkılar aynı koşullarla kabul edilir.

## Denetimler

Denetimlerin tek kaynağı `tools/check.sh` dosyasıdır; geliştirici de GitHub Actions da onu çalıştırır.

- Biçim, derleyici uyarıları, testler ve belge üretimi.
- Giriş paketinin her özelliğinin tek başına ve birlikte derlenmesi.
- Yalnız doğrulama seçildiğinde bağımlılık listesinde başka üreticinin paketi varsa hata verilmesi.
- `Cargo.toml` içinde yazan en düşük Rust sürümüyle derleme.
- Web parçalarının Chrome ve Firefox'ta test edilmesi.
- Android kitaplığının ve örneğinin derlenmesi.

Doğrulama örnekleri tek bir dosyadadır. Rust testi, tarayıcı testi ve Android testi aynı dosyayı okur ve aynı sonucu bekler.

## Kabul koşulları

| Durum | Beklenen sonuç |
| --- | --- |
| Ad yalnız boşluktan oluşuyor | `required` döner, odak ada gider. |
| Ad “Çağrı”, e-posta doğru | Türkçe harfler korunur, kayıt bir kez çağrılır. |
| Düğmeye art arda basılıyor | İlk kayıt bitmeden ikincisi başlamaz. |
| Kayıt başarısız oluyor | Yazılanlar korunur, yeniden denenebilir. |
| Dil değişiyor | Kod aynı kalır, cümle ve yazım değişir. |
| Dil Arapça | Form sağdan sola dizilir, telefon ve e-posta soldan sağa yazılır. |
| Yalnız klavye kullanılıyor | Form baştan sona doldurulur ve gönderilir. |
| Ekran okuyucu kullanılıyor | Etiket, açıklama, hata ve bekleme durumu okunur. |
| Android'de ekran klavyesi açık | Yazılan alan ve hatası görünür kalır. |
| Boş bir projeye yalnız doğrulama ekleniyor | Hiçbir ekran kütüphanesi indirilmez. |

Bu durumlar üç platformda denenir. Ekran okuyucu denemesi web'de ve Windows'ta Windows Ekran Okuyucusu, Android'de TalkBack ile yapılır. Sesli okumayı ve gerçek Android telefondaki denemeyi proje sahibi, hazır bir adım listesiyle yapar; sürüm bu denemeler geçince yayımlanır. Sonuçlar kullanılan sürümlerle birlikte `doc/devbook/platforms.md` dosyasına yazılır.

## Geliştirme sırası

1. **Temel:** Çalışma alanı, lisanslar, README, denetim betiği ve GitHub Actions. En riskli iki konu burada küçük birer denemeyle sınanır: Iced metin kutusunun ekran okuyucuya bağlanması ve uygulamanın Rust paketinin Android'den çağrılması. Deneme kodu depoya girmez.
2. **Kurallar:** Doğrulama ve hazır cümleler.
3. **Form ve görünüm:** Form davranışı, renkler ve ölçüler.
4. **Web:** Ekran parçaları ve örnek form.
5. **Windows:** Ekran parçaları, ekran okuyucu bağı ve örnek form.
6. **Android:** Köprü, ekran parçaları ve örnek form.
7. **Yayın hazırlığı:** Üç dilde kitap, sürüm notları ve yayın provası.

Her adım çalışan ve denetimlerden geçen bir sonuçla biter. crates.io'da yayın ayrı bir onayla ve proje sahibinin hesabıyla yapılır. Yayından önce paket adlarının boş olduğu yeniden kontrol edilir.

## Geliştirene bırakılanlar

- Kütüphanelerin sürümleri ve en düşük Rust sürümü. En düşük sürümü bağımlılıkların istediği en yüksek sürüm belirler.
- Renklerin kendisi. Karşıtlık sınırına uyulur.
- Dosyaların paket içindeki dağılımı ve genel olmayan adlar.
- Test araçlarının seçimi.
