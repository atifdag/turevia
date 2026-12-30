# Açık işler

Bu liste yalnız açık işleri tutar. Biten iş aynı commit'te buradan silinir ve [değişiklik listesine](../CHANGELOG.md) yazılır. Kurallar ve sözleşmeler [geliştirme belgelerindedir](devbook/index.md); plan onları yinelemez.

## 0.1.0

Sürüm altı grubun hepsi bitince yayımlanır.

- [ ] [Temel](devbook/components.md#temel): iPhone parçalarının ve örnek uygulamasının Mac'te derlenmesi ve denenmesi; masaüstü parçalarının macOS'te, masaüstü ve Android parçalarının ekran okuyucuyla, Android parçalarının gerçek telefonda denenmesi
- [ ] [Form](devbook/components.md#form), [Geri bildirim](devbook/components.md#geri-bildirim), [Veri](devbook/components.md#veri), [Uygulama çerçevesi](devbook/components.md#uygulama-çerçevesi) ve [Hazır ekranlar](devbook/components.md#hazır-ekranlar): iPhone parçalarının ve örnek uygulamadaki bölümlerinin Mac'te derlenmesi ve denenmesi
- [ ] Masaüstü çerçevesinin macOS'te ve ekran kartlı bir Ubuntu bilgisayarında denenmesi
- [ ] Yayın hazırlığı: tarayıcı denemelerinin Firefox ve WebKit'te baştan sona geçmesi, `cargo xtask check features` ile özelliklerin ayrı ayrı derlenmesi. crates.io yayını proje sahibinin ayrı onayıyla ve hesabıyla yapılır.

Bir grup; sözleşmesi, parçaları, testleri, üç dilde kitabı, örnek uygulamadaki bölümü ve elle deneme listesi tamamsa biter.

## Doğrulama

- [ ] macOS'te, tarayıcıda, Android'de ve iPhone'da denenmesi.
