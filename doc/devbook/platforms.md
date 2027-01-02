# Platformlar

| Platform | Ekran kütüphanesi | Deneme yeri |
| --- | --- | --- |
| Web | Leptos; tarayıcıda ve sunucuda | Chrome, Firefox ve Safari |
| Windows | Iced | Windows 11 |
| macOS | Iced | macOS'in güncel sürümü |
| Linux | Iced | Ubuntu; GNOME ve KDE |
| Android | Jetpack Compose, UniFFI | Android 11 ve üstü; telefon ve sanal telefon |
| iPhone | SwiftUI, UniFFI | iOS 17 ve üstü; sanal telefon ve gerçek iPhone |

## Deneme

- **Otomatik:** Derleme ve testler `cargo xtask check` ile her sistemin kendisinde çalışır. macOS ve iPhone denetimi Mac gerektirir; her grubun sonunda bir kez yapılır.
- **Elle:** Ekran okuyucu, gerçek pencere, gerçek telefon ve Safari, her grubun sonunda hazır bir adım listesiyle denenir. Ekran okuyucular Windows Ekran Okuyucusu, VoiceOver, Orca ve TalkBack'tir.

Sürüm, bütün denemeler geçince yayımlanır. Denenen işletim sistemlerinin sürümleri o sürümün değişiklik listesine yazılır; deneyenin adı ve bilgisayarının bilgileri yazılmaz.

## Masaüstünde ekran kartı

Ekranı ekran kartı çizer; kart kullanılamazsa işlemci çizer. Seçim program açılırken kendiliğinden yapılır. `gpu` özelliği programa yalnız hedef sistemde işe yarayan sürücüleri koyar:

| Sistem | Sürücü |
| --- | --- |
| Windows | Vulkan, DirectX 12 |
| macOS | Metal |
| Linux | Vulkan, OpenGL |

- Windows'ta cam zemin için Vulkan gerekir; DirectX 12 pencereyi saydam çizmez. Vulkan yoksa zemin opaktır.
- Linux'ta X11 ve Wayland birlikte derlenir; hangisi varsa o kullanılır.
- Masaüstü programı çalışacağı sistemin kendisinde derlenir. Örnek uygulamanın dağıtılacak programını `cargo xtask build desktop` üretir. Derleme `dist` profiliyle yapılır: hızlı, küçük ve hata ayıklama bilgisi olmadan. İşlemciye özel komutlar açılmaz; program aynı türden başka bilgisayarlarda da çalışır.

## Telefon uygulaması kurmak

Kotlin parçaları `src/android/` klasöründe bir Gradle kitaplığı, Swift parçaları `src/ios/` klasöründe bir Swift paketidir. Kotlin paketinin adı `io.github.atifdag.turevia` olur. Bir uygulama şöyle kurulur:

1. Uygulama depoyu sürüm etiketiyle indirir.
2. Çeviri dosyalarını, form tanımını ve kendi kurallarını küçük bir Rust paketinde yazar. Bu paket `turevia-mobile` üzerine kurulur ve UniFFI'yi kendisi de ekler. Aynı tanım web ve masaüstü uygulamasında da kullanılır.
3. Aynı pakette `tools/phone` kitaplığını çağıran birkaç satırlık hazırlık programını çalıştırır. Program temaları ve çeviri dosyalarını uygulamadan alır; Rust paketini telefon için derler, Kotlin ve Swift kodunu, temaları ve yazı tiplerini `target/phone/<paket>` klasörüne yazar. Okunmayan renk taşıyan tema programı durdurur.
4. Uygulama ekranını Kotlin veya Swift ile, hazır parçaları kullanarak kurar.

Android için Rust, Android SDK, NDK, JDK ve Gradle; iPhone için Mac, Rust ve Xcode gerekir. Derlenmiş hazır kitaplık dağıtılmaz. Örnek uygulama aynı yolu izler, adımları kullanım kitabı anlatır.

En düşük Android sürümü `src/android/build.gradle.kts` dosyasında yazar; Rust kitaplığı da o sürüme göre derlenir. Android kitaplığı gerçek telefon (`arm64-v8a`) ve sanal telefon (`x86_64`, Apple işlemcili Mac'te `arm64-v8a`) için üretilir. Uygulama küçültülünce köprünün gerektirdiği kurallar kitaplıkla birlikte gelir.

Bir Swift paketi kendi klasörünün dışındaki kaynağı derlemez. Bu yüzden hazırlık programı `src/ios/` içindeki parçaları, üretilen kodu, yazı tiplerini, simgeleri ve Rust kitaplığını tek pakette toplar; uygulama yalnız bu paketi ekler ve `Turevia` modülünü kullanır. En düşük iOS sürümü `src/ios/Package.swift` dosyasında yazar.
