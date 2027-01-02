# Güvenlik

Bir açık bulduysanız herkese açık konu açmayın. Deponun GitHub sayfasında **Security** sekmesindeki **Report a vulnerability** düğmesiyle özel olarak bildirin.

Bildirimde etkilenen paketi ve sürümü, açığın nasıl oluştuğunu ve neye yol açtığını yazın. Gerçek kişilere ait e-posta, telefon veya kimlik numarası eklemeyin; uydurma örnek yeterlidir.

Düzeltmeler yalnız en yeni sürüm için yapılır.

## Bağımsız gözden geçirme

Aşağıdaki parçaları Turevia dışından bir güvenlik uzmanı henüz incelemedi. Kullanmadan önce kendi değerlendirmenizi yapın.

- `turevia-account`: hesap, parola, ikinci adım ve oturum.
- `turevia-db` paketindeki şifreli sütunlar.
- `turevia-validation` paketindeki `AuthenticatorKey`.
