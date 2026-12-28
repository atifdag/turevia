# Mühendislik

## Temel ilkeler

| İlke | Bu projedeki karşılığı |
| --- | --- |
| Tek doğru kaynak (SSOT) | Her kural, hata kodu, cümle, renk ve sürüm numarası tek dosyada tanımlanır. Öteki yerler onu okur veya ondan üretilir. |
| Tekrar etmeme (DRY) | Ekran her platformda ayrı çizilir. Doğrulama ve form davranışı ekran koduna yazılmaz. |
| Açık sorumluluklar (SOLID) | Her paketin tek görevi vardır. Bağımlılık hep ekrandan kurala doğrudur; kural ekranı bilmez. |

Bugün aynı görünen iki işlem farklı nedenlerle değişecekse birleştirilmez. Ortak bir paket, en az iki kullanıcısı varsa açılır.

## Belgeler ve dil

- Kod açıklamaları, README ve `doc/devbook` sade Türkçeyle, Türkçe karakterlerle yazılır. Gereksiz teknik terim kullanılmaz.
- Koddaki adlar, dosya ve klasör adları İngilizcedir.
- `doc/devbook` geçerli kuralı anlatır; yapılacak iş yalnız [iş listesinde](../PLAN.md) durur. Yeni veya değişen davranış önce ilgili belgeye yazılır, kod ve testler ona göre hazırlanır.
- Her sürümde değişenler [CHANGELOG](../../CHANGELOG.md) dosyasına, değişiklikle aynı işte yazılır.
- `doc/userbook` Türkçe, İngilizce ve Arapçadır. Kaynak metin Türkçedir. Bir özellik değiştiğinde üç dil aynı işte güncellenir.
- README'nin başında İngilizce ve Arapça kitabın bağlantısı bulunur.
- Kitaptaki Rust örnekleri testlerle birlikte derlenir.

## Denetimler

Denetimlerin tek kaynağı `tools/check.sh` dosyasıdır; geliştirici de GitHub Actions da onu çalıştırır.

- Biçim, derleyici uyarıları, testler ve belge üretimi.
- Giriş paketinin her özelliğinin tek başına ve birlikte derlenmesi.
- Yalnız doğrulama seçildiğinde bağımlılık listesinde başka üreticinin paketi varsa hata verilmesi.
- `Cargo.toml` içinde yazan en düşük Rust sürümüyle derleme.
- Web parçalarının Chrome ve Firefox'ta test edilmesi.
- Android kitaplığının ve örneğinin derlenmesi.

Doğrulama örnekleri tek bir dosyadadır. Rust testi, tarayıcı testi ve Android testi aynı dosyayı okur ve aynı sonucu bekler.

## Lisans

Proje `MIT OR Apache-2.0` ile dağıtılır; kullanan ikisinden birini seçer. Telif sahibi Atıf DAĞ'dır. Lisans metinleri depo kökünde ve yayımlanan her paketin içinde bulunur. Katkılar aynı koşullarla kabul edilir.
