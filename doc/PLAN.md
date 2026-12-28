# Açık işler

Bu liste yalnız açık işleri tutar. Biten iş aynı commit'te buradan silinir ve [değişiklik listesine](../CHANGELOG.md) yazılır. Kurallar ve sözleşmeler [geliştirme belgelerindedir](devbook/index.md); plan onları yinelemez.

## 0.1.0

Sürüm altı grubun hepsi bitince yayımlanır.

- [ ] [Temel](devbook/components.md#temel): iPhone parçalarının ve örnek uygulamasının Mac'te derlenmesi ve denenmesi; masaüstü parçalarının macOS'te, masaüstü ve Android parçalarının ekran okuyucuyla, Android parçalarının gerçek telefonda denenmesi
- [ ] [Form](devbook/components.md#form)
- [ ] [Geri bildirim](devbook/components.md#geri-bildirim). Veriden öncedir; kayıt silmek onay ve bildirim ister.
- [ ] [Veri](devbook/components.md#veri)
- [ ] [Uygulama çerçevesi](devbook/components.md#uygulama-çerçevesi)
- [ ] [Hazır ekranlar](devbook/components.md#hazır-ekranlar)
- [ ] Yayın hazırlığı: son denemeler, sürüm notları, yayın provası, paket adlarının boş olduğunun kontrolü. crates.io yayını proje sahibinin ayrı onayıyla ve hesabıyla yapılır.

Bir grup; sözleşmesi, parçaları, testleri, üç dilde kitabı, örnek uygulamadaki bölümü ve elle deneme listesi tamamsa biter.

## Doğrulama

- [ ] macOS'te, tarayıcıda, Android'de ve iPhone'da denenmesi.
- [ ] Hint alfabesindeki alan adlarının e-posta adresinde kabul edilmesi.
- [ ] `U+2800` ve `U+1160` gibi boş görünen karakterlerin boş sayılması.
- [ ] E-posta kutusuna yapıştırılan yazının ortasındaki boşluğun iki sözcüğü birleştirmemesi.
