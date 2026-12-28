# Açık işler

Bu liste yalnız açık işleri tutar. Biten iş listeden silinir; yapılanın kaydı Git geçmişinde ve [CHANGELOG](../CHANGELOG.md) dosyasındadır. Geçerli kurallar [geliştirme belgelerindedir](devbook/README.md).

## 0.1.0

Sürüm, altı grubun hepsi bütün platformlarda bitince yayımlanır. Sıra şöyledir:

- [ ] **Temel:** Dil paketinin doğrulamadan ayrılması, renkler, beş tema, yazı tipi, simgeler, ölçüler, cam, düğme; dört ekran kütüphanesinin, örnek uygulamanın, klavye ve ekran okuyucu altyapısının kurulması.
- [ ] **Form:** Bütün alanlar, dosya yükleme, adım adım form ve form davranışı.
- [ ] **Geri bildirim:** Bildirim, onay penceresi, uyarı, ilerleme ve rozet. Veri grubundan öncedir; kayıt silmek onay ve bildirim ister.
- [ ] **Veri:** Tablo, filtre, arama, ağaç, grafik, özet kartları, hesap tablosu ve dışa aktarma.
- [ ] **Uygulama çerçevesi:** Menü, gezinme, paneller, komut paleti, sağ tık menüsü, kısayollar, ayarlar ve giriş ekranı.
- [ ] **Hazır ekranlar:** Takvim, iş panosu, yazışma, e-posta, notlar, zaman çizelgesi, kişiler, tanıtım sayfaları, kod düzenleyicisi ve konsol.
- [ ] **Yayın hazırlığı:** Son denemeler, sürüm notları, yayın provası ve paket adlarının boş olduğunun kontrolü. crates.io'da yayın ayrı bir onayla ve proje sahibinin hesabıyla yapılır.

Bir grup şu dört koşulla biter: kuralları geliştirme belgesinde yazar; parçaları bütün platformlarda çalışır ve denetimlerden geçer; kitabı üç dilde ve örnek uygulamadaki bölümü hazırdır; elle deneme listesi yazılmıştır.

Her grubun ayrıntılı görev planı `doc/plans/` klasöründedir ve önceki grup bitince yazılır. Biten plan dosyası silinir.

## Doğrulamada kalan küçük işler

- [ ] Doğrulama kurallarının ve hata cümlelerinin macOS'te, tarayıcıda, Android'de ve iPhone'da denenmesi. Windows'ta ve Ubuntu'da denendi, WebAssembly için yalnız derlendi.
- [ ] Hint alfabesindeki alan adları e-posta adresinde reddediliyor.
- [ ] `U+2800` ve `U+1160` gibi boş görünen birkaç karakter dolu sayılıyor.
- [ ] E-posta kutusuna yapıştırılan yazının ortasındaki boşluk atılınca iki sözcük birleşiyor.
- [ ] Yeni kitap sayfası örnekleri derleyen pakete elle ekleniyor.

## Geliştirirken verilecek kararlar

- Temaların kesin renk değerleri. Karşıtlık koşuluna uyulur.
- Kütüphanelerin sürümleri.
- Dosyaların paket içindeki dağılımı ve genel olmayan adlar.
