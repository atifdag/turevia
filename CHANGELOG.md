# Değişiklik listesi

Tamamlanan işlerin kaydıdır. Her sürümde neyin değiştiğini ve kullananın ne yapması gerektiğini anlatır. En yeni sürüm üsttedir.

## Yayımlanmamış

### Eklenenler

- `turevia-locale`: Türkçe, İngilizce ve Arapçanın yönü, sayı ve tarih yazımı; I, ı, İ ve i harflerini ayırmayan arama. Uygulama kendi dilini ekleyebilir.
- `turevia-validation`: metin, e-posta, telefon, T.C. kimlik numarası, sayı ve tarih kuralları. Alana girince, yazarken ve alandan çıkınca yazıyı düzenler, imlecin yerini korur; sayı ve tarihi Türkçe, İngilizce, Arapça veya uygulamanın verdiği yazımla okur.
- `turevia-messages`: her hata kodu için Türkçe, İngilizce ve Arapça hazır cümle.
- `turevia-theme`: açık ve koyu hâlleriyle Turevia, Bahar, Yaz, Güz ve Kış temaları, ölçüler ve 31 simge. Uygulamanın temasının okunurluğunu denetler; CSS, Kotlin ve Swift karşılıklarını üretir.
- `turevia-fonts`: temaların yazı tipleri, TTF ve WOFF2: Turevia Sans ve Turevia Serif. İkisinde de Latin ve Arapça harfler, eşit genişlikte rakamlar ve ₺ vardır; `tools/fonts/build.py` onları açık lisanslı kaynaklardan üretir.
- `turevia-web`: Leptos ile düğme, simgeli düğme, yan yana seçim düğmesi, ipucu, kart, cam çubuk, ayırma çizgisi, kaydırma alanı ve simge. Aynı kaynak sunucuda ve tarayıcıda çizilir.
- `examples/gallery`: örnek uygulamanın web sürümü.
- `turevia`: her paketi kendi adındaki özellikle açan giriş paketi.
- `tools/check.sh`: biçim, uyarı, test, kitap, özellik, lisans ve belge kurallarının denetimi.
- Üç dilde kullanım kitabının dil, görünüm, doğrulama ve web sayfaları. Yeni sayfanın örnekleri testlere kendiliğinden girer.

### Denenen sistemler

- Doğrulama kuralları ve hata cümleleri: Windows 11 ve Ubuntu 24.04.
- Web parçaları: Chrome.
