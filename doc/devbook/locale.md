# Dil ve yazım

`turevia-locale` bir dilin yazım alışkanlıklarını tutar. Dil dört bilgiden oluşur: kısa adı, yazı yönü, sayı yazımı ve tarih yazımı.

| Dil | Kısa adı | Yönü | Sayı | Tarih |
| --- | --- | --- | --- | --- |
| Türkçe | `tr` | Soldan sağa | `1.234,50` | `25.12.2026` |
| İngilizce | `en` | Soldan sağa | `1,234.50` | `12/25/2026` |
| Arapça | `ar` | Sağdan sola | `1,234.50` | `25/12/2026` |

- Üç dil hazır gelir, liste kapalı değildir. Uygulama kendi dilini bu dört bilgiyle tanımlar.
- Dil türlerini yalnız bu paket verir; öteki paketler onları kendi adıyla yeniden sunmaz.
- Sayı, kesir basamaklarıyla birlikte tam sayı olarak tutulur: iki basamakta `1.234,50`, `123450` olur.
- Arap rakamları (`١٢٣` ve `۱۲۳`) her dilde okunur, `0`–`9` olarak saklanır.
- Başka dilin işaretleriyle yazılmış sayı okunmaz. Sıfırla başlayan `0.500` binlik sayılmaz.
- Metnin kendi yönünü ilk harfi belirler; harfi olmayan metnin yönü yoktur.
- Arama büyük ve küçük harfi ayırmaz; I, ı, İ ve i aynı sayılır. “yildiz” yazan “Yıldız”ı bulur. Boş arama hiçbir şey bulmaz.
- Paket bugünün tarihini kendisi okumaz, uygulama verir.
