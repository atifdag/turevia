# Veri davranışı

Davranış `turevia-data` paketindedir ve ekran kütüphanesi bilmez. Bütün platformların ekranı aynı olayları iletir ve aynı durumu gösterir.

## Tablo

```rust
let mut table = Table::new([
    Column::text("name"),
    Column::choice("city").filtered(),
    Column::number("orders", 0).filtered(),
    Column::date("joined").hidden(),
]);

// Kullanıcı başlığa bastı.
// The user pressed a heading.
table.press_heading("orders", false);
// Kullanıcı arama kutusuna yazdı.
// The user typed into the search box.
table.search("ada");
// Süzülen ve sıralanan kayıtların yerleri.
// The places of the filtered and sorted records.
let found = table.found(&rows, &Locale::TURKISH);
// Açık sayfadakiler.
// The ones on the open page.
let open = &found[table.range(found.len())];
```

`Table` yalnız kullanıcının seçimlerini tutar; kayıtlar uygulamadadır. Kayıtlar uygulamanın elindeyse `found` süzer ve sıralar. Sunucudan sayfa sayfa geliyorsa gelen sayfayı ve bekleyen soruyu `Remote` tutar; ağ isteğini uygulama yapar.

- Soru, `query` sonucu değişince doğar. Satır seçmek ve sütun gizlemek soru doğurmaz. Arama yazısı değişince 300 milisaniye beklenir; öteki değişiklikler hemen sorulur.
- Her soru öncekini geçersiz kılar. Ekran, yanıtı beklenirken geçersizleşen soruyu göndermez, geç gelen yanıtı işlemez.
- Yenileme sırasında eldeki satırlar yerinde kalır. Hata gelince satırların yerinde cümlesi ve “Yeniden dene” düğmesi durur.
- Açık sayfa silinen kayıtlar yüzünden boş kalırsa son dolu sayfa istenir.
- “Daha fazla göster” yolunda araya giren yeni kayıt yüzünden iki kez gelen satır bir kez gösterilir.
- Dışa aktarma, `Gather` ile bütün kayıtları parça parça ister; sınır aşılırsa kullanıcıya dosyanın eksik olduğu söylenir.

### Sütunlar ve hücreler

Sütunun tek bir adı ve bir türü vardır. Tür; yazımı, hizayı, sıralamayı ve filtreyi belirler. Başlık yazısı dile bağlı olduğu için sütunda değil ekrandadır.

| Tür | Hücrenin değeri | Hiza | Filtre |
| --- | --- | --- | --- |
| `text` | Metin | Baş | Yok |
| `choice` | Kısa ad ve görünen yazı | Baş | Seçeneklerden bir veya birkaçı |
| `number`, `money` | Tam sayı; parada en küçük birim | Son | En az ve en çok |
| `date` | Gün | Baş | İlk ve son gün |
| `time`, `date_time` | Saat; gün ve saat | Baş | Yok |

- İlk sütun satırın adıdır: gizlenmez, yeri değişmez.
- Boş hücre ekranda “-” olarak görünür.
- `hidden` sütunu kullanıcı açana kadar gizler, `unsorted` başlığına basılmasını kapatır, `filtered` filtre çubuğuna koyar.

### Sıralama

- Başlığa ilk basış küçükten büyüğe, ikincisi büyükten küçüğe sıralar, üçüncüsü uygulamanın sırasına döner.
- Shift ile basış veya sıralama menüsü öteki sütunları korur ve bunu sona ekler. Birden çok sütunda başlık, sütunun sırasını da yazar.
- Metin [dilin alfabesine](locale.md#sıralama) göre dizilir. Boş hücreler iki yönde de sondadır. Eşit kayıtların yeri değişmez.

### Arama ve filtre

- Arama bütün sütunlarda, ekranda yazıldığı biçimde arar; gizli sütunlar da aranır.
- Bir filtrenin değerlerinden birine uyan kayıt geçer; birden çok filtre varsa hepsine uymalıdır. Değeri seçilmemiş filtre kimseyi elemez.
- Yazılan ve işaretlenen listeyi hemen süzer. Arama, filtre, sıralama veya sayfadaki satır sayısı değişince ilk sayfaya dönülür.

### Sayfalar

Sayfada 10, 25, 50 veya 100 satır olur; başlangıç 25'tir, uygulama başka sayılar verebilir. Kayıt azalınca kalan son sayfa görünür.

### Seçim

- Seçilenler kısa adlarıyla tutulur; sayfa, sıralama veya filtre değişince korunur.
- Başlıktaki kutu açık sayfanın hepsini seçer veya bırakır; bir bölümü seçiliyse ne işaretli ne boş görünür.
- Shift ile basış, son basılan satırdan bu satıra kadar olanları seçer.

### Sütun ayarları

Kullanıcı sütunu gizler, sırasını ve genişliğini değiştirir. `layout` bunları sayfadaki satır sayısıyla birlikte tek satır yazıya çevirir, `set_layout` geri okur. Tanınmayan sütun yok sayılır, yazıda bulunmayan yeni sütun kendi yerinde görünür; böylece uygulamanın yeni sürümü eski ayarı bozmaz.

## Grafik

```rust
let texts = ShopTexts::of(&locale);
let chart = Chart::new(ChartKind::Columns, ColumnKind::Money(Currency::LIRA), ["2025", "2026"])
    .with(texts.izmir, [18_400_000, 20_100_000])
    .with(texts.ankara, [Some(21_500_000), None]);
```

`Chart` değerleri tutar ve çizilecek yerleri 0 ile 1 arasında verir; ekran bunları kendi ölçüsüne çevirir. Değer tablodaki gibi tam sayıdır ve sütun türüyle yazılır; `unit` arkasına birim ekler.

| Tür | Ne için |
| --- | --- |
| `Columns` | Birkaç şeyi yan yana karşılaştırmak |
| `Stacked` | Bütünü ve bölümlerini birlikte göstermek |
| `Bars` | Adı uzun olan şeyleri karşılaştırmak |
| `Lines` | Zamanla değişimi göstermek |
| `Areas` | Zamanla değişen miktarı göstermek |
| `Ring` | Bir bütünün bölümlerini göstermek; her serinin toplamı bir dilimdir |

- Değer ekseni yuvarlak sayılarda durur ve en çok altı aralığa bölünür. Sütun, çubuk ve alan sıfırdan başlar; yalnız birbirine yakın değerlerin çizgisi sıfırdan başlamayabilir.
- Bilinmeyen değer çizilmez, çizgi orada kesilir, okununca “-” yazar. Halkada sıfır ve eksi değerin dilimi olmaz.
- En çok sekiz seri olur; fazlası “Diğer” adıyla toplanır. Seri rengini eklenme sırasından alır; serileri değişen grafikte `with_color` her serinin rengini sabit tutar.
- Tek serili grafikte renk açıklaması yoktur, onu grafiğin başlığı anlatır.

## Değişim ve eğilim

`Change::between` iki değerin farkını yüzde olarak verir; önceki değer sıfır veya eksiyse vermez. Artış iyi sayılır, `lower_is_better` tersine çevirir. `trend` küçük çizginin noktalarını verir; en küçük değer altta, en büyük değer üsttedir.

## Ağaç

`Tree` açık dalları, odaktaki ve seçili satırı tutar; satırlar uygulamadadır. `TreeItem::later` ile verilen dalın içeriği açılınca yüklenir.

| Olay | Sonuç |
| --- | --- |
| `In` | Kapalı dalı açar, açık dalın ilk satırına iner |
| `Out` | Açık dalı kapatır, kapalıysa üst dala çıkar |
| `Up`, `Down`, `First`, `Last` | Görünen satırlar arasında gezer |

- Soldan sağa dilde sağ ok `In`, sol ok `Out`tur; sağdan sola dilde yer değiştirirler.
- Gezinmek seçmez; Enter, boşluk veya basmak seçer. Seçilen satırın üstündeki dallar açılır.
- İçinde odak olan dal kapanınca odak dala geçer.

## Konum yolu

`path` kökten seçili satıra kadar olan adımları verir. Yer yetmeyince `hidden_steps` ortadaki adımları menüye alır; ilk ve son adım hep görünür.

## Pano

`Board` on iki sütunda duran kutuların yerini, boyunu, kapalı ve gizli olanlarını tutar.

- Taşınan veya boyu değişen kutu istenen yerde durur; ötekiler onun altına iner. Sonra bütün kutular, sıraları değişmeden boş kalan yere doğru yukarı toplanır.
- Kenarından çekilen kutunun karşı kenarı yerinde kalır.
- Kutu en küçük boyundan küçülmez, sütunların dışına çıkmaz. Kapalı kutu bir satırdır; açılınca eski boyuna döner.
- Gizlenen kutu yeniden eklenince en alta gelir.
- Dar yerde kutular okuma sırasıyla tek sütuna iner; taşımak komşusuyla yer değiştirmektir.
- `layout` yerleşimi saklanacak tek satır yazıya çevirir, `set_layout` geri okur. Tanınmayan kutu yok sayılır, yazıda bulunmayan kutu kendi yerinde kalır.

## Hesap tablosu

`Sheet` kayıtları, üzerinde durulan hücreyi, seçimi, açık hücreyi ve kaydedilmemiş değişiklikleri tutar. Hücre değeri kendi türüyle durur; okunamayan yazı hatasıyla birlikte olduğu gibi kalır.

| Tuş | Gezerken | Hücre açıkken |
| --- | --- | --- |
| Oklar, Home, End | Hücreden hücreye geçer; Shift ile seçimi büyütür | Kutunundur |
| Enter | Hücreyi açar, açma kapama hücresini çevirir | Alttaki hücreye geçer |
| F2 | Hücreyi açar | Etkisizdir |
| Tab | Tablodan çıkar | Sonraki hücreye geçer, Shift ile öncekine |
| Esc | Etkisizdir | Eski değeri geri getirir |
| Harf, rakam | Hücreyi açar ve eski değerin yerine geçer | Yazılır |
| Delete | Seçili hücreleri boşaltır | Kutunundur |
| Ctrl veya Cmd ile A, C, V, Z | Hepsini seçer, kopyalar, yapıştırır, son işi geri alır | Kutunundur |

- Yazılan, hücreden çıkınca [doğrulama kuralıyla](validation.md) okunur.
- `growing` tablonun sonunda boş bir satır durur; yazılınca yeni kayıt olur. Hiçbir şey yazılmayan yeni kayıt kalmaz.
- Yapıştırma seçimin başından yerleşir ve tek iştir; en çok 1.000 satır alınır. Okunur sütuna denk gelen hücre ile listede bulunmayan seçenek yapıştırılmaz ve sayısı bildirilir.
- Son 50 iş geri alınır. Değişiklikleri bırakmak da geri alınabilir.
- Silinen kayıt kaydedilene kadar üstü çizili durur ve geri getirilebilir; yeni kayıt hemen gider.
- Kaydet bütün değişiklikleri birlikte verir. Hatalı hücre varken vermez, o hücreye gidilir.
- Tablonun altında üzerinde durulan hücrenin hatası yazar. O hücre doğruysa ilk hatalı hücrenin sütunu, satır numarası ve hatası yazar.

## Dışa aktarma

`turevia-export` içindeki `Report` kayıtları başlıkları ve türleriyle taşır; dosyanın adı raporun adıdır.

- Tablodan görünen sütunlar ekrandaki sırayla girer. Seçili satır varsa yalnız onlar, yoksa bütün sayfalardaki süzülen kayıtlar girer.
- Hesap tablosundan kaydedilmemiş değişiklikler de girer; silinecek satırlar girmez.
- Excel dosyasında sayı, tutar, tarih ve açma kapama gerçek değerdir. Başlık satırı yerinde durur ve süzülebilir. `=` ile başlayan yazı formül olmaz. Sağdan sola dilde sayfa sağdan başlar.
- Kâğıt A4'tür; sütunlar dik sayfaya sığmazsa sayfa yan döner, sığmayan yazı alt satıra iner. Başlık satırı her sayfada yinelenir, altta sayfa numarası durur.
- Web'de ve masaüstünde PDF, tarayıcının yazdırma penceresinden saklanır. Sayfayı `Report::paper` bir kez kurar; hiçbir ortam kendi yazdırma düzenini yazmaz.
- Masaüstünde Excel dosyası İndirilenler klasörüne yazılır ve var olan dosyayı ezmez. Yazdırma sayfası yalnız kullanıcının okuyabildiği geçici bir dosyadır, bir dakika sonra silinir.
- Telefonda Excel dosyasının yerini kullanıcı telefonun dosya penceresinde seçer; PDF telefonun yazdırma penceresinden saklanır.
