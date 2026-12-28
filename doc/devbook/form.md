# Form davranışı

Davranış `turevia-form` paketindedir ve ekran kütüphanesi bilmez. Üç platformun ekranı da aynı olayları iletir ve aynı durumu gösterir.

```rust
let mut form = Form::new(Locale::TURKISH, [
    Field::text("name").required(),
    Field::email("email").required(),
    Field::phone("phone"),
    Field::checkbox("news"),
]);

form.write("email", "ad@");   // kullanıcı yazdı
form.leave("email");          // kullanıcı alandan çıktı
form.error("email");          // görünecek hata: invalid_email
form.submit();                // değerler veya odaklanacak ilk hatalı alan
form.finish(saved);           // kayıt bitti: başarılı veya başarısız
```

Örnek, tasarlanan kullanımı gösterir. Adlar korunur; dönüş türlerinin ayrıntısı geliştirirken belirlenir.

- Kullanıcı bir alana ilk kez yazarken hata görünmez. Alandan çıkınca denetlenir.
- Hatası görünen alan yazdıkça yeniden denetlenir ve düzeldiği anda hata kalkar.
- Gönderirken bütün alanlar denetlenir. Hata varsa hepsi görünür ve odak ilk hatalı alana gider.
- Tek satırlık kutuda Enter, gönderme düğmesinin işini yapar.
- Kayıt sürerken ikinci gönderim başlamaz ve alanlar değiştirilemez.
- Kayıt başarısız olursa yazılanlar korunur ve yeniden gönderilebilir. Hatanın metnini uygulama verir.
- Sunucudan dönen alan hatası `form.reject("email", kod)` ile alana yazılır; kullanıcı alanı değiştirince kalkar.
- Dil değişince hata kodu aynı kalır, cümle değişir. Doğru okunan sayı ve tarih yeni dilin yazımına çevrilir.
- Hata ayıklama çıktısında alanların değeri görünmez.
