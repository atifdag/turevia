# Form

`form` özelliği alanların değerini, görünecek hatayı, gönderme durumunu ve adımları tutar. Ekran çizmez; web, masaüstü ve telefon parçaları aynı formu gösterir.

## Kurulum

```toml
[dependencies]
turevia = { version = "0.1", features = ["form", "messages"] }
```

Hata cümlelerini kendiniz yazacaksanız `messages` gerekmez.

## Kullanım

```rust
use turevia::form::{Field, Form, Submit};
use turevia::locale::Locale;
use turevia::validation::Code;

// Formun dili ve alanları. Alan adları uygulamanın içinde kalır, ekranda görünmez.
let mut form = Form::new(Locale::TURKISH, [
    Field::text("name").required(),
    Field::email("email").required(),
    Field::checkbox("news"),
]);

// Kullanıcı yazdıkça parçalar bunu çağırır.
form.write("name", "Ada");
form.write("email", "ada@");
// Kullanıcı alandan çıkınca alan denetlenir.
form.leave("email");
assert_eq!(form.error("email").unwrap().code, Code::InvalidEmail);
// Hatalı alan varken gönderilmez; ilk hatalı alanın adı döner.
assert_eq!(form.submit(), Submit::Wrong("email"));

// Kullanıcı hatayı düzeltir.
form.write("email", "ada@example.com");
// Bütün alanlar doğruysa değerler gelir; onları sunucuya gönderin.
let Submit::Ready(values) = form.submit() else { panic!() };
assert_eq!(values.text("email"), Some("ada@example.com"));
assert!(!values.flag("news"));

// Sunucu kaydı kabul etmedi. Yazılanlar formda kalır.
form.finish(false);
// Hatayı ilgili alanın altında gösterir.
form.reject("email", Code::Custom("email_taken"));
assert_eq!(form.error("email").unwrap().code.id(), "email_taken");
```

- Kullanıcı ilk kez yazarken hata görünmez; alandan çıkınca görünür, düzeltince kalkar.
- `write` yazılanı, `enter` ve `leave` alana girmeyi ve çıkmayı bildirir. İmlecin yerini de biliyorsanız `edit` kullanın.
- `submit` ilk hatalı alanın adını veya değerleri verir. Değerleri verince form kilitlenir; kaydın sonucunu `finish` ile bildirin.
- `reject` sunucunun kabul etmediği alana hata yazar. Kullanıcı alanı değiştirince kalkar.
- `error` bir kod verir; cümlesini [`messages`](validation.md) yazar.

## Alanlar

| Alan | Değeri okuyan |
| --- | --- |
| `text`, `text_with`, `long_text`, `password`, `email`, `phone`, `identity_number`, `iban`, `tax_number`, `plate`, `postal_code`, `card_number`, `one_time_code`, `color` | `values.text(ad)` |
| `number`, `money`, `slider` | `values.number(ad)` |
| `date`, `time`, `date_time` | `values.date(ad)`, `values.time(ad)`, `values.date_time(ad)` |
| `checkbox` | `values.flag(ad)` |
| `choice`, `choices` | `values.choice(ad)`, `values.choices(ad)` |
| `files` | `values.files(ad)` |

`Field::own` ile kendi kuralınızı kullanabilirsiniz. `required` alanı zorunlu yapar. Zorunlu onay kutusunun işaretlenmesi gerekir.

## Kendi kurallarınız ve adımlar

`Field::check` tek alana, `Form::check` birkaç alana birden bakar. Hata, adını verdiğiniz alanda görünür. `steps` formu adımlara böler; `next_step` yalnız o adımın alanlarını denetler.

```rust
use turevia::form::{Field, Form};
use turevia::locale::Locale;
use turevia::validation::{Code, TextRule};

// En az 8 karakter.
let password = TextRule::new().min(8);
// Alanların kendi kuralları.
let mut form = Form::new(Locale::TURKISH, [
    Field::email("email").required(),
    Field::password("password", password).required(),
    Field::password("again", password).required(),
])
// İki alanı birlikte denetleyen kendi kuralınız. Hata “again” alanında görünür.
.check("again", |values| {
    let same = values.text("password") == values.text("again");
    // Parolalar aynı değilse bu hata kodu döner; cümlesini siz yazarsınız.
    (!same).then_some(Code::Custom("passwords_differ"))
})
// İlk adımda e-posta, ikincide parolalar sorulur.
.steps([vec!["email"], vec!["password", "again"]]);

// E-posta boşken ikinci adıma geçilmez.
assert_eq!(form.next_step(), Err("email"));
// Alan doldurulunca sonraki adım açılır.
form.write("email", "ada@example.com");
assert_eq!(form.next_step(), Ok(()));
// Bulunulan adım ve adım sayısı. Saymaya sıfırdan başlanır.
assert_eq!((form.step(), form.step_count()), (1, 2));
```

## Seçimler ve dosyalar

Dosyanın içeriğini siz tutar ve gönderirsiniz; form adını, boyutunu ve durumunu gösterir. Uygun olmayan dosya listeye girmez, nedeni alanda görünür.

```rust
use turevia::form::{Field, FileState, Form};
use turevia::locale::Locale;
use turevia::validation::{Code, CountRule, FileRule};

// En çok 5 MB olan PDF dosyaları.
let papers = FileRule::new().max_size(5 * 1024 * 1024).kinds(&["pdf"]);
let mut form = Form::new(Locale::TURKISH, [
    // Tek seçim.
    Field::choice("city").required(),
    // En az iki gün seçilmelidir.
    Field::choices("days", CountRule::new().min(2)),
    // En çok üç dosya eklenebilir.
    Field::files("papers", papers, CountRule::new().max(3)),
]);

// Listeden bir şehir seçer.
form.choose("city", Some("ankara"));
// Günü seçer; yeniden çağrılırsa seçimi kaldırır.
form.toggle("days", "monday");
form.toggle("days", "friday");

// Dosyayı adı ve boyutuyla ekler; içeriğini siz gönderirsiniz.
let id = form.add_file("papers", "report.pdf", 2048).unwrap();
// Dosyanın yüzde 40'ı gönderildi.
form.set_file("papers", id, FileState::Sending(40));

// PDF olmayan dosya listeye girmez, hatası alanın altında görünür.
assert_eq!(form.add_file("papers", "photo.png", 2048), None);
assert_eq!(form.error("papers").unwrap().code, Code::WrongFileType);
```

Seçim alanlarının görünüşünü `widget` belirler:

| `widget` | Görünüşü |
| --- | --- |
| Yazılmazsa | Tek seçimde açılan liste, çoklu seçimde onay kutuları |
| `Radios` | Bütün seçenekleri görünen tek seçim |
| `Search` | Yazdıkça daralan liste; seçenek çoksa kullanın |
| `Transfer` | Çoklu seçimde iki liste arasında taşıma |
| `Switch` | Onay kutusu yerine açma kapama |

Açılan listenin başındaki boş satır seçimi kaldırır. Seçeneklerden biri hep seçiliyse onu `empty_row` ile kapatın. Seçim yokken yazan “Seçin” yerine “Bütün şubeler” gibi kendi metninizi `empty_text` ile verin. Android ve iPhone'da adları `emptyRow` ve `emptyText`tir; orada boş satır siz söylemezseniz yalnız zorunlu olmayan alanda bulunur.

## Dil değişince

`change_locale` doğru okunan sayıyı, tarihi ve saati yeni dilin yazımına çevirir. Okunamayan yazı aynı kalır ve hatası, kullanıcı onu değiştirene kadar durur.

## Yarım kalan form

Kullanıcı formu bitirmeden çıkarsa yazdıkları saklanabilir. `draft` saklanacak yazıyı verir, `offer_draft` sonraki açılışta kullanıcıya sunar. Saklama yeri ve dört ortamın örnekleri [Tercihler ve taslaklar](store.md) sayfasındadır.

## Sınırlar

- Formda olmayan bir ad kullanırsanız program o adı söyleyerek durur.
- Değerleri sunucunuz da denetlemelidir.
- Hata ayıklama çıktısında yazılanlar ve dosya adları görünmez. `values` ile aldığınız değerleri günlüğe yazmamak size kalır.
