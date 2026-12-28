# Katkı

Büyük bir değişikliğe başlamadan önce bir konu açın; yapılacak işin kapsamında anlaşalım.

## Hazırlık

Rust'ın güncel kararlı sürümü ve WebAssembly hedefi gerekir. Windows'ta komutlar Git Bash ile çalıştırılır.

```sh
rustup target add wasm32-unknown-unknown
sh tools/check.sh
```

Betik biçimi, testleri, kitaptaki örnekleri, özellikleri ve lisansları denetler. Tek bölümü çalıştırmak için adını yazın: `sh tools/check.sh test`. En düşük Rust sürümünü `sh tools/check.sh msrv` sınar; o sürümün kurulu olması gerekir.

## Kurallar

- Her kuralın, cümlenin ve sürüm numarasının tek yeri vardır. Aynı kod iki yere yazılmaz.
- Her paketin ve dosyanın tek görevi vardır. Kurallar ekranı bilmez.
- Kod açıklamaları ve geliştirme belgeleri sade Türkçeyle yazılır. Koddaki adlar, dosya ve klasör adları İngilizcedir.
- Kullananın gördüğü bir davranış değişirse Türkçe, İngilizce ve Arapça kitap ile değişiklik listesi aynı işte güncellenir. Üç dilden birini bilmiyorsanız bunu isteğinizde belirtin.
- Yeni doğrulama davranışının örneği `crates/turevia-validation/tests/cases.tsv` dosyasına eklenir; bütün platformlar oradan okur.

Ayrıntılar [mühendislik belgesindedir](doc/devbook/engineering.md).

## Lisans

Aksini açıkça belirtmediğiniz sürece, gönderdiğiniz katkı ek koşul olmadan `MIT OR Apache-2.0` ile lisanslanır.
