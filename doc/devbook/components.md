# Ekran parçaları ve görünüm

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
