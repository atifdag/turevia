# Hazır ekranların davranışı

Davranış `turevia-screens` paketindedir ve ekran kütüphanesi bilmez. Kayıtları uygulama saklar; paket neyin göründüğünü, seçili olduğunu ve kullanıcının ne yaptığını tutar.

## Günler

Listede bugünkü kaydın saati, dünkü kaydın “Dün” sözü, daha eskisinin tarihi yazar. Bugünün hangi gün olduğunu uygulama verebilir; vermezse cihazın günü kullanılır.

## İş panosu

- Kart bir sütunda, sütun içinde bir sıradadır. Var olmayan karta veya sütuna taşıma bir şey değiştirmez.
- Kart yana taşınınca aynı sıraya, sütun o kadar uzun değilse sona girer.
- Pano süzülünce sütunlar kalır, uymayan kartlar gizlenir. Süzülmüş panoda taşınan kart, orada altında duran kartın önüne girer; gizli kartların sırası değişmez.
- Oklar kartlar arasında gezer ve boş sütunu atlar. Ctrl veya Cmd ile birlikte oklar kartı taşır.

## Takvim

```rust
let mut agenda = Agenda::new(day, Weekday::Monday);
// Kullanıcı sonraki aya geçti.
// The user went to the next month.
agenda.turn(1);
let weeks = agenda.weeks(&events, 3);
```

- Hafta, dilin haftaya başladığı günle başlar. Ayın ilk ve son haftasını komşu ayların günleri tamamlar.
- Birkaç gün süren olay haftada tek çizgidir ve bütün günlerinde aynı satırda durur. Hafta değişince çizgi yeni haftada sürer.
- Güne sığmayan olay sayılır; günün bütün olayları ayrıca okunur.

| Tuş | İşi |
| --- | --- |
| Oklar | Komşu gün, bir hafta önce ve sonra |
| Page Up, Page Down | Önceki ve sonraki ay |
| Home | Bugün |
| Enter | Günün olaylarını açar |

## Akış

Kayıtlar günlere bölünür; yeni gün ve gün içindeki yeni kayıt üsttedir.

## Onay akışı

Belge, noktalardan sırayla geçer. Noktanın türü onay, imza, inceleme veya bilgilendirmedir.

- Noktada birkaç kişi varsa birinin yanıtı yeter; istenirse hepsi beklenir. Orada adı olmayan kimse yanıt veremez.
- Reddedilen belge, seçilmiş önceki bir noktaya, seçilmemişse hazırlayana döner. Döndüğü yerden sonraki yanıtlar yeniden alınır.
- Bilgilendirme noktası yanıt beklemez; belge kendiliğinden sonrakine geçer.
- Kişisi olmayan noktası bulunan akış başlatılamaz.
- Geçilen nokta değişmez. Belgenin bulunduğu nokta düzenlenir, taşınmaz ve silinmez. Yeni nokta ondan sonraya eklenir. Biten akış değişmez.
- Nokta taşınınca veya silinince, artık önde olmayan dönüş yeri hazırlayana çevrilir.
- Ctrl veya Cmd ile yukarı ve aşağı ok noktayı taşır; oklar tek başına noktalar arasında gezer.

## Sohbet

- Aynı kişinin aynı gün art arda yazdıkları tek adın altında toplanır.
- İletinin gidişi dört durumdan biridir: gönderiliyor, gönderildi, okundu, gönderilemedi. Gönderilemeyen ileti yerinde kalır ve yeniden denenir.
- Sohbetler son iletisine göre dizilir. Arama adda ve iletilerde yapılır. Yalnız okunmamışlar gösterilirken açık sohbet de listede kalır.
- Enter gönderir, Shift+Enter alt satıra geçer. Yalnız boşluktan oluşan ileti gönderilmez. Yarım kalan yazı, başka sohbete geçip dönünce durur.

## E-posta

- Klasörler gelen, gönderilen ve silinendir. Klasör değişince açık e-posta kapanır.
- Arama kişide, konuda ve metinde yapılır; liste okunmamışlara veya yıldızlılara daraltılır, açık olan yine de listede kalır.
- Okunmamış e-posta sayısı “Gelen”in yanında yazar. Açılan e-posta okunmuş sayılır. Silinen e-posta silinenlere gider, oradan da silinirse onay sorulur ve bütünüyle kalkar.
- Yazma, yanıtlama ve iletme ekranı uygulamanındır; parça yalnız isteği bildirir.

## Notlar

- Sabitlenen notlar üstte ayrı bölümdedir. Arşive kalkan not sabitliğini bırakır ve yalnız arşivde görünür.
- Arama başlıkta, metinde ve yapılacaklarda yapılır; liste bir etikete daraltılır.
- Not düzenlenince yazısı değişmeyen yapılacağın işareti kalır.

## Kayan kartlar

- Kartlar tek tek görünür. Uygulama isterse genişliğe sığdığı kadarı yan yana durur ve birlikte geçer; dar yerde yine tek tek görünür.
- Düğmeler ilk ve son kartta durur, başa dönmez.
- Uygulama süre verirse kartlar kendiliğinden geçer, sondan sonra başa döner. Fare üstündeyken, içinde klavye odağı varken ve sayfa görünmezken bekler. Durdurma düğmesi hep durur. Az hareket isteyen kişide, telefonda ayrıca ekran okuyucu açıkken durmuş başlar.

## Kod düzenleyicisi

- SQL, JSON ve Rust'ta sözcükler, metinler, sayılar ve açıklamalar renklenir. Birkaç satır süren metin ve açıklama her satırında aynı renktedir. Öteki diller düz yazıdır.
- Art arda yazılan veya silinen harfler tek adımda geri alınır; boşluk, satır sonu ve imlecin yer değiştirmesi yeni adım başlatır. En çok 200 adım saklanır.
- Yeni satır, üstündeki satırın girintisiyle başlar. Tab girinti koymaz, odağı ilerletir; düzenleyicide klavyeyle takılıp kalınmaz.
- Arama büyük-küçük harf ve aksan ayırmaz; seçili tek satırlık yazı aranacak söz olur. Sondan başa döner.
- Kod, sağdan sola dilde de soldan sağa yazılır.

| Tuş | İşi |
| --- | --- |
| Ctrl veya Cmd + Z | Geri alır |
| Ctrl veya Cmd + Shift + Z, Ctrl + Y | Yeniden yapar |
| Ctrl veya Cmd + F | Aramayı açar |
| Aramada Enter, F3 ve Shift + F3 | Sonraki ve önceki sonuç |
| Aramada Esc | Aramayı kapatır, odak koda döner |

## Konsol

- Uygulama komutu çalıştırır ve çıktısını yazar; komut, çıktı ve hata renkleriyle ayrılır, komutun başında “›” durur. Çıktı seçilir ve kopyalanır, değiştirilmez.
- Yukarı ve aşağı ok önceki komutları gezer; yarım kalan komut en sonda durur. Üst üste yinelenen komut bir kez saklanır. En çok 200 komut ve 5000 satır saklanır, eskiler silinir.
- Komut sürerken yenisi yazılmaz. Boş komut çalışmaz.

## Günlük listesi

- Satırda zaman, düzey ve ileti vardır. Düzey ayrıntı, bilgi, uyarı veya hatadır; adıyla ve rengiyle belli olur. Birkaç satırlık iletinin zamanı ve düzeyi yalnız ilk satırında yazar.
- Saklanan satır sayısını uygulama verir; aşan eskiler silinir.
- Kullanıcı en sondaysa yeni satır görünür. Yukarı kaydırdıysa, eskiler silinse de okuduğu satır yerinde kalır.
