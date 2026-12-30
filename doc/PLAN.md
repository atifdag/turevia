# Açık işler

Bu liste yalnız açık işleri tutar. Biten iş aynı commit'te buradan silinir ve [değişiklik listesine](../CHANGELOG.md) yazılır. Kurallar ve sözleşmeler [geliştirme belgelerindedir](devbook/index.md); plan onları yinelemez.

## 0.2.0

Sürüm altı grubun hepsi bitince yayımlanır.

- [ ] [Temel](devbook/components.md#temel): Windows ve Linux masaüstü ile Android parçalarının ekran okuyucuyla denenmesi
- [ ] Android'de TalkBack: tablolu sayfada sekmeler, arama ve düğme sırası atlanıp satırlara geçilebiliyor. Olası neden, ekrandan uzun tablonun bütünüyle adlandırılması (`Table.kt`); TalkBack orada durunca sayfa kayıyor. Neden doğrulanıp düzeltilmeli, kayıt penceresi kapanınca odağın açan düğmeye döndüğü de denenmeli. Menü ve pencere içi sıra denendi, doğru
- [ ] Masaüstü çerçevesinin ekran kartlı bir Ubuntu bilgisayarında denenmesi
- [ ] Yayın hazırlığı: README'deki ve kullanım kılavuzundaki kurulum satırlarının crates.io sürümünü göstermesi. crates.io yayını proje sahibinin ayrı onayıyla ve hesabıyla yapılır.

Bir grup; sözleşmesi, parçaları, testleri, üç dilde kitabı, örnek uygulamadaki bölümü ve elle deneme listesi tamamsa biter.
