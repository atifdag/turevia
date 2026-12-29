# Veri davranışı

Davranış `turevia-data` paketindedir ve ekran kütüphanesi bilmez. Bütün platformların ekranı aynı olayları iletir ve aynı durumu gösterir.

## Tablo

```rust
let mut table = Table::new([
    Column::text("name"),
    Column::choice("city").filtered(),
    Column::number("orders", 0).filtered(),
    Column::date("joined").hidden(),
]);

// Kullanıcı başlığa bastı.
// The user pressed a heading.
table.press_heading("orders", false);
// Kullanıcı arama kutusuna yazdı.
// The user typed into the search box.
table.search("ada");
// Süzülen ve sıralanan kayıtların yerleri.
// The places of the filtered and sorted records.
let found = table.found(&rows, &Locale::TURKISH);
// Açık sayfadakiler.
// The ones on the open page.
let open = &found[table.range(found.len())];
```

`Table` yalnız kullanıcının seçimlerini tutar; kayıtlar uygulamadadır. Kayıtlar uygulamanın elindeyse `found` süzer ve sıralar. Sunucudan sayfa sayfa geliyorsa uygulama `query` ile aranan, süzülen, sıralanan ve istenen sayfayı okur, sunucuya sorar ve toplam sayıyı ekrana verir.

### Sütunlar ve hücreler

Sütunun tek bir adı ve bir türü vardır. Tür; yazımı, hizayı, sıralamayı ve filtreyi belirler. Başlık yazısı dile bağlı olduğu için sütunda değil ekrandadır.

| Tür | Hücrenin değeri | Hiza | Filtre |
| --- | --- | --- | --- |
| `text` | Metin | Baş | Yok |
| `choice` | Kısa ad ve görünen yazı | Baş | Seçeneklerden bir veya birkaçı |
| `number`, `money` | Tam sayı; parada en küçük birim | Son | En az ve en çok |
| `date` | Gün | Baş | İlk ve son gün |
| `time`, `date_time` | Saat; gün ve saat | Baş | Yok |

- İlk sütun satırın adıdır: gizlenmez, yeri değişmez.
- Boş hücre ekranda “-” olarak görünür.
- `hidden` sütunu kullanıcı açana kadar gizler, `unsorted` başlığına basılmasını kapatır, `filtered` filtre çubuğuna koyar.

### Sıralama

- Başlığa ilk basış küçükten büyüğe, ikincisi büyükten küçüğe sıralar, üçüncüsü uygulamanın sırasına döner.
- Shift ile basış veya sıralama menüsü öteki sütunları korur ve bunu sona ekler. Birden çok sütunda başlık, sütunun sırasını da yazar.
- Metin [dilin alfabesine](locale.md#sıralama) göre dizilir. Boş hücreler iki yönde de sondadır. Eşit kayıtların yeri değişmez.

### Arama ve filtre

- Arama bütün sütunlarda, ekranda yazıldığı biçimde arar; gizli sütunlar da aranır.
- Bir filtrenin değerlerinden birine uyan kayıt geçer; birden çok filtre varsa hepsine uymalıdır. Değeri seçilmemiş filtre kimseyi elemez.
- Yazılan ve işaretlenen listeyi hemen süzer. Arama, filtre, sıralama veya sayfadaki satır sayısı değişince ilk sayfaya dönülür.

### Sayfalar

Sayfada 10, 25, 50 veya 100 satır olur; başlangıç 25'tir, uygulama başka sayılar verebilir. Kayıt azalınca kalan son sayfa görünür.

### Seçim

- Seçilenler kısa adlarıyla tutulur; sayfa, sıralama veya filtre değişince korunur.
- Başlıktaki kutu açık sayfanın hepsini seçer veya bırakır; bir bölümü seçiliyse ne işaretli ne boş görünür.
- Shift ile basış, son basılan satırdan bu satıra kadar olanları seçer.

### Sütun ayarları

Kullanıcı sütunu gizler, sırasını ve genişliğini değiştirir. `layout` bunları sayfadaki satır sayısıyla birlikte tek satır yazıya çevirir, `set_layout` geri okur. Tanınmayan sütun yok sayılır, yazıda bulunmayan yeni sütun kendi yerinde görünür; böylece uygulamanın yeni sürümü eski ayarı bozmaz.
