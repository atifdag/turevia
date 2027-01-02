# Mühendislik

## Temel ilkeler

| İlke | Bu projedeki karşılığı |
| --- | --- |
| Tek doğru kaynak (SSOT) | Her kural, hata kodu, cümle, renk ve sürüm numarası tek dosyada tanımlanır. Öteki yerler onu okur veya ondan üretilir. |
| Tekrar etmeme (DRY) | Ekran her platformda ayrı çizilir. Doğrulama ve form davranışı ekran koduna yazılmaz. |
| Açık sorumluluklar (SOLID) | Her paketin tek görevi vardır. Bağımlılık hep ekrandan kurala doğrudur; kural ekranı bilmez. |

Aynı görünen iki işlem farklı nedenlerle değişecekse birleştirilmez. Ortak bir paket, en az iki kullanıcısı varsa açılır.

## Çözüm seçmek

Önce kullananın göreceği sonuç ve işin hangi koşullarda kabul edileceği yazılır. Sonra bütün seçenekler, eldeki çözüm de dahil, aynı koşullarda ve şu sırayla karşılaştırılır. Üst sıradaki koşulu bozan seçenek elenir; alt sıradaki kazanç onu kurtarmaz.

1. **Doğruluk, güvenlik ve akıcılık:** Beklenen sonucu verdiği sınanarak görülür. Kişisel bilgiyi ve kullanıcının yazdığını korur, her platformda ve üç dilde aynı sonucu verir. Klavyeyle ve ekran okuyucuyla kullanılır. Yazarken, kaydırırken ve açılırken takılmaz; işin zorunlu süre ve bellek sınırını aşmaz.
2. **Tutarlılık ve sadelik:** Sözleşmelere uyar ve benzer işin depodaki çözümüne benzer. Kalanlar içinde okuması, sınaması ve değiştirmesi en kolay olan seçilir. Aynı işi yapan iki yol, yalnız geçiş dönemi gibi somut bir gerekçeyle yan yana durur.
3. **Ek hız:** Zaten akıcı olan çözümü daha da hızlandırmaktır. Kodu karmaşıklaştırıyorsa ölçülmüş ve hissedilir bir yararı olmalıdır. Gerçekçi veriyle ve cihazda, değişiklikten önce ve sonra aynı koşulda ölçülür. Ölçülmemiş hız gerekçe olmaz; ölçümden ölçüme değişen kadar küçük fark üstünlük sayılmaz.
4. **Güncellik:** Kararlı ve bakımı süren yöntem yeğlenir. Yalnız yeni olduğu için yöntem değiştirilmez; sağlayacağı somut yarar, geçişin ve bakımın yüküyle karşılaştırılır.

İki örnek:

- Sayı alanı `12.5` yazısını hızlıca başka bir değere çevirmez; doğru okuyamıyorsa reddeder.
- Binlerce seçenekli aranan liste yazarken takılmamalıdır. Bütün satırları birden çizen çözüm yavaş, ilk satırlardan sonrasını göstermeyen çözüm eksiktir; ikisi de elenir. Satırlar kaydıkça çizilir; hem hızı hem son seçeneğe ulaşıldığı sınanır.

## İşi yürütmek

- Başlanan iş bitirilir, sonra sıradakine geçilir. Çözümleme, öneri veya yarım uygulama teslim sayılmaz.
- İş planı kısa tutulur. Uygulamanın yerine yeni plan, açıklama veya büyüyen alt görev listesi yazılmaz.
- Bir iş; uygulaması, belgeleri ve kabul koşulları tamamlandığında biter. Biten iş, aynı commit'te [değişiklik listesine](../../CHANGELOG.md) yazılır ve iş planından silinir.
- Olağan kararlar bu belgelerle ve depodaki örneklerle verilir. Ürünün davranışını, mimariyi, güvenliği veya dış sözleşmeyi değiştiren ve buralarda yanıtı bulunmayan karar proje sahibine sorulur.
- Zaman sınırlı bir kaynaktır: yapılmış çözümleme, planlama ve denetim nedensiz yinelenmez.

## Değişiklik yapmak

- Yeni bir çözüm yazmadan önce aynı işi yapan bir parça aranır. Varsa o kullanılır veya genişletilir.
- Commit mesajı yapılan işi edilgen ve geçmiş zamanla anlatır: “Tarih kuralı eklendi”, “Sayı okuma hatası düzeltildi”. İmza, ortak yazar veya araç adı taşımaz.
- Davranışı değiştirmeyen düzenleme ile davranış değişikliği ayrı commit'lerdedir. Düzenlemede testlerin beklediği sonuç değişmez.
- Önce Rust'ın standart kütüphanesine bakılır. Yeni bir bağımlılığın bakım ve lisans yükünü karşılayan somut bir yararı olur.
- Bağımlılık güncellemesi ayrı bir commit'tir. `Cargo.lock` farkı okunur; beklenmeyen bir paket varsa nedeni bulunmadan kaydedilmez.
- Yanlış verilen ayar yok sayılmaz, açık bir iletiyle bildirilir.
- Genel adların, hata kodlarının veya saklanan değerlerin değişmesi, kullananı etkileyen değişikliktir ve değişiklik listesinde yapılacaklarla birlikte anlatılır.

## Belgeler ve dil

- README ve `doc/devbook` sade Türkçeyle, Türkçe karakterlerle yazılır. Gereksiz teknik terim kullanılmaz.
- Kod açıklamaları iki dillidir: önce sade Türkçesi, hemen alt satırında İngilizcesi yazılır. Birkaç paragraflık açıklamada her paragrafın ve her liste maddesinin İngilizcesi kendi altındadır. İki dil aynı şeyi söyler; biri değişince öteki de aynı commit'te değişir. Kural testleri, betikleri, ayar ve çeviri dosyalarını ve belgelerdeki kod örneklerini de kapsar.
- Her paketin giriş yazısı ne işe yaradığını, ne zaman gerektiğini, bölümlerini ve çalışan bir örneği anlatır; belli başlı türlerin de örneği olur. Örneklerde tek dilde sabit başlık veya ileti yazılmaz; hazır sözler, yıl, kod ve kişi adı kullanılır.
- Kullanıcının göreceği başlık, etiket ve ileti koda yazılmaz, çeviri dosyasından gelir. Kişi, şirket ve ürün adı ile dosya türü çevrilmez. Hata türü kendi yazısı olarak çevrilmiş cümle değil, `invalid_date` gibi kısa kod verir.
- Yayımlanan paketlerin `///` ve `//!` açıklamalarında Türkçe bölüm `\` ile biter; belge sayfasında İngilizcesi ayrı satırda görünür.
- Açıklama anlattığı satırın üstünde durur, sonuna eklenmez. Açıklamanın içindeki kod örneği, `# Panics` gibi başlık ve yalnız dosya adı veya kod içeren satır yinelenmez.
- Koddaki adlar, dosya ve klasör adları İngilizcedir.
- Kod açıklaması nedeni ve sınırı anlatır, koddan anlaşılanı yinelemez. Tek başına okunur. Kodda hiçbir belgeye, konuşmaya veya iş planına gönderme bulunmaz; yalnız paket tanımı ile kitap örneklerini derleyen araç belge yolunu işi gereği taşır.
- Depoya kişiye veya bilgisayara ait bilgi girmez: kullanıcı ve bilgisayar adı, yerel yol, e-posta, telefon, cihaz adı. Örnekler uydurmadır; e-posta örneği `example.com` veya `ornek.com` alan adını kullanır.
- Emoji hiçbir yerde kullanılmaz.
- Kanonik belgeler README ve `doc/devbook` dosyalarıdır; yalnız geçerli kuralı ve kapsamı anlatır. Uygulamanın ne kadarının tamamlandığını söylemez, iş planına gönderme yapmaz. Verilmiş önemli bir kararın gerekçesi `doc/devbook/decisions` klasöründe kendi dosyasında durur.
- Her kural, sözleşme ve teknik bilgi tek kanonik belgede yazar; öteki geliştirme belgeleri oraya bağlantı verir. Kodun kendisi kaynaksa (renk değeri, işlev imzası, denetim listesi) belgeye kopyalanmaz.
- Yeni veya değişen davranışın sözleşmesi, kod yazılmadan önce kendi kanonik belgesine yazılır; kod ve testler ona göre hazırlanır. Belge ile kod aynı işte biter.
- `doc/userbook` Türkçe, İngilizce ve Arapçadır. Kaynak metin Türkçedir. Bir özellik değiştiğinde üç dil aynı işte güncellenir; kitap güncellenmeden özellik bitmiş sayılmaz.
- Kitap mdBook ile derlenir: `cargo xtask book` üç dili `src/target/userbook` klasörüne yazar ve birini açar. Üç dilin ayarı tektir (`doc/userbook/book.toml`). Yeni sayfa her dilin içindekiler sayfasına (`SUMMARY.md`) aynı sırayla eklenir. Sayfalar GitHub'da da okunur; yalnız mdBook'un anladığı yazım kullanılmaz.
- Kullanana yazılan belge tek başına okunur: kitap, kurulum ve bağlama rehberi, yardım metni. Bir kuralı yineleyebilir, açabilir veya sadeleştirebilir; ayrıntının yerine bağlantı koymaz ve okuyanı geliştirme belgelerine göndermez. Kod ve geliştirme belgeleriyle aynı şeyi söyler.
- Geliştirme belgeleri gereken bilgiyi kendileri taşır, kullanana yazılan belgeye dayanmaz.
- README yalnız depo kökünde bulunur; iç klasörlerin giriş sayfası `index.md` adını taşır.
- README'nin başında İngilizce ve Arapça kitabın bağlantısı, Türkçe tanıtımın altında da kısa bir İngilizce tanıtım bulunur; README crates.io'da her paketin sayfasında görünür. Paketlerin `description` alanında önce Türkçe, `//` işaretinden sonra İngilizce yazar.
- Kitaptaki Rust ve Kotlin örnekleri testlerle birlikte derlenir. Uygulamanın kendi paketini kuran örnek `ignore` ile yazılır; aynı kod örnek uygulamada derlenir. Örnekte ekranda görünen veya ekran okuyucuda okunan her yazı seçili dilden alınır; tek dilde sabit etiket yazılmaz. Örnekler yazıyı örnek uygulamanın yazı takımından alır; kitap için ayrı çeviri dosyası tutulmaz.

## Denetimler

Depodaki araçlar Rust ile yazılır ve `cargo xtask` ile çalışır; yalnız tarayıcı testleri ve sayfanın görüntüsünü alan betik, Playwright öyle gerektirdiği için JavaScript'tir. Denetimlerin tek kaynağı `cargo xtask check` komutudur. Windows, macOS ve Linux'ta aynı komut, geliştiricinin kendi bilgisayarında çalışır; bulut hizmeti kullanılmaz.

- Biçim, derleyici uyarıları, testler ve belge üretimi.
- Kodda belge göndermesi, kanonik belgede iş planı göndermesi bulunmaması.
- Türkçe kod açıklamasının altında İngilizcesinin bulunması.
- Çeviri dosyalarının yalnız hazır yazıların ve örnek uygulamanın paketinde durması, aynı sözün iki kez çevrilmemesi.
- Üç dilin kitabında aynı sayfaların ve aynı kod örneklerinin bulunması, içindekilerin bütün sayfaları aynı sırayla vermesi. Koddaki açıklamalar sayfanın dilinde yazılır ve karşılaştırmaya girmez.
- Giriş paketinin her özelliğinin tek başına ve birlikte derlenmesi.
- Yalnız doğrulama seçildiğinde bağımlılık listesinde başka üreticinin paketi varsa hata verilmesi.
- Web parçalarının Chrome, Firefox ve WebKit'te baştan sona test edilmesi, sunucuda ve tarayıcıda aynı HTML'i vermesi. Testler Playwright ile yazılır ve `tools/browser` klasöründedir. `PATH` üzerindeki Chrome kullanılır, bulunmazsa indirilir. Firefox her zaman Playwright'ın indirdiğidir, çünkü kurulu Firefox'ta çift tıklama, sürükleme, dokunma ve yazdırma görünümü güvenilir biçimde taklit edilemez. WebKit, Safari'nin sayfayı çizen bölümüdür ve o da indirilir, çünkü Safari testlerle yönetilemez.
- Masaüstü parçalarının Windows, macOS ve Linux'ta derlenip test edilmesi.
- Android ve iPhone kitaplıklarının ve örneklerinin derlenmesi, parçaların telefonda veya sanal telefonda test edilmesi. Telefon gerektirdikleri için ayrı komutlardır: `cargo xtask check android` ve Mac'te `cargo xtask check ios`.

Görünüşü değişen parçaya, testlerden ayrı olarak görüntüsünden de bakılır; görüntüleri `cargo xtask shots` alır.

Kurala uymayan bir yer varsa veya gereken bir araç eksikse komut nedenini yazar ve hata ile biter. Tamamlanamayan denetim geçmiş sayılmaz.

Araçlar `PATH`, `JAVA_HOME`, `ANDROID_HOME` ve `ANDROID_NDK_HOME` üzerinden bulunur. Hangi sürümün kullanılacağını bilgisayarın ortamı belirler; depoya bilgisayara özgü yol, Rust sürümü veya en düşük Rust sürümü yazılmaz. Denetimler `PATH` üzerindeki `cargo` ile çalışır.

Geliştirme Windows, Ubuntu ve macOS'ta yapılır. Araç ve test üçünde de çalışacak biçimde yazılır: dosya yolu kodla birleştirilir, satır sonu her sistemde `LF` olur, dosya adları yalnız büyük küçük harfle ayrılmaz. Yalnız bir sistemde çalışabilen iş ötekilerde neyin eksik olduğunu söyleyip durur. `cargo xtask tools`, bilgisayarda hangi bölümün çalışılabileceğini ve eksik araçları gösterir; yeni bir araç gerektiren değişiklik onu bu komuta da ekler.

Doğrulama örnekleri `src/turevia-validation/tests/cases.tsv` dosyasındadır. Rust, tarayıcı, Android ve iPhone testleri aynı dosyayı okur ve aynı sonucu bekler.

### Testler

- Test, yanlış gitmesi kullananı etkileyecek bir davranışı sınar. Başka bir testin kanıtladığı davranış için yenisi yazılmaz.
- Her testin üstünde neyi, niçin ve nasıl sınadığı yazar: beklenen davranış, bozulursa kullananın ne yaşayacağı ve testin izlediği yol. Testin adından anlaşılan yinelenmez.
- Yeni test önce davranış yokken çalıştırılır ve düştüğü görülür. Beklenen sonuç koddan kopyalanmaz.
- Tarayıcı, ekran okuyucu ve telefon gibi dış sınırlar gerçeğiyle sınanır. Yalnız derlenen bir platform için “denendi” yazılmaz.
- Düşen denetimin önce nedeni bulunur. Geçsin diye test kapatılmaz, beklenen sonuç değiştirilmez, uyarı susturulmaz.
- Değişikliğin etkilediği davranışı ve riski kapsayan en küçük denetim çalıştırılır. Kod ve ortam değişmediyse önceki sonuç geçerlidir. Küçük ve bağımsız bir değişiklik bütün testleri başlatmaz; bütün denetimler bağımlılık, ortak kod veya sürüm değiştiğinde ya da bir hata bunu gerektirdiğinde çalıştırılır.

## Lisans

Proje `MIT OR Apache-2.0` ile dağıtılır; kullanan ikisinden birini seçer. Telif sahibi Atıf DAĞ'dır. Lisans metinleri depo kökünde ve yayımlanan her paketin içinde bulunur. Katkılar aynı koşullarla kabul edilir.
