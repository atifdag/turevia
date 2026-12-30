# Açık işler

Bu liste yalnız açık işleri tutar. Biten iş aynı commit'te buradan silinir ve [değişiklik listesine](../CHANGELOG.md) yazılır. Kurallar ve sözleşmeler [geliştirme belgelerindedir](devbook/index.md); plan onları yinelemez.

## 0.2.0

Sürüm altı grubun hepsi bitince yayımlanır.

- [ ] [Temel](devbook/components.md#temel): iPhone parçalarının ve örnek uygulamasının Mac'te derlenmesi ve denenmesi; masaüstü parçalarının macOS'te, masaüstü ve Android parçalarının ekran okuyucuyla, Android parçalarının gerçek telefonda denenmesi
- [ ] [Form](devbook/components.md#form), [Geri bildirim](devbook/components.md#geri-bildirim), [Veri](devbook/components.md#veri), [Uygulama çerçevesi](devbook/components.md#uygulama-çerçevesi) ve [Hazır ekranlar](devbook/components.md#hazır-ekranlar): iPhone parçalarının ve örnek uygulamadaki bölümlerinin Mac'te derlenmesi ve denenmesi
- [ ] Masaüstü çerçevesinin macOS'te ve ekran kartlı bir Ubuntu bilgisayarında denenmesi
- [ ] Masaüstünde cam zeminin, kurum menüsünün ve giriş kartındaki hata yazısının koyu görünümde gerçek pencerede, macOS'te ve Ubuntu'da denenmesi
- [ ] Web stil testinin (`every_variable_in_the_style_has_one_meaning`) kayan kartların satır içinde verdiği `--tv-beside` değişkeni yüzünden kırmızı olması: testin ya da stilin düzeltilmesi
- [ ] Gezinme menüsünde başka sayfaya geçince öteki bölümlerin kapanması ve seçili satırın görünür kalması: Android'de ve iPhone'da denenmesi
- [ ] Yayın hazırlığı: README'deki ve kullanım kılavuzundaki kurulum satırlarının crates.io sürümünü göstermesi. crates.io yayını proje sahibinin ayrı onayıyla ve hesabıyla yapılır.

Bir grup; sözleşmesi, parçaları, testleri, üç dilde kitabı, örnek uygulamadaki bölümü ve elle deneme listesi tamamsa biter.

## Çeviriler

- [ ] Kaynak koddaki açıklama örneklerinde ve geliştirme belgelerindeki örneklerde sabit etiketlerin seçili dilden alınması
- [ ] Kitaptaki ve örnek uygulamadaki Kotlin ve Swift kodunun, yazılar tek takıma ve hazır sözlere bağlandıktan sonra Android'de ve Mac'te derlenmesi

## Doğrulama

- [ ] macOS'te, tarayıcıda, Android'de ve iPhone'da denenmesi.
