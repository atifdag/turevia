# Açık işler

Bu liste yalnız açık işleri tutar. Biten iş aynı commit'te buradan silinir ve [değişiklik listesine](../CHANGELOG.md) yazılır. Kurallar ve sözleşmeler [geliştirme belgelerindedir](devbook/index.md); plan onları yinelemez.

## 0.2.0

Sürüm altı grubun hepsi bitince yayımlanır.

- [ ] [Temel](devbook/components.md#temel): Windows masaüstü ile Android parçalarının ekran okuyucuyla sesli denenmesi. Windows'ta menü, sekme, tablo, kayıt penceresi ve panellerin adları ile durumları pencereden okundu, doğru; seslendirilmesi dinlenmedi
- [ ] Android'de TalkBack harici klavyeyle kullanılırken (Meta + sağ ok) tablolu sayfada sekmeler, arama ve düğme sırası atlanabiliyor; nedeni bilinmiyor. Olası neden, TalkBack'in klavye odağını izlemesi ve sayfanın kaydırma alanının (`TureviaScroll`) odak alması. Parmakla gezinme, menü ve kayıt penceresinin açılıp kapanması denendi, doğru
- [ ] Ekran kartıyla çizimin Ubuntu'da gerçek ekranda uzun kullanımda ve %125, %150 gibi ekran ölçeklerinde denenmesi. Görünmeyen GNOME oturumunda ekran bazen saniyelerce geç yenilendi; gerçek ekranda dokunulmadan açılan 9 saniyede gecikme görülmedi. Nedeni kesin değil
- [ ] Masaüstünde cam zeminin, kurum menüsünün ve giriş kartındaki hata yazısının koyu görünümde macOS'te ve Ubuntu'da gerçek pencerede denenmesi
- [ ] Masaüstünde yeni çerçevenin macOS'te ve Ubuntu'da gerçek pencerede denenmesi: üç panelin gizlenmesi, incelmesi ve sürüklenmesi, üst çubuğun hizası, Sade temanın sistemin yazı tipini ve vurgu rengini alması
- [ ] iPhone'da yeni sekmelerin, Sade temanın ve üst çubuktaki düğme zemininin Mac'te derlenip denenmesi (`cargo xtask check ios`). Üst çubuktaki düğmelerin Android'deki gibi kartların kenarına hizalanması
- [ ] Yayın hazırlığı: README'deki ve kullanım kılavuzundaki kurulum satırlarının crates.io sürümünü göstermesi. crates.io yayını proje sahibinin ayrı onayıyla ve hesabıyla yapılır.

Bir grup; sözleşmesi, parçaları, testleri, üç dilde kitabı, örnek uygulamadaki bölümü ve elle deneme listesi tamamsa biter.

## Çeviriler

- [ ] Kaynak koddaki açıklama örneklerinde ve geliştirme belgelerindeki örneklerde sabit etiketlerin seçili dilden alınması
- [ ] Kitaptaki ve örnek uygulamadaki Swift kodunun, yazılar tek takıma ve hazır sözlere bağlandıktan sonra Mac'te derlenmesi
