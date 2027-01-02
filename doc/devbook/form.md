# Form davranışı

Davranış `turevia-form` paketindedir ve ekran kütüphanesi bilmez. Bütün platformların ekranı aynı olayları iletir ve aynı durumu gösterir.

```rust
let mut form = Form::new(Locale::TURKISH, [
    Field::text("name").required(),
    Field::email("email").required(),
    Field::phone("phone"),
    Field::checkbox("news"),
]);

// Kullanıcı yazdı.
// The user typed.
form.write("email", "ad@");
// Kullanıcı alandan çıktı.
// The user left the field.
form.leave("email");
// Görünecek hata: invalid_email.
// The error to show: invalid_email.
form.error("email");
// Değerler veya odaklanacak ilk hatalı alan.
// The values, or the first wrong field to focus.
form.submit();
// Kayıt bitti: başarılı veya başarısız.
// Saving has finished: successfully or not.
form.finish(saved);
```

## Alanlar

Her alanın form içinde tek bir adı ve bir türü vardır. Tür, doğrulama kuralını ve ekranda çizilecek kutuyu belirler.

| Tür | Değeri |
| --- | --- |
| `text`, `long_text`, `email`, `phone`, `identity_number`, `iban`, `tax_number`, `plate`, `postal_code`, `card_number`, `one_time_code`, `color` | Metin |
| `password` | Metin; baştaki ve sondaki boşluk da parolanın parçasıdır |
| `number`, `slider` | Tam sayı; sürgü hiç boş kalmaz |
| `money` | En küçük birimle tam sayı |
| `date`, `time`, `date_time` | Gün, saat veya ikisi |
| `checkbox` | Evet veya hayır; zorunluysa işaretlenmesi gerekir |
| `choice`, `choices` | Seçilen seçeneğin veya seçeneklerin kısa adı |
| `files` | Dosyaların adı, boyutu ve gönderilme durumu; içeriğini uygulama tutar |
| `own` | Uygulamanın kendi kuralının değeri |

- `required` alanı zorunlu yapar. `check` tek alanın değerine, formdaki `check` birkaç alana birden bakan kural ekler; hata, adı verilen alanda görünür. Bu kurallar yalnız alanın kendi hatası yoksa çalışır.
- `set`, uygulamanın bildiği değeri dilin yazımıyla kutuya koyar; hata göstermez ve değişiklik sayılmaz.
- Bilinmeyen alan adı, iki kez kullanılan ad ve türe uymayan değer programlama hatasıdır; form açık bir cümleyle durur.

## Yazma ve denetleme

- Kullanıcı bir alana ilk kez yazarken hata görünmez. Alandan çıkınca denetlenir.
- Hatası görünen alan yazdıkça yeniden denetlenir ve düzeldiği anda hata kalkar.
- Dosyanın boyutu veya türü uygun değilse dosya listeye girmez. Nedeni alanda görünür ama formun gönderilmesini engellemez. Tek dosya alan alanda yeni dosya eskisinin yerine geçer.
- Dil değişince hata kodu aynı kalır, cümle değişir. Doğru okunan sayı, tarih ve saat yeni dilin yazımına çevrilir.
- Okunamayan yazının hatası dil değişince kalkmaz; yazı yeni dilde okunabilir görünse de kullanıcı alanı değiştirene kadar kabul edilmez.
- Hata ayıklama çıktısında alanların değeri ve dosya adları görünmez.

## Gönderme

- Gönderirken bütün alanlar denetlenir. Hata varsa hepsi görünür ve odak ilk hatalı alana gider.
- Tek satırlık kutuda Enter, gönderme düğmesinin işini yapar. Telefonun ekran klavyesindeki ileri tuşu sonraki kutuya geçer.
- Kayıt sürerken ikinci gönderim başlamaz ve alanlar değiştirilemez; yalnız dosyaların gönderilme durumu değişir.
- Telefon döndürülünce form ve yazılanlar korunur.
- Kayıt başarısız olursa yazılanlar korunur ve yeniden gönderilebilir. Hatanın metnini uygulama verir.
- Sunucudan dönen alan hatası `form.reject("email", kod)` ile alana yazılır; kullanıcı alanı değiştirince kalkar.
- Sunucunun hatası `form.receive(&hata)` ile verilir: gönderme biter, alan hataları yerine yazılır. `false` dönerse cümle ayrıca gösterilir; formda olmayan alanın hatası sessiz kalmaz.
- `is_changed`, kaydedilmemiş değişiklik olup olmadığını söyler. Başarılı kayıttan sonra yeniden hayır olur.

## Taslak

- Taslak kapalı gelir; uygulama ad verirse saklanır. Değişen alanlar, dil ve adım yazılır.
- Parola, tek kullanımlık kod, kart numarası, dosya ve `private` ile işaretlenen alan yazılmaz. Okurken de geçilir; sonradan gizli yapılan alanın eski kaydı alana girmez.
- Kullanıcı karar verene kadar eski taslak korunur. Form gönderilince eski taslağın yerine gönderilen geçer, başarılı kayıttan sonra taslak silinir.
- Başka dilde yazılmış taslağın sayısı ve tarihi, yazıldığı dille okunup yeni dile çevrilir. Okunamayan taslak sunulmaz.

## Adımlar

- Adım adım formda her alan tek bir adımdadır. İleri giderken yalnız o adımın alanları denetlenir; geri dönünce yazılanlar durur.
- Gönderirken veya sunucudan hata gelince form, ilk hatalı alanın adımına döner.

## Listeler, takvim ve sürgü

Ekran kütüphanesi bilmeyen bu davranışları sistemin hazır parçasını kullanmayan ekranlar kullanır.

| Davranış | Kuralı |
| --- | --- |
| Açılan liste | Aşağı ok, yukarı ok ve Enter açar; seçili seçenekten başlar. Oklar uçta başa döner, sayfa tuşları sekiz satır atlar, Esc kapatır. Arama sonucunda ilk satıra gidilir. |
| Arama kutusu olmayan liste | Yazılan harf, o harfle başlayan sıradaki seçeneğe gider. |
| Takvim | Oklar gün ve hafta, sayfa tuşları ay değiştirir; Home ve End haftanın başına ve sonuna gider. Sınır dışındaki güne gidilmez. |
| Sürgü | Oklar bir adım, sayfa tuşları on adım gider; Home ve End uçlara gider. |

Sağdan sola dilde takvimin ve sürgünün sağ ve sol oku yer değiştirir.
