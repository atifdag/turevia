# Platformlar

| Platform | Ekran kütüphanesi | Desteklenmesi için denendiği yer |
| --- | --- | --- |
| Web | Leptos; tarayıcıda ve sunucuda | Chrome, Firefox ve Safari |
| Windows | Iced | Windows 11 |
| macOS | Iced | macOS'in güncel sürümü |
| Linux | Iced | Ubuntu; GNOME ve KDE |
| Android | Jetpack Compose, UniFFI | Android 11 ve üstü; telefon ve sanal telefon |
| iPhone | SwiftUI, UniFFI | Sanal telefon ve gerçek iPhone |

## Durum

Dört durum vardır: denendi, yalnızca derlendi, denenmedi, çalışan parçası yok. Denenmemiş platform için “denendi” yazılmaz.

| Bölüm | Windows | macOS | Linux | Web | Android | iPhone |
| --- | --- | --- | --- | --- | --- | --- |
| Kurallar ve hata cümleleri | Denendi | Denenmedi | Denendi (Ubuntu 24.04) | Yalnızca derlendi | Denenmedi | Denenmedi |
| Ekran parçaları | Yok | Yok | Yok | Yok | Yok | Yok |

## Deneme

- **Otomatik:** Derleme ve testler `sh tools/check.sh` ile her sistemin kendisinde çalışır. macOS ve iPhone denetimi Mac gerektirir; her grubun sonunda bir kez yapılır.
- **Elle:** Ekran okuyucu, gerçek pencere ve gerçek telefon, her grubun sonunda hazır bir adım listesiyle denenir. Ekran okuyucular Windows Ekran Okuyucusu, VoiceOver, Orca ve TalkBack'tir.

Sonuçlar işletim sisteminin sürümüyle birlikte bu belgeye yazılır; deneyenin adı ve bilgisayarının bilgileri yazılmaz. Sürüm, bütün denemeler geçince yayımlanır.

## Telefon uygulaması kurmak

Kotlin parçaları `android/` klasöründe bir Gradle kitaplığı, Swift parçaları `ios/` klasöründe bir Swift paketidir. Kotlin paketinin adı `io.github.atifdag.turevia` olur. Bir uygulama şöyle kurulur:

1. Uygulama depoyu sürüm etiketiyle indirir.
2. Form tanımını ve kendi kurallarını küçük bir Rust paketinde yazar. Bu paket `turevia-mobile` üzerine kurulur ve UniFFI'yi kendisi de ekler. Aynı tanım web ve masaüstü uygulamasında da kullanılır.
3. Depodaki derleme betiği bu paketi telefon için derler, Kotlin ve Swift kodunu üretir.
4. Uygulama ekranını Kotlin veya Swift ile, hazır parçaları kullanarak kurar.

Android için Rust, Android SDK, NDK, JDK ve Gradle; iPhone için Mac, Rust ve Xcode gerekir. Derlenmiş hazır kitaplık dağıtılmaz. Örnek uygulama aynı yolu izler, adımları kullanım kitabı anlatır.
