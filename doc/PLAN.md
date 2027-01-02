# Açık işler

Bu liste yalnız açık işleri tutar. Biten iş aynı commit'te buradan silinir ve [değişiklik listesine](../CHANGELOG.md) yazılır. Kurallar ve sözleşmeler [geliştirme belgelerindedir](devbook/index.md); plan onları yinelemez.

## Iced 0.15

Iced 0.15 yayımlanınca başlar; 0.15 henüz geliştirme sürümüdür.

- [ ] `iced`, `iced_test` ve `resvg` birlikte yükseltilir. Iced 0.14, SVG çizimi için `rustybuzz` paketini getirir; paketin bakımı bitmiştir ([RUSTSEC-2026-0206](https://rustsec.org/advisories/RUSTSEC-2026-0206.html)). Bilinen bir güvenlik açığı yoktur. `resvg` 0.48'den başlayarak yerine bakımı süren `harfrust` paketini kullanır.
- [ ] Yükseltmeden sonra `cargo tree -i rustybuzz` ve `cargo tree -i ttf-parser` ile iki paketin kalıp kalmadığına bakılır. `ttf-parser` paketinin de bakımı bitmiştir ([RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html)); Iced 0.15'in onu bırakıp bırakmadığı bilinmiyor.

## Arayüzün ötesi

Turevia bugün ağırlıkla ekran parçalarından oluşur. Hedef, kurumsal uygulamalar için bir SDK olmaktır: ekran yönetiminin yanında veri erişimi, kurum ayrımı, hesap ve yetki yönetimi, değişiklik izi, ayarlar, günlük tutma ve hata yönetimi gibi her kurumsal uygulamanın yeniden yazdığı işleri hazır verir. Ölçüt şudur: bir kaynak planlama, müşteri ilişkileri veya insan kaynakları uygulaması, bir sanal mağaza, bir telefon uygulaması bir veritabanı yönetim aracı, içinde akış ve onay bulunan bir belge yönetim sistemi ve bir talep yönetim sistemi gibi birbirinden farklı ürünler, hem ekranları hem sunucu tarafıyla bu SDK kullanılarak yazılabilmelidir. Buraya yalnız onaylanan konular yazılır.

İlke: Turevia seçenek sunar, uygulama seçer. Bir işin birden çok geçerli yolu varsa yollar birlikte sunulur; her seçeneğin bir varsayılanı vardır ve sunulan her yol sınanır. Uygulama yalnız istediği parçayı kullanır; bir parça, gerçekten dayandığı parçanın dışında hiçbir şeyi zorunlu kılmaz.

### Aşamalar

Konular altı aşamada yapılır; her aşama bir öncekinin üstüne kurulur. Bir aşamanın içindeki konular sırayla bitirilir. Her aşamada üç iş sürer: örnek ürünler, başlangıç komutu ve kılavuz.

| Aşama | Konular | Bitince yazılabilen |
| --- | --- | --- |
| 0. Isınma | Küçük ve bağımsız parçalar, hazır kurallar, iş günü hesabı, tercihleri ve taslağı saklamak | Sunucu gerekmez; bugünkü uygulamalar zenginleşir |
| 1. Sunucunun temeli | Kurulum ayarları, günlük tutma, hata yönetimi, veri erişimi, sınama araçları, tabloyu ve formu sunucuya bağlamak | Ekranından veritabanına kadar kayıt tutan, tek kurumlu ve girişsiz uygulama |
| 2. Kurum ve kullanıcı | Kurumları ayırmak, değişiklik izi ve ayarlar, şifreli alan ve kişisel veri, hesap ve oturum, modül, izin, rol ve menü, önbellek, belge numarası, ortak kayıtlar | Çok kurumlu, girişli ve rollü iş uygulaması |
| 3. İş yapan parçalar | Arka plan ve zamanlı işler, bildirim ve ileti, dosya deposu, içe aktarma, özet ve rapor, genel arama, izleme ve dış bağlantı, dış bağlantı belgesi ve olay bildirimi | Sanal mağaza; kaynak planlama ve insan kaynakları ekranlarının çoğu |
| 4. Süreç ve belge | İş akışı ve onay, kayda bağlı yorum ve etkinlik, yöneticinin kurduğu form ve özel alan, belge özellikleri, belge ve barkod | Talep yönetimi ve belge yönetimi |
| 5. Cihaz ve dağıtım | Cihaz yetenekleri, çevrimdışı çalışma, paketleme ve güncelleme, yedek ve veri taşıma | Sahada çalışan telefon uygulaması; müşterinin sunucusuna kurulan ürün |

Yayın: yeni bir paket, bir örnek üründe baştan sona çalıştığı görülünce yayımlanır; o güne kadar depoda açık durur ama crates.io'ya çıkmaz. Eldeki paketlere eklenen parça, örnek uygulamada göründükten sonra olağan sürümle yayımlanır. Sıra her aşamanın başında yeniden onaylanır.

### Küçük ve bağımsız parçalar

Üçü de ekrana ve veritabanına bağlı değildir; sunucuda da telefonda da aynı çalışır. Her biri sınamaları, üç dilde kılavuz örneği ve değişiklik listesi satırıyla biter.

- [ ] **Para hesabı.** Bugün tutar okunur ve yazılır ama tutarla hesap yapılmaz. `turevia-locale` paketindeki `Currency` türünün yanına hesap eklenir: toplama, çıkarma, adet ile çarpma, yüzde, paya bölme ve kurla çevirme. Tutar, eldeki kuralla aynı biçimde para biriminin en küçük biriminde tam sayı olarak durur. Ara hesap daha ince birimle yapılır; sonuç tek bir yuvarlama kuralıyla en küçük birime iner. Sığmayan sonuç kesilmez, hata olarak döner. Para birimi listesi sabit değildir: kuruşsuz ve üç haneli para birimleri de çalışır. Kabul: 0,10 ile 0,20'nin toplamı tam 0,30 çıkar; 100 liranın üçe bölünmesinde payların toplamı yine 100 liradır.
- [ ] **IBAN.** `turevia-validation` paketine IBAN kuralı, hata kodu ve üç dilde cümlesi eklenir. Kural boşlukları atar, harfleri büyütür, ülkenin hane sayısını ve denetim basamağını denetler; yazılanı dörder haneli kümelerle düzeltir. `turevia-form` paketine IBAN alanı eklenir; web, masaüstü, Android ve iPhone bu alanı çizer.
- [ ] **Tek kullanımlık kod.** Telefondaki doğrulama uygulamalarının 30 saniyede bir ürettiği altı haneli kodun kuralı: kodun hesabı, yazılan kodun denetimi ve uygulamaya tanıtmak için karekoda konan bağlantı. Kural başka paket çekmez; sunucu ve telefon aynı tanımı kullanır. Ekrana altı haneli kod kutusu eklenir. Hesap ve giriş işi plana girerse bu parça onun ilk adımı olur.

### Tercihleri ve taslağı saklamak

Bugün tablo, pano ve panel düzenlerini tek satır yazıya çevirip geri okuruz (`layout` ve `set_layout`), web'de bu yazı tarayıcıda saklanır. Öteki ortamlarda ve dil, tema, görünüm için saklamayı uygulama yazar. Bu iş dört ortamda da Turevia'ya geçer.

- [ ] **Saklama yeri.** Kısa adla yazı saklayan ve geri veren tek bir çağrı; arkasında web'de tarayıcının kalıcı alanı, masaüstünde kullanıcının ayar klasöründeki dosya, Android ve iPhone'da uygulamanın ayar deposu durur. Uygulama kendi saklama yerini verebilir; böylece isteyen tercihi sunucusuna da yazar. Saklama başarısız olursa uygulama çalışmayı sürdürür, tercih yalnız o açılışta geçerli kalır.
- [ ] **Dil, tema ve görünüm.** Uygulama açılırken saklanan seçim yüklenir, kullanıcı değiştirince kendiliğinden saklanır. Saklanan dil artık hazır değilse cihazın dili kullanılır.
- [ ] **Düzenler.** Tablonun sütunları ve sayfa boyu, panonun kutuları, panelin ve menünün genişliği masaüstünde, Android'de ve iPhone'da da saklanır. Her parçaya verilen kısa ad, saklanan kaydın adıdır. Okunamayan veya eski sürümden kalan kayıt yok sayılır, varsayılan düzen gelir.
- [ ] **Taslak.** Form isteğe bağlı olarak yarım kalan değerleri saklar; kapalı gelir. Parola ve gizli alanlar ile dosyalar taslağa yazılmaz. Form gönderilince veya kullanıcı vazgeçince taslak silinir; bütün taslakları silen bir çağrı bulunur, uygulama bunu çıkışta çağırır. Saklanan taslak varsa form bunu bildirir ve kullanıcı sürdürmeyi ya da boş başlamayı seçer.
- [ ] Kılavuzdaki “saklamak uygulamanızın işidir” diyen yerler yeni çağrıyla değiştirilir; dört ortamın sayfasına üç dilde örnek eklenir.

### Veri erişimi

Uygulamanın veritabanıyla konuşan katmanıdır; sunucu tarafındaki öteki işlerin temelidir. Sorgu bir kez yazılır ve PostgreSQL, SQL Server ve SQLite üzerinde aynı sonucu verir. Üç veritabanı baştan birlikte yazılır ve sınanır; tasarım tek bir veritabanına göre biçimlenmez. Sunucu paketleri ekran paketleriyle aynı sürümü taşır ve birlikte yayımlanır; ana `turevia` paketine girmez, ayrıca eklenir.

- [ ] **Ortak paket.** Sorgu, veritabanına özgü yazı yazmadan kurulur: ekleme, okuma, güncelleme, silme, sayfalı liste ve sayma. Kullanıcının yazdığı metin sorgunun içine eklenmez, değer olarak ayrı verilir. Tablolar tek tanımdan üretilir; tanımda veritabanına özgü sütun türü bulunmaz. Hatalar ortak türlere ayrılır: kayıt zaten var, kayıt bulunamadı, başkası değiştirdi, bağlantı koptu. Birlikte yapılan işler ya hep ya hiç yazılır; biri hata verirse hepsi geri alınır.
- [ ] **Arama.** Büyük küçük harf ve “i”, “İ” ayrımı veritabanının ayarına bırakılmaz; aranan sütunun yanında `turevia-locale` paketinin arama yazımıyla hazırlanmış ikinci bir sütun tutulur.
- [ ] **Üç veritabanı paketi.** Her biri ortak sorguyu kendi veritabanının diline çevirir, çalıştırır ve hatasını ortak türe ayırır. Başka bir veritabanının paketi kendi deposunda da yazılabilir; bunun için gereken her şey ortak pakette açıktır. Kullanılacak sürücüler iş başlarken seçilir ve lisans denetiminden geçer.
- [ ] **Tabloları değiştirmek.** Tablolar yalnız yöneticinin çalıştırdığı komutla değişir. Uygulama açılırken tabloların sürümüne bakar; beklediği sürüm değilse açılmaz ve nedenini yazar. Aynı veritabanında aynı anda tek değişiklik yürür; ikincisi hiçbir şey yapmadan reddedilir. Yarıda kesilen değişiklik geri alınır ve yeniden çalıştırılınca kaldığı sürümden sürer.
- [ ] **Kabul.** Aynı sınama takımı üç veritabanının gerçeğinde geçer; bir veritabanı ancak o zaman desteklenir sayılır. SQLite dosyayla sınanır; PostgreSQL ve SQL Server için sınama ortamının kurulumu `doc/devbook` altına yazılır.
- [ ] Kılavuza üç dilde sayfa: tablo tanımlamak, kayıt eklemek ve listelemek, tabloyu yeni sürümde değiştirmek.

### Kurumları ayırmak

Aynı kurulumu birden çok kurum kullanır. Bir kurum adına çalışan hiçbir işlem başka kurumun kaydını okuyamaz, değiştiremez ve var olduğunu öğrenemez. Ayırma yolunu uygulamayı yazan seçer; uygulamanın kodu iki yolda da aynıdır. Veri erişimine dayanır.

- [ ] **Kurum adına erişim.** Kuruma ait tabloya yalnız hangi kurum adına çalışıldığını taşıyan erişimle ulaşılır; bu bilgi verilmeden yazılan sorgu derlenmez. Kurum koşulunu yazılımcı yazmaz, erişim ekler. Kurum bilgisi yalnız veritabanından okunmuş kurum kaydından kurulur; istekle gelen bir numaradan kurulmaz. Başka kurumun kaydına giden istek “kayıt bulunamadı” sonucunu alır.
- [ ] **Ortak tablolar.** Bütün kurumlar aynı tabloları paylaşır, her satır kurumunu taşır. İlk bu yol yazılır.
- [ ] **Kuruma ayrı veritabanı.** Her kurumun kendi veritabanı olur; kurum kayıtları ve hesaplar ortak bir veritabanında durur. Tablo değişikliği komutu bütün kurum veritabanlarını sırayla gezer, yarıda kalırsa kaldığı kurumdan sürer ve hangi kurumun hangi sürümde olduğunu gösterir.
- [ ] **Kurumlar üstü yollar.** Kurum ayrımını aşan işler kapalı bir listede adlarıyla durur: kurumu adresinden bulmak, destek için kurumlara bakmak gibi. Listede olmayan yol yoktur.
- [ ] **Tek kurumlu uygulama.** Kurum ayrımı istemeyen uygulama aynı paketleri tek kurumla kullanır; ek bir iş yapmaz.
- [ ] **Kabul.** İki kurumlu veriyle, iki ayırma yolunda ve üç veritabanında: bir kurumun okuma, güncelleme ve silme isteği öteki kurumun hiçbir satırına dokunmaz. Kılavuza üç dilde sayfa eklenir.

### Hesap, giriş ve oturum

Kullanıcıyı tanıyan katmandır. Veri erişimine ve kurum ayrımına dayanır. Şifreleme işleri yazılmaz; bilinen ve denetlenmiş kütüphaneler kullanılır. Paket, örnek üründe çalıştığı görülünce yayımlanır ve bağımsız gözden geçirme bitene kadar “henüz bağımsız gözden geçirilmedi” notunu taşır; not paketin tanıtımında, kılavuz sayfasında ve [güvenlik bildiriminde](../SECURITY.md) durur.

- [ ] **Hesap ve üyelik.** Kişinin kurulum genelinde tek hesabı vardır; bir e-posta adresi tek hesaba aittir. Hesap kurumlara üyelikle bağlanır ve üyeliği olmayan kurumda hiçbir iş yapamaz. Üyelik yöneticinin e-postayla gönderdiği tek kullanımlık ve süreli davetle kurulur. Kurum yöneticisi üyeliği sonlandırır ama kişinin parolasını değiştiremez; böylece öteki kurumlardaki oturumları ele geçiremez.
- [ ] **Parolayla giriş.** Parolanın kendisi saklanmaz. Parola en kısa uzunluk ve sızmış parola listesiyle denetlenir. Kayıtlı olmayan, kapatılmış veya üye olmayan hesapta da aynı yanıt aynı sürede döner. Yanlış denemeler hesap ve gelen adres başına sayılır, sınırı aşan bekletilir.
- [ ] **İkinci adım.** Telefondaki doğrulama uygulamasının kodu, SMS kodu ve e-posta kodu. Kullanılmış kod ikinci kez geçmez. Çok adımlı giriş sunucuda tutulan yarım giriş kaydıyla yürür; bütün adımlar bitmeden oturum açılmaz. SMS ve e-postayı uygulamanın bağladığı hizmet gönderir.
- [ ] **Yöntemi seçmek ve eklemek.** Her giriş yöntemi ayrı açılır; uygulama kullanmadığı yöntemi derlemeye almaz. Yöntemlerin uyduğu kural açıktır; uygulama kurum dizini veya parolasız giriş gibi kendi yöntemini ekler ve deneme sınırı, giriş kuralları ve değişiklik izi ona da kendiliğinden uygulanır.
- [ ] **Dış giriş hizmeti.** Microsoft, Google ve aynı kuralı konuşan öteki hizmetlerle giriş. Bir kuruma birden çok hizmet tanımlanır. Dıştan gelen kimlik, eldeki hesapla kendiliğinden birleştirilmez.
- [ ] **Giriş kuralları.** Sistem hangi yöntemlerin açık olduğunu ve en düşük güvenlik düzeyini belirler; kurum bu kümeden seçer ve yalnız sıkılaştırır. Kapatılan yöntemle açılmış oturumlar düşer.
- [ ] **Parolayı yenilemek.** E-postaya giden tek kullanımlık bağlantıyla yapılır. Bağlantı ikinci adımı atlatmaz ve oturum açmaz; bütün açık oturumları kapatır.
- [ ] **Oturum.** Kısa ömürlü bir giriş anahtarı ve her kullanımda yenisiyle değişen bir yenileme anahtarıyla sürer. Yenileme anahtarı ikinci kez gelirse aynı girişten doğan bütün oturumlar kapanır. Çıkış, parola değişimi, üyeliğin sonlanması ve yönetici kapatması oturumu düşürür. Kişi açık oturumlarını görür ve tek tek kapatır. İzin kararı anahtarın içindeki bilgiyle değil sunucudaki kayıtla verilir.
- [ ] **Ekran tarafı.** Eldeki giriş ekranına ikinci adım, kurum seçme, parola yenileme ve açık oturumlar ekranları eklenir. Oturumu arka planda yenileyen parça dört ortamda da bulunur; anahtarlar cihazın şifreli kasasında durur, tercihlerin saklandığı yerde durmaz.
- [ ] **Kabul.** Her yöntemin girişi, yanlış kod ve süresi dolmuş kod, çalınan yenileme anahtarının ikinci kullanımı ve hesabın varlığını ele vermeyen yanıt sınanır. Kılavuza üç dilde sayfa eklenir.

### Modül, izin, rol ve menü

Kullanıcının neyi yapabileceğine karar veren katmandır. Kurum, modül, izin, rol, kullanıcı ve menü tek bir yapıdır ve birlikte tasarlanır. Hesap, giriş ve oturuma dayanır.

Bir işlem üç koşul birlikte tutarsa yapılır: kurumda modül açıktır, kullanıcının rollerinden biri izni verir ve kayıt kullanıcının kapsamındadır. Bir menü satırı; modül açıksa, kullanıcının izni varsa ve yönetici satırı kapatmadıysa görünür.

- [ ] **Modül.** Uygulamanın bir bölümüdür. Her modül kendi izinlerini, menü satırlarını ve hazır rollerini kodda bildirir. Bir kurumda hangi modüllerin açık olduğunu varsayılan olarak sistem yöneticisi belirler; uygulama bu işi kurum yöneticisine de açabilir. Modül ayrımı istemeyen uygulama tek modülle çalışır. Kapalı modülün işlemleri çalışmaz, menüsü kimseye görünmez ve rolleri atanamaz. Modülün neden açıldığı (ödeme, abonelik, lisans) uygulamanın işidir; burada yalnız açık olup olmadığı durur.
- [ ] **İzin.** Her işlem kodda bir kez, kalıcı bir adla tanımlanır ve bir modüle aittir; adı, ekranın adresi değişse de değişmez. Tanımı olmayan işlem çalışmaz. İzin kararı tek bir yerde verilir ve kayıt yazılmadan hemen önce, aynı işin içinde yeniden verilir. Web, telefon ve dış bağlantı aynı karardan geçer.
- [ ] **Rol.** İzinlerin kümesidir ve kuruma aittir; bir kurumun rolü başka kurumda geçmez. Hazır roller modülden gelir ve her kurumda atanabilir. Rol atayan kişi yalnız kendi düzeyinin altındaki rolü ve kendi izinlerinin içinde kalan izinleri verir.
- [ ] **Kullanıcı.** Hesabın kurumdaki üyeliği, o kurumdaki rolleridir; rolü olmayan hesap üye değildir.
- [ ] **Kayda göre izin.** İsteğe bağlıdır; uygulama hangi kapsamları kullanacağını seçer, hiçbirini seçmezse izin işlem düzeyinde kalır. İzin üç kapsamla daraltılır. Kaydı oluşturan: kişi yalnız kendi girdiği kayıtta işlem yapar. Birim: kişi kendi biriminin ve altındaki birimlerin kayıtlarını görür; birimler kurumun içinde bir ağaçtır. Paylaşım: kaydın sahibi onu seçtiği kişilere açar. Kapsam listeyi de süzer; kişi kapsamı dışındaki kaydı listede görmez ve sayısını öğrenemez. İlk kaydı oluşturan ve birim yazılır; paylaşım onlardan sonra gelir.
- [ ] **Menü.** Menü satırı bir modüle aittir ve bir izne bağlanır. Hazır satırlar modülün bildiriminden gelir. Uygulama menüyü yalnız kodda tutabilir ya da yöneticinin düzenlemesine açabilir. Açarsa yönetici ekrandan satırların sırasını, açık kapalı olmasını ve bağlı izni değiştirir; hazır satırı silemez. Menü yalnız görünürlüğü belirler, erişim kararını izin verir. Kullanıcının göreceği menü sunucuda hesaplanır ve eldeki menü parçasına verilir.
- [ ] **Ekran tarafı.** İzne göre gizlenen menü satırı ve düğme dört ortamda bulunur. Hazır ekranlar: kurumun modülleri, roller ve rolün izinleri, üyeler ve davet, birim ağacı, menü düzenleme.
- [ ] **Kabul.** Kapalı modülün işlemi, tanımı olmayan işlem, başka kurumun rolü, kişinin kendinde olmayan izni vermesi ve kapsam dışındaki kayıt reddedilir; yazımdan hemen önce geri alınan rol yazımı durdurur. Kılavuza üç dilde sayfa eklenir.

### Değişiklik izi ve ayarlar

İkisi de veri erişimine ve kurum ayrımına dayanır; hesap ve izin katmanları bunları kullanır.

- [ ] **Değişiklik izi.** Önemli her değişiklik, anlattığı değişiklikle aynı işin içinde kaydedilir; değişiklik yapılıp izi yazılmamış bir durum oluşmaz. Kayıt kuruma bağlıdır ve sıra numarası boşluksuz artar. Uygulama içinden ize yalnız ekleme ve okuma yapılır; silme ve değiştirme yolu yoktur. Kurumlar üstü yolların her kullanımı da ize yazılır.
- [ ] **İzin içeriği.** Varsayılan olarak kim, ne, ne zaman ve hangi alanın neyden neye değiştiği yazılır. Gizli alanların değeri yazılmaz. Uygulama değerleri yazmamayı seçebilir; o zaman yalnız olayın kendisi kalır.
- [ ] **Zincir.** Her kayıt bir öncekinin özetini taşır; aradan bir kaydın silinmesi veya değiştirilmesi zinciri bozar ve denetleyen komutla anlaşılır. Varsayılan olarak açıktır, uygulama kapatabilir.
- [ ] **Ayarlar.** Her ayarın adı, türü, varsayılanı ve sınırı kodda tanımlıdır; modül kendi ayarlarını bildirir, tanımı olmayan ayar yazılamaz ve okunamaz. Değer üç katmandan okunur: kurumun değeri, yoksa sistemin değeri, o da yoksa koddaki varsayılan. Kurum, sistemin çizdiği sınırın dışına çıkamaz; sınırın dışında kalan eski değer uygulanmaz. Gizli ayar şifreli durur, ayrı yoldan yazılır ve hiçbir çıktıda açık görünmez. Her değişiklik ize yazılır.
- [ ] **Ekran tarafı.** Filtrelenebilen iz listesi ve tanımdan kendiliğinden üretilen ayar formu.
- [ ] **Kabul.** İzi yazılamayan değişiklik de geri alınır; elle silinen veya değiştirilen iz kaydı denetimde yakalanır; sınırın dışındaki ayar reddedilir. Kılavuza üç dilde sayfa eklenir.

### Tabloyu ve formu sunucuya bağlamak

Bugün ekrandaki tablo, kayıtların hepsi elindeyken çalışır. Büyük listede tablonun durumu sunucuya sorulur ve yalnız istenen sayfa gelir. Veri erişimine dayanır; kayda göre izin varsa liste ve sayı ona göre süzülür.

- [ ] **Ortak soru ve yanıt.** Tablonun araması, filtreleri, sıralaması ve sayfası tek bir soru biçimine; kayıtlar, toplam ve sonraki sayfanın yeri tek bir yanıt biçimine çevrilir. Biçim tek yerde tanımlıdır; web, masaüstü, Android ve iPhone aynısını kullanır. Sunucu, soruda yalnız tablonun bildirdiği sütunlarda aramaya, süzmeye ve sıralamaya izin verir; bildirilmeyen sütun adı reddedilir.
- [ ] **Sayfalama.** İki yol sunulur: sayfa numarası ve “daha fazla yükle”. Varsayılan sayfa numarasıdır. Çok büyük listede toplam, üst sınıra kadar sayılır ve sınır aşılınca “şu kadardan çok” diye gösterilir.
- [ ] **Ekrandaki tablo.** Tablo, kayıtlarını getiren işi uygulamadan alır; yüklenirken, boşken ve hata verdiğinde eldeki durumlarını gösterir. Kullanıcı yazarken her harfte soru gitmez, yazma durunca gider; eskiyen yanıt yok sayılır. Dışa aktarma, filtreden geçen bütün kayıtları sunucudan ister.
- [ ] **Form.** Sunucu, ekrandaki formun tanımını ve kurallarını aynen çalıştırır; tarayıcıyı atlayan istek de denetlenir. Sunucunun bulduğu hata alanın adıyla döner ve ekranda o alanın altına, kullanıcının dilinde yazılır.
- [ ] **Sunucu tarafı.** Çekirdek hiçbir sunucu kütüphanesine bağlanmaz. Axum için hazır bağlantı ayrı paket olarak gelir; başka kütüphane kullanan aynı çekirdeği kendi bağlar.
- [ ] **Kabul.** Aynı soru üç veritabanında aynı sayfayı verir; bildirilmeyen sütunla gelen soru reddedilir; sunucunun bulduğu hata dört ortamda doğru alanın altında görünür. Kılavuza üç dilde sayfa eklenir.

### İçe aktarma

Eldeki doğrulama, form ve Excel parçalarına dayanır; sunucuda da ekranda da çalışır.

- [ ] **Okuma.** Excel ve CSV dosyası okunur. Sayı, tutar ve tarih kullanıcının diline göre okunur. Dosyanın boyutu ve satır sayısı sınırlıdır; sınırı uygulama belirler.
- [ ] **Eşleştirme.** Dosyadaki sütunlar formun alanlarıyla eşleştirilir; adı tutan sütun kendiliğinden eşleşir, kalanını kullanıcı seçer. Zorunlu alanı eşleşmeyen dosya alınmaz.
- [ ] **Denetim ve rapor.** Her satır alanların kurallarıyla denetlenir. Rapor, hatalı satırın numarasını, alanını ve hatanın cümlesini kullanıcının dilinde verir. Hatalı satırlar, yanlarında hata sütunuyla ayrı bir dosya olarak indirilir.
- [ ] **Hatalı satırda davranış.** İki yol sunulur. Varsayılan: geçerli satırlar alınır, hatalılar raporlanır. Öteki: tek hatalı satır bütün dosyayı durdurur ve hiçbir satır alınmaz.
- [ ] **Ekran tarafı.** Dosya seçme, eşleştirme, önizleme ve rapor adımlarından oluşan hazır ekran dört ortamda bulunur.
- [ ] **Kabul.** Üç dilin yazımıyla hazırlanmış dosyalar aynı kayıtları verir; hatalı satırların raporu ve indirilen dosyası sınanır. Kılavuza üç dilde sayfa eklenir.

### Başlangıç komutu

- [ ] **Yeni uygulama.** Tek komut boş klasöre çalışan bir uygulama kurar. Komut ortamları (web, masaüstü, Android, iPhone) ve dilleri sorar; yanıtlar komut satırında da verilebilir. Kurulan uygulama, kılavuzdaki sıfırdan başlama sayfasının anlattığıyla aynıdır.
- [ ] **Sonradan eklemek.** Aynı komut var olan uygulamaya yeni bir ortam veya dil ekler; elle değiştirilmiş dosyanın üstüne yazmaz, farkı gösterir.
- [ ] **Sunucu parçaları.** Veri erişimi, giriş ve izin paketleri yayımlandıkça komut onları da seçenek olarak sunar.
- [ ] **Kabul.** Komutun kurduğu uygulama her denetimde, seçeneklerin her biriyle derlenir. Sıfırdan başlama sayfası komutu anlatacak biçimde üç dilde güncellenir; elle kurma adımları sayfada kalır.

### Günlük tutma

Uygulamanın çalışırken tuttuğu teknik kayıttır. Değişiklik izinden ayrıdır: iz kimin neyi değiştirdiğini kalıcı olarak tutar, günlük sistemin ne yaptığını ve nerede takıldığını bir süre tutar. Yaygın `tracing` kütüphanesinin üstüne kurulur; günlük yeniden yazılmaz.

- [ ] **İstek numarası.** Her istek bir numara alır. Numara, o isteğin sunucudaki bütün günlük satırlarında, hata yanıtında ve kullanıcıya gösterilen hata kodunda aynıdır.
- [ ] **Kendiliğinden gelen bilgi.** Her satır kullanıcıyı, kurumu ve modülü taşır; yazılımcı bunları elle eklemez.
- [ ] **Gizli bilgi.** Formda ve ayarda gizli diye işaretlenen alanın değeri günlüğe yazılmaz. Parola, anahtar ve kimlik numarası gibi bilinen adlar kendiliğinden yıldızlanır.
- [ ] **Düzey.** Ayrıntı düzeyi uygulama durdurulmadan, ayardan ve modül başına değişir.
- [ ] **Yazılacak yer.** Dört yer sunulur, uygulama seçer; varsayılan ilkidir. Ekran ve dönen dosya. Veritabanı: saklama süresi ayardan gelir, eldeki günlük ekranı düzeye, istek numarasına, kullanıcıya ve zamana göre arar. Dış toplama hizmeti: günlük, izleme hizmetlerinin ortak kuralıyla gönderilir. Cihazdan sunucuya: tarayıcıda, masaüstünde ve telefonda oluşan hatalar sunucunun günlüğüne gider; bağlantı yokken sıraya girer, sayısı ve boyutu sınırlıdır.
- [ ] **Biçim.** Düz yazı ve makinenin okuduğu biçim sunulur.
- [ ] **Kabul.** Bir isteğin numarasıyla bütün satırları bulunur; gizli alanın değeri hiçbir yerde görünmez; cihazdan gelen hata sunucuda aynı numarayla bulunur. Kılavuza üç dilde sayfa eklenir.

### Hata yönetimi

Hatalar tek düzenle sınıflanır, kullanıcıya sade gösterilir ve günlüğe ayrıntısıyla yazılır. Sunucuda, web'de, masaüstünde ve telefonda aynı türler kullanılır.

- [ ] **Ortak türler.** Geçersiz girdi, giriş gerekli, izin yok, kayıt bulunamadı, kayıt zaten var, başkası değiştirdi, çok istek, geçici hata ve beklenmeyen hata. Uygulama kendi türünü ekler.
- [ ] **İki yüz.** Kullanıcı sade bir cümle ve hata kodunu görür; hata kodu isteğin numarasıdır. Tablo adı, sorgu ve iç adres gibi teknik ayrıntı yalnız günlüğe yazılır, hiçbir yanıtta bulunmaz.
- [ ] **Ortak yanıt.** Sunucunun hata yanıtı tek biçimdedir: tür, alan hataları ve hata kodu. Hazır sunucu bağlantısı türü yanıtın durumuna çevirir.
- [ ] **Cümleler.** Her türün cümlesi üç dilde hazırdır; uygulama kendi cümlesini verebilir.
- [ ] **Gösterim.** Her türün dört ortamda hazır gösterimi vardır: alan hatası alanın altında, kısa süren hata bildirimde, sayfanın yüklenemediği durum “yeniden dene” düğmesiyle sayfada. Oturum düştüyse giriş ekranı açılır ve kullanıcı kaldığı yere döner.
- [ ] **Yeniden deneme.** Yalnız geçici hatada, artan beklemeyle ve sınırlı sayıda yapılır. Kayıt ekleyen iş, aynı isteğin iki kez işlenmesini önleyen istek anahtarıyla yeniden denenir; anahtarı kullanmak uygulamanın seçimidir.
- [ ] **Çökme.** Beklenmeyen hata yakalanır ve günlüğe yazılır; uygulama kapanmaz, hata ekranını ve hata kodunu gösterir.
- [ ] **Kabul.** Her tür dört ortamda doğru yerde ve doğru dilde görünür; beklenmeyen hatanın ayrıntısı yanıtta bulunmaz; aynı anahtarla iki kez gelen istek bir kez işlenir. Kılavuza üç dilde sayfa eklenir.

### Arka plan ve zamanlı işler

Kullanıcıyı bekletmeden arkada yapılan ve belli saatte çalışan işlerdir. Veri erişimine dayanır; her iş kurumunu, başlatan kullanıcıyı ve istek numarasını taşır.

- [ ] **İş sırası.** İş sıraya yazılır ve arkada çalışır; sıraya yazma, onu doğuran değişiklikle aynı işin içindedir, biri olup öteki olmaz. Sıra iki yerde durabilir: veritabanında (ek kurulum istemez, varsayılan) ya da uygulamanın bağladığı sıra hizmetinde.
- [ ] **Tek sahip.** Birden çok sunucu çalışırken bir işi yalnız biri alır. İşi alan sunucu kapanırsa iş bir süre sonra yeniden alınabilir olur.
- [ ] **Yeniden deneme.** Başarısız iş artan beklemeyle sınırlı sayıda yeniden denenir; sonunda da olmazsa başarısız işler listesine düşer. Yönetici listeden nedeni görür, işi yeniden başlatır veya siler.
- [ ] **Zamanlı iş.** İş belli saatte veya belli aralıkla çalışır; saat, kurumun saat dilimine göre okunur. Sunucu kapalıyken kaçan çalışmanın sonradan yapılıp yapılmayacağını uygulama seçer.
- [ ] **İlerleme.** Uzun iş yüzdesini bildirir; kullanıcı ekranda ilerlemeyi görür, işi iptal eder ve bitince bildirim alır.
- [ ] **Ekran tarafı.** Süren, bekleyen ve başarısız işlerin listesi.
- [ ] **Kabul.** İki sunucuyla aynı iş bir kez çalışır; yarıda kesilen iş yeniden alınır; üç veritabanında sınanır. Kılavuza üç dilde sayfa eklenir.

### Bildirim ve ileti gönderme

Kullanıcıya haber ulaştırmanın ortak yoludur. Gönderim arka plan işiyle yapılır; gönderen hizmetler uygulamanın bağladığı parçalardır.

- [ ] **Şablon.** İleti tek şablondan üretilir; şablon üç dilde yazılır ve alıcının diline göre seçilir. Sayı, tutar ve tarih alıcının diline göre yazılır.
- [ ] **E-posta ve SMS.** Gönderimin ortak çağrısı verilir; e-posta ve SMS hizmetini uygulama bağlar. Gönderilemeyen ileti yeniden denenir ve sonucu kaydedilir.
- [ ] **Uygulama içi bildirim.** Bildirim kuruma ve kullanıcıya bağlı kaydedilir. Ekranda zil simgesi, okunmamış sayısı ve bildirim listesi bulunur; bildirim ilgili kayda götürür.
- [ ] **Tercihler.** Kullanıcı hangi tür bildirimi hangi yoldan alacağını seçer. Güvenlikle ilgili bildirimler kapatılamaz.
- [ ] **Canlı bağlantı.** Bildirim ve sohbet iletisi sayfa yenilenmeden düşer. Bağlantı kopunca kendiliğinden yeniden kurulur ve arada kaçanlar alınır. Birden çok sunucuda çalışır. Eldeki sohbet ekranı buna bağlanır.
- [ ] **Telefon bildirimi.** Uygulama kapalıyken Android ve iPhone'a bildirim gider. Cihazın kaydı, kullanıcı çıkış yapınca silinir. Bildirime basınca ilgili ekran açılır.
- [ ] **Kabul.** Aynı bildirim, tercihe göre doğru yollardan ve alıcının dilinde gider; kopan canlı bağlantıdan sonra kaçan ileti gelir. Kılavuza üç dilde sayfa eklenir.

### Dosya deposu

Yüklenen dosyaların saklanması ve yetkiyle verilmesidir. Veri erişimine ve izin katmanına dayanır.

- [ ] **Saklama yeri.** İki yer sunulur: sunucunun klasörü (varsayılan) ve bulut deposu. Uygulama kendi yerini de bağlar.
- [ ] **Yükleme kuralı.** Boyut, tür ve sayı sınırı eldeki dosya kuralıyla aynıdır ve sunucuda yeniden denetlenir. Tür, uzantıya değil içeriğe bakılarak belirlenir. Dosya adı saklanacak yere yol olarak kullanılmaz.
- [ ] **Yetkiyle vermek.** Dosya bir kayda bağlıdır; onu yalnız o kaydı görmeye izni olan indirir. İndirme bağlantısı süreli ve tek kullanıcıya özeldir. Bir kurumun dosyası başka kuruma verilmez.
- [ ] **Büyük dosya.** Yükleme parça parça yapılır, yarıda kalan kaldığı yerden sürer; ekranda ilerleme görünür.
- [ ] **Temizlik.** Hiçbir kayda bağlanmamış dosya bir süre sonra silinir; silinen kaydın dosyası da silinir. Zararlı yazılım taraması için uygulamanın bağlayacağı bir yer bulunur.
- [ ] **Kabul.** Uzantısı değiştirilmiş dosya reddedilir; başka kurumun ve izni olmayanın indirmesi reddedilir; iki saklama yerinde sınanır. Kılavuza üç dilde sayfa eklenir.

### İzleme ve dış bağlantı

Uygulamayı işleten kişinin ve dış sistemlerin kullandığı yollardır.

- [ ] **Sağlık denetimi.** İki ayrı soru yanıtlanır: uygulama çalışıyor mu, istek almaya hazır mı. Veritabanına ulaşılamıyorsa veya tablolar beklenen sürümde değilse hazır değildir. Modül ve uygulama kendi denetimini ekler. Yanıt iç ayrıntı taşımaz.
- [ ] **Ölçümler.** İstek sayısı, süre ve hata oranı; bekleyen ve başarısız iş sayısı; veritabanı bağlantılarının durumu. İzleme hizmetlerinin ortak kuralıyla verilir. Ölçüm kişisel veri taşımaz.
- [ ] **Bağlantı anahtarı.** Dış sisteme verilen anahtar bir kuruma bağlıdır ve yalnız seçilen izinleri taşır; veren kişi kendinde olmayan izni veremez. Anahtarın kendisi saklanmaz, yalnız bir kez gösterilir. Süresi olabilir, istenince iptal edilir; her kullanımı ve iptali ize yazılır.
- [ ] **Hız sınırı.** Kişi, kurum, anahtar ve gelen adres başına istek sınırı; sınırlar ayardan gelir. Aşan istek, ne zaman yeniden denenebileceğini söyleyen “çok istek” hatasını alır. Birden çok sunucuda ortak sayılır.
- [ ] **Ekran tarafı.** Bağlantı anahtarlarının yönetimi ve sistemin durumunu gösteren sayfa.
- [ ] **Kabul.** Veritabanı kesilince hazır yanıtı değişir; iptal edilen anahtar reddedilir; sınırı aşan istek reddedilir, öteki kullanıcının isteği geçer. Kılavuza üç dilde sayfa eklenir.

### Şifreli alan ve kişisel veri

- [ ] **Şifreli alan.** Tablo tanımında şifreli diye işaretlenen alanın değeri veritabanında şifreli durur ve okunurken açılır. Değer tablosuna ve satırına bağlıdır; başka satıra taşınan değer açılmaz. Şifreleme yazılmaz, bilinen kütüphaneler kullanılır.
- [ ] **Arama ve tekillik.** Şifreli alanda tam eşleşme araması ve tekillik, değerin anahtarlı özetini tutan ikinci sütunla yapılır. Sıralama ve içinde arama yapılamaz; kılavuz bunu açıkça söyler.
- [ ] **Anahtar.** Üst anahtar üç yerden gelebilir: sunucudaki dosya (varsayılan), ortam ve uygulamanın bağladığı anahtar hizmeti. Anahtarı değiştiren komut eski veriyi yeni anahtarla yeniden şifreler ve yarıda kalırsa sürer.
- [ ] **Kişisel veri.** Kişisel diye işaretlenen alanlar üzerinden bir kişinin bütün verisi dışa verilir ve silinir. Silme değişiklik izini bozmaz; izde kişinin yerinde yalnız numarası kalır.
- [ ] **Açık rıza.** Rıza metninin sürümü ile kimin ne zaman kabul ettiği ve geri aldığı kaydedilir; metin değişince yeniden sorulur.
- [ ] **Kabul.** Veritabanında hiçbir şifreli değer açık görünmez; anahtar değişiminden sonra bütün değerler okunur; silinen kişinin verisi hiçbir tabloda kalmaz. Kılavuza üç dilde sayfa eklenir.

### Önbellek

- [ ] **Ortak çağrı.** Değer kısa adla konur, okunur ve süresi dolunca düşer. İki yer sunulur: sunucunun belleği (varsayılan) ve uygulamanın bağladığı ortak önbellek hizmeti.
- [ ] **Kurum ayrımı.** Önbellekteki ad kendiliğinden kurumu taşır; bir kurumun değeri ötekine görünmez.
- [ ] **Yenileme.** Kayıt değişince ilgili değer silinir; birden çok sunucuda silme hepsine ulaşır. İzin ve ayar okuması önbelleği kullanır; izin kararı yazımdan hemen önce yine veritabanından verilir.
- [ ] **Kabul.** Değişen kayıt bütün sunucularda eski değeriyle görünmez; bir kurum ötekinin değerini okuyamaz. Kılavuza üç dilde sayfa eklenir.

### Genel arama

- [ ] **Bildirim.** Modül, aranacak kayıt türlerini ve alanlarını bildirir. Sonuç; kaydın türünü, başlığını, kısa açıklamasını ve gidilecek yerini taşır.
- [ ] **İzin.** Yalnız kullanıcının kurumundaki, görmeye izni olan ve kapsamına giren kayıtlar listelenir.
- [ ] **Arama yolu.** İki yol sunulur: veritabanında arama (varsayılan) ve uygulamanın bağladığı arama hizmeti.
- [ ] **Ekran tarafı.** Eldeki komut paletine ve üst çubuktaki aramaya bağlanır; soru, yazma durunca gider.
- [ ] **Kabul.** Üç veritabanında aynı sonuç; izni olmayan kayıt ve başka kurumun kaydı sonuçta çıkmaz. Kılavuza üç dilde sayfa eklenir.

### Yedek ve veri taşıma

- [ ] **Dışa verme.** Bir kurumun bütün kayıtları ve dosyaları tek pakete yazılır. Paketin biçimi veritabanı türünden bağımsızdır.
- [ ] **Geri yükleme.** Paket boş bir kuruma yüklenir. Paketin tablo sürümü eskiyse tablo değişiklikleri uygulanır; yeniyse yükleme reddedilir.
- [ ] **Güvenlik.** Paket şifrelidir ve anahtarı ayrı verilir. İşi yalnız yetkili başlatır; başlatma ve bitiş ize yazılır.
- [ ] **Çalışma.** Arka plan işi olarak yürür, ilerlemesini gösterir ve yarıda kalırsa sürer.
- [ ] **Kabul.** Bir veritabanı türünden alınan kurum, başka türdeki kurulumda aynı kayıtlar ve dosyalarla açılır. Kılavuza üç dilde sayfa eklenir.

### Hazır kurallar ve ortak kayıtlar

- [ ] **Kurallar.** Vergi numarası, plaka, posta kodu ve kart numarası kuralları; hata kodları ve üç dilde cümleleriyle. Kart numarası yalnız denetlenir, saklanmaz. Kurallar ülkeye göre çalışır; ilk Türkiye yazılır, başka ülke eklenebilir.
- [ ] **Adres.** Ülke, il, ilçe ve açık adres; il ve ilçe listesi ayrı veri olarak gelir. Adres alanı dört ortamda bulunur.
- [ ] **Kişi ve kuruluş.** Ad ve iletişim bilgilerini taşıyan hazır kayıt türleri; kişisel alanları şifreli alanla saklanır. Uygulama bu türleri kullanmak zorunda değildir.
- [ ] **Kabul.** Her kuralın geçerli ve geçersiz örnekleri; adres alanı dört ortamda. Kılavuza üç dilde örnek eklenir.

### Takvim ve belge numarası

- [ ] **İş günü.** Hafta sonu günleri ve resmi tatiller kuruma göre tanımlanır; kurum kendi tatilini ekler. Hesaplar: belli sayıda iş günü sonrası, iki tarih arasındaki iş günü ve vade tarihi.
- [ ] **Belge numarası.** Seri; ön ek, yıl ve basamak sayısıyla tanımlanır, kurum ve yıl başına ilerler. İki yol sunulur. Boşluksuz (varsayılan): numara kayıtla aynı işin içinde alınır, geri alınan iş numara harcamaz. Hızlı: numara önceden alınır, arada boşluk kalabilir.
- [ ] **Kabul.** Aynı anda gelen yüz kayıt yüz ardışık numara alır; tatile denk gelen vade sonraki iş gününe kayar. Kılavuza üç dilde sayfa eklenir.

### İş akışı ve onay

Bir kaydın belli durumlardan geçmesini, birine atanmasını ve onaylanmasını yönetir. Onay, iş akışının bir adım türüdür. Talep yönetimi ve belge onayı gibi ürünlerin çekirdeğidir.

- [ ] **Durumlar ve geçişler.** Akış durumlardan ve aralarındaki geçişlerden oluşur: “Açık, İnceleniyor, Çözüldü, Kapandı” gibi. Hangi durumdan hangisine geçileceği, geçişi kimin yapabileceği ve geçişte hangi alanların dolu olması gerektiği tanımlıdır; tanımlı olmayan geçiş reddedilir. Akış kodda tanımlanır ya da uygulama yöneticinin ekrandan düzenlemesine açar. Süren kayıtlar, başladıkları akış sürümüyle tamamlanır.
- [ ] **Atama.** Kayıt bir kişiye veya ekibe atanır; ekipteki biri işi üstüne alır. “Bana atananlar” ve “ekibimin işleri” listeleri bulunur. Atama kuralı seçilebilir: elle, sırayla ya da en az işi olana.
- [ ] **Onay adımı.** Adımı kimin onaylayacağı role, birimin yöneticisine veya belli bir kişiye göre belirlenir; birden çok onaylayan varsa hepsinin mi, birinin mi onayının yeteceği seçilir. Adım bir koşula bağlanabilir, örneğin tutar bir sınırı aşınca. İşlemler: onaylamak, gerekçesiyle geri çevirmek, düzeltme istemek ve devretmek. Kişinin kendi talebini onaylayıp onaylayamayacağını uygulama seçer; varsayılan onaylayamamasıdır.
- [ ] **Süre hedefi.** Duruma veya önceliğe göre süre tanımlanır: “acil talep dört saatte yanıtlanır”. Süre, kurumun iş günü ve saatlerine göre işler. Dolmak üzereyken uyarı gider, dolunca iş üst kişiye geçer.
- [ ] **Kayıt.** Her geçiş, atama ve onay ize yazılır; ilgili kişiye bildirim gider.
- [ ] **Ekran tarafı.** Eldeki akış ekranı ve iş panosu akışa bağlanır; bekleyen onaylar ve atanan işler listeleri, yönetici için akış düzenleme ekranı eklenir.
- [ ] **Kabul.** Tanımsız geçiş, yetkisiz onay ve eksik alanla geçiş reddedilir; koşullu adım, geri çevirme ve süre dolunca devretme sınanır. Kılavuza üç dilde sayfa eklenir.

### Özet ve rapor

- [ ] **Özet sorusu.** Kayıtlar bir alana veya tarihe (gün, ay, yıl) göre gruplanır; toplam, sayı, ortalama, en az ve en çok hesaplanır. Filtreler tablo sorusuyla aynıdır. Hesap veritabanında yapılır ve kayda göre izin uygulanır.
- [ ] **Çıktı.** Sonuç eldeki grafiğe, özet kartına, panoya ve tabloya verilir; Excel'e ve PDF'e aktarılır.
- [ ] **Rapor tanımı.** Rapor saklanır, paylaşılır ve zamanlı olarak e-postayla gönderilir.
- [ ] **Rapor kurucu.** İsteğe bağlıdır: kullanıcı ekrandan alan, grup ve filtre seçerek kendi raporunu kurar.
- [ ] **Kabul.** Aynı özet üç veritabanında aynı sonucu verir; kapsam dışındaki kayıt toplama girmez. Kılavuza üç dilde sayfa eklenir.

### Çevrimdışı çalışma

- [ ] **Düzeyler.** Üç düzey sunulur, uygulama seçer. Yalnız okuma (varsayılan): son görülen kayıtlar bağlantı yokken de görünür. Bekleyen işlemler: bağlantısız girilen kayıt sıraya girer, bağlantı gelince gönderilir. İki yönlü eşitleme: cihaz ve sunucu birbirinin değişikliğini alır. İlk iki düzey önce yazılır; üçüncüsü ayrı bir kararla başlar.
- [ ] **Çakışma.** Kayıt arada sunucuda değiştiyse üç yol sunulur: kullanıcıya sormak (varsayılan), son yazanın kazanması, sunucunun kazanması.
- [ ] **Güvenlik.** Cihazdaki veri şifreli durur ve çıkışta silinir. Gönderilen her işlem sunucuda izin ve kurallarla yeniden denetlenir.
- [ ] **Ekran tarafı.** Bağlantı durumu, bekleyen işlem sayısı ve çakışmayı çözme ekranı.
- [ ] **Kabul.** Bağlantısız girilen kayıt bağlantı gelince bir kez işlenir; çakışan kayıt sessizce ezilmez. Kılavuza üç dilde sayfa eklenir.

### Cihaz yetenekleri

- [ ] **Parmak izi ve yüz.** Uygulama açılırken ve hassas işlemden önce kişi yeniden doğrulanır. Oturum anahtarı cihazın kasasında durur ve bununla açılır. Parolanın yerini almaz.
- [ ] **Kamera.** Barkod ve karekod okuma ile belge fotoğrafı; form alanı olarak kullanılır.
- [ ] **Konum.** O anki konumu alan form alanı.
- [ ] **Ortamlar.** Android ve iPhone'da tam çalışır. Web'de ve masaüstünde cihazın verdiği kadarı çalışır; yetenek yoksa alan elle girişe döner. İzin isteme metinleri üç dilde hazırdır.
- [ ] **Kabul.** Her yetenek gerçek cihazda sınanır; izin verilmeyen durumda alan elle girişle çalışır. Kılavuza üç dilde sayfa eklenir.

### Belge ve barkod

- [ ] **Belge şablonu.** Fatura ve makbuz gibi belgeler; başlık, alıcı, satır tablosu, toplamlar ve alt bilgiden kurulur. Kurumun logosu ve bilgileri kendiliğinden gelir. Uzun tablo sayfalara bölünür ve sayfa numarası alır. Şablon kodda tanımlanır ya da uygulama yöneticinin düzenlemesine açar.
- [ ] **Üretim.** PDF hem sunucuda hem cihazda üretilir; eldeki yazdırma raporunun üstüne kurulur.
- [ ] **Barkod ve karekod.** Yaygın türler üretilir; ekranda, belgede ve etikette kullanılır.
- [ ] **Kabul.** Aynı belge üç dilde doğru yazımla ve Arapçada doğru yönde çıkar; üretilen barkod okunur. Kılavuza üç dilde sayfa eklenir.

### Paketleme ve güncelleme

- [ ] **Paketleme komutu.** Tek komut masaüstü için Windows kurulum dosyasını, Mac uygulama paketini ve Linux paketini; telefon için mağaza paketlerini hazırlar. İmza anahtarları uygulamanındır; komut anahtarı depoya yazmaz.
- [ ] **Güncelleme.** Masaüstü uygulaması yeni sürümü denetler. İki yol sunulur: yalnız haber vermek (varsayılan) ve indirip kurmak. İndirilen paket, imzası doğrulanmadan kurulmaz.
- [ ] **Sunucu.** Sunucu uygulamasını tek dosya ve kapsayıcı olarak paketleyen örnek.
- [ ] **Kabul.** Üç masaüstü ortamında kurulum ve güncelleme; imzası bozuk paketin reddi. Kılavuza üç dilde sayfa eklenir.

### Dış bağlantı belgesi ve olay bildirimi

- [ ] **Belge.** Dışa açılan işlemlerin soruları, yanıtları, hata türleri ve gerektirdiği izinler koddan, yaygın OpenAPI biçiminde üretilir. Belgeyi gösteren sayfa isteğe bağlıdır.
- [ ] **Sürüm.** Dış bağlantının sürümü adreste durur; eski sürüm belli bir süre desteklenir.
- [ ] **Olay bildirimi.** Kurum yöneticisi olayı seçer ve adresi verir. İleti imzalanır, alıcı imzayı doğrular. Gönderilemeyen ileti arka plan işiyle yeniden denenir; gönderim geçmişi ekranda görünür. Sunucunun iç ağındaki adreslere gönderim engellenir.
- [ ] **Kabul.** Belge koddaki işlemlerle birebir uyuşur; imzası tutmayan ileti alıcı örneğinde reddedilir; iç ağ adresi kabul edilmez. Kılavuza üç dilde sayfa eklenir.

### Sınama araçları ve örnek veri

- [ ] **Örnek veri.** Gerçekçi ama uydurma kişi, kuruluş, adres, telefon, IBAN, tutar ve tarih; üç dilde. Aynı başlangıç değeri aynı veriyi üretir. Üretilen değerler eldeki kurallardan geçer.
- [ ] **Sunucu sınaması.** Geçici veritabanı, hazır kurum ve kullanıcı, elle ilerletilen saat ve gönderilen e-posta ile SMS'i okumaya yarayan sahte kutu.
- [ ] **Ekran sınaması.** Eldeki ekran sınama yardımcıları uygulamayı yazana açılır; ekran okuyucunun gördüğü yapı denetlenir.
- [ ] **Kabul.** Kılavuzdaki sınama örnekleri bu araçlarla yazılır ve denetimde çalışır. Kılavuza üç dilde sayfa eklenir.

### Kurulum ayarları

Çalışırken değişen ayarlardan ayrıdır: bunlar uygulama açılırken okunur ve değişmesi yeniden başlatma ister.

- [ ] **Kaynaklar.** Değer dosyadan, ortamdan ve komut satırından okunur; hangisinin önce geldiği bellidir.
- [ ] **Tanım.** Her değerin adı, türü ve varsayılanı kodda tanımlıdır. Eksik veya yanlış değer açılışta adıyla ve nedeniyle söylenir; uygulama yarım açılmaz. Tanınmayan ad uyarı verir.
- [ ] **Gizli değer.** Günlükte ve hata iletisinde görünmez; ayrı bir gizli dosyadan veya uygulamanın bağladığı gizli bilgi hizmetinden okunabilir.
- [ ] **Örnek dosya.** Bütün değerleri açıklamalarıyla taşıyan örnek ayar dosyası komutla üretilir.
- [ ] **Kabul.** Eksik ve yanlış değerin iletisi; öncelik sırası; gizli değerin hiçbir çıktıda görünmemesi. Kılavuza üç dilde sayfa eklenir.

### Örnek ürünler

Hedefin ölçütünü sınar: SDK ile birbirinden farklı ürünler yazılabilmelidir.

- [ ] **Dört küçük ürün.** Müşteri takibi: kurum, rol, liste, form ve içe aktarma. Küçük mağaza: ürün, sepet, sipariş, bildirim ve belge. Saha uygulaması: telefon, çevrimdışı çalışma ve kamera. Talep ve belge yönetimi: yöneticinin kurduğu form, iş akışı ve onay, belge sürümü, yorum.
- [ ] **Kural.** Her biri yalnız yayımlanan paketlerle yazılır. Üründe eksik çıkan şey üründe değil SDK'da giderilir.
- [ ] **Bakım.** Ürünler denetimde derlenir ve sınanır; kılavuz örneklerini onlardan alır. Yeni bir katman bitince ilgili ürüne eklenir.

### Belge özellikleri

Dosya deposunun üstüne gelir; belge yönetim sistemi yazmak için gerekenlerdir. Her biri ayrı açılır.

- [ ] **Sürüm.** Aynı belgeye yapılan her yükleme yeni bir sürüm olur; eski sürümler durur, görülür ve geri getirilir. Sürümü kimin ne zaman yüklediği ve notu kaydedilir. Kaç sürümün saklanacağını uygulama seçer.
- [ ] **Kilit.** Belgeyi düzenlemeye alan kişi bırakana kadar başkası yeni sürüm yükleyemez. Kilit süreyle düşer; yetkili kişi kilidi kaldırır.
- [ ] **Önizleme.** PDF ve resim indirilmeden ekranda açılır; dört ortamda bulunur. Başka türlerin önizlemesi için uygulamanın bağlayacağı bir yer vardır. Önizleme de indirmeyle aynı izinden geçer.
- [ ] **İçinde arama.** Belgenin içindeki yazı çıkarılır ve genel aramaya katılır; arama izinleri burada da geçerlidir. Taranmış belgede yazıyı okuyan hizmeti uygulama bağlar.
- [ ] **Saklama süresi.** Belge türüne göre süre tanımlanır. Süre dolunca iki yol sunulur: arşive almak (varsayılan) ve silmek. Silme, yetkilinin onayından sonra yapılır ve ize yazılır; hukuki nedenle bekletilen belge silinmez.
- [ ] **Ekran tarafı.** Sürüm geçmişi, önizleme penceresi ve belgenin bilgilerini gösteren yan panel.
- [ ] **Kabul.** Eski sürüme dönüş, kilitli belgeye yüklemenin reddi, izni olmayanın önizleyememesi ve süresi dolan belgenin onaysız silinmemesi sınanır. Kılavuza üç dilde sayfa eklenir.

### Yöneticinin kurduğu form ve özel alan

Yazılımcı gerekmeden yeni form ve alan tanımlamaktır. Eldeki form ve doğrulama paketlerine dayanır; kurulan form, kodda yazılmış formla aynı kurallardan geçer.

- [ ] **Form kurucu.** Yönetici ekrandan form kurar: alanları seçer, sıralar, zorunlu yapar, kuralını ve seçeneklerini verir. Alan türleri eldeki alan türleridir. Bir alan, başka bir alanın değerine göre görünür. Form üç dilde adlandırılır.
- [ ] **Özel alan.** Kurum, var olan bir kayıt türüne kendi alanını ekler: müşteriye “bayi kodu” gibi. Özel alan listede sütun, filtrede ölçüt ve dışa aktarmada sütun olur.
- [ ] **Saklama.** Kurulan formun tanımı ve doldurulan değerler veritabanında durur; tablo değişikliği gerektirmez. Form değişince eski kayıtlar doldurulduğu sürümle okunur.
- [ ] **Bağlantılar.** Kurulan form bir iş akışına bağlanır; doldurulan değerler aranır, raporlanır ve içe aktarılır.
- [ ] **Ekran tarafı.** Form kurma ekranı web'de ve masaüstünde; kurulan formu doldurma dört ortamda bulunur.
- [ ] **Kabul.** Kurulan form dört ortamda aynı kurallarla denetlenir; sunucu da aynı tanımla denetler; form değiştikten sonra eski kayıt okunur. Kılavuza üç dilde sayfa eklenir.

### Kayda bağlı yorum ve etkinlik

Her kaydın altında yazışmayı ve olayların akışını tutar; belge, talep ve müşteri gibi her kayıt türüne eklenir.

- [ ] **Yorum.** Kayda yorum yazılır, dosya eklenir ve kişi anılır; anılan kişiye bildirim gider. Yorumu yalnız kaydı görebilen görür. Yorumun düzenlenip silinebileceği süreyi uygulama seçer.
- [ ] **İç not.** Yorum yalnız ekibin göreceği iç not olarak işaretlenebilir; talebi açan kişi iç notu görmez.
- [ ] **Etkinlik akışı.** Kaydın başına gelenler sırayla görünür: oluşturuldu, atandı, durumu değişti, onaylandı, belge eklendi. Akış değişiklik izinden beslenir; ayrı bir kayıt tutulmaz.
- [ ] **İzleme.** Kişi bir kaydı izlemeye alır ve değişikliklerinden haberdar olur.
- [ ] **Ekran tarafı.** Eldeki akış ve yazışma ekranları kayda bağlanır; dört ortamda bulunur.
- [ ] **Kabul.** Kaydı göremeyen yorumu göremez; iç not talebi açana görünmez; anılan kişi bildirim alır. Kılavuza üç dilde sayfa eklenir.
