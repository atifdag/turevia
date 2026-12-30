# Açık işler

Bu liste yalnız açık işleri tutar. Biten iş aynı commit'te buradan silinir ve [değişiklik listesine](../CHANGELOG.md) yazılır. Kurallar ve sözleşmeler [geliştirme belgelerindedir](devbook/index.md); plan onları yinelemez.

## 0.2.0

Sürüm altı grubun hepsi bitince yayımlanır.

- [ ] [Temel](devbook/components.md#temel): masaüstü ve Android parçalarının ekran okuyucuyla, Android parçalarının gerçek telefonda denenmesi
- [ ] macOS'te VoiceOver: başlığın türü “Heading” diye okunuyor; menü bölümünün, açılan düğmenin ve ağaç dalının açık mı kapalı mı olduğu, sütunun sıralama yönü ve alanın hatalı olduğu bilgisi sisteme ulaşmıyor. `accesskit_macos` bunları iletmediği için karşılığı bizde verilmeli; ardından form, tablo ve pencereler VoiceOver ile denenmeli
- [ ] Masaüstü çerçevesinin ekran kartlı bir Ubuntu bilgisayarında denenmesi
- [ ] Yayın hazırlığı: README'deki ve kullanım kılavuzundaki kurulum satırlarının crates.io sürümünü göstermesi. crates.io yayını proje sahibinin ayrı onayıyla ve hesabıyla yapılır.

Bir grup; sözleşmesi, parçaları, testleri, üç dilde kitabı, örnek uygulamadaki bölümü ve elle deneme listesi tamamsa biter.
