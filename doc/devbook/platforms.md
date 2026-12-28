# Platformlar

| Platform | Ekran kütüphanesi | Deneme yeri |
| --- | --- | --- |
| Web | Leptos; tarayıcıda ve sunucuda | Chrome, Firefox ve Safari |
| Windows | Iced | Windows 11 |
| macOS | Iced | macOS'in güncel sürümü |
| Linux | Iced | Ubuntu; GNOME ve KDE |
| Android | Jetpack Compose, UniFFI | Android 11 ve üstü; telefon ve sanal telefon |
| iPhone | SwiftUI, UniFFI | Sanal telefon ve gerçek iPhone |

## Deneme

- **Otomatik:** Derleme ve testler `sh tools/check.sh` ile her sistemin kendisinde çalışır. macOS ve iPhone denetimi Mac gerektirir; her grubun sonunda bir kez yapılır.
- **Elle:** Ekran okuyucu, gerçek pencere, gerçek telefon, Firefox ve Safari, her grubun sonunda hazır bir adım listesiyle denenir. Ekran okuyucular Windows Ekran Okuyucusu, VoiceOver, Orca ve TalkBack'tir.

Sürüm, bütün denemeler geçince yayımlanır. Denenen işletim sistemlerinin sürümleri o sürümün değişiklik listesine yazılır; deneyenin adı ve bilgisayarının bilgileri yazılmaz.

## Telefon uygulaması kurmak

Kotlin parçaları `src/android/` klasöründe bir Gradle kitaplığı, Swift parçaları `src/ios/` klasöründe bir Swift paketidir. Kotlin paketinin adı `io.github.atifdag.turevia` olur. Bir uygulama şöyle kurulur:

1. Uygulama depoyu sürüm etiketiyle indirir.
2. Form tanımını ve kendi kurallarını küçük bir Rust paketinde yazar. Bu paket `turevia-mobile` üzerine kurulur ve UniFFI'yi kendisi de ekler. Aynı tanım web ve masaüstü uygulamasında da kullanılır.
3. Depodaki derleme betiği bu paketi telefon için derler, Kotlin ve Swift kodunu üretir.
4. Uygulama ekranını Kotlin veya Swift ile, hazır parçaları kullanarak kurar.

Android için Rust, Android SDK, NDK, JDK ve Gradle; iPhone için Mac, Rust ve Xcode gerekir. Derlenmiş hazır kitaplık dağıtılmaz. Örnek uygulama aynı yolu izler, adımları kullanım kitabı anlatır.
