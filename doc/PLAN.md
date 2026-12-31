# Açık işler

Bu liste yalnız açık işleri tutar. Biten iş aynı commit'te buradan silinir ve [değişiklik listesine](../CHANGELOG.md) yazılır. Kurallar ve sözleşmeler [geliştirme belgelerindedir](devbook/index.md); plan onları yinelemez.

## 0.2.0

Sürüm altı grubun hepsi bitince yayımlanır.

- [ ] [Temel](devbook/components.md#temel): Android parçalarının ekran okuyucuyla denenmesi
- [ ] Android'de TalkBack harici klavyeyle kullanılırken (Meta + sağ ok) tablolu sayfada sekmeler, arama ve düğme sırası atlanabiliyor; nedeni bilinmiyor. Olası neden, TalkBack'in klavye odağını izlemesi ve sayfanın kaydırma alanının (`TureviaScroll`) odak alması. Parmakla gezinme, menü ve kayıt penceresinin açılıp kapanması denendi, doğru
- [ ] Ekran kartıyla çizimin Ubuntu'da gerçek ekranda uzun kullanımda ve %125, %150 gibi ekran ölçeklerinde denenmesi. Görünmeyen GNOME oturumunda ekran bazen saniyelerce geç yenilendi; gerçek ekranda dokunulmadan açılan 9 saniyede gecikme görülmedi. Nedeni kesin değil
- [ ] Masaüstünde cam zeminin, kurum menüsünün ve giriş kartındaki hata yazısının koyu görünümde Ubuntu'da gerçek pencerede denenmesi
- [ ] Masaüstünde yeni çerçevenin Ubuntu'da gerçek pencerede denenmesi: üç panelin gizlenmesi, incelmesi ve sürüklenmesi, üst çubuğun hizası, Sade temanın sistemin yazı tipini ve vurgu rengini alması
- [ ] Yayın hazırlığı: README'deki ve kullanım kılavuzundaki kurulum satırlarının crates.io sürümünü göstermesi. crates.io yayını proje sahibinin ayrı onayıyla ve hesabıyla yapılır.

Bir grup; sözleşmesi, parçaları, testleri, üç dilde kitabı, örnek uygulamadaki bölümü ve elle deneme listesi tamamsa biter.

## Çeviriler

- [ ] Kaynak koddaki açıklama örneklerinde ve geliştirme belgelerindeki örneklerde sabit etiketlerin seçili dilden alınması
