# Platformlar

| Platform | Ekran kütüphanesi | Desteklenmesi için denendiği yer |
| --- | --- | --- |
| Web | Leptos; tarayıcıda ve sunucuda | Chrome, Firefox ve Safari |
| Windows | Iced | Windows 11 |
| macOS | Iced | Apple işlemcili Mac |
| Linux | Iced | Ubuntu; GNOME ve KDE |
| Android | Jetpack Compose, UniFFI | Android 11 ve üstü; ARM telefon ve Intel tabanlı sanal telefon |
| iPhone | SwiftUI, UniFFI | Sanal telefon ve gerçek iPhone |

## Durum

Dört durum vardır: denendi, yalnızca derlendi, denenmedi, çalışan parçası yok. Denenmemiş platform için “denendi” yazılmaz.

| Bölüm | Windows | macOS | Linux | Web | Android | iPhone |
| --- | --- | --- | --- | --- | --- | --- |
| Kurallar ve hata cümleleri | Denendi | Denenmedi | Denendi (Ubuntu 24.04) | Yalnızca derlendi | Denenmedi | Denenmedi |
| Ekran parçaları | Yok | Yok | Yok | Yok | Yok | Yok |

## Deneme

- **Otomatik:** Derleme ve testler `sh tools/check.sh` ile her sistemin kendisinde çalışır. Windows bilgisayarında Linux denetimi WSL içindeki Ubuntu'da yapılır; başka bir dağıtım veya boş bir ortam gerekirse Docker kullanılır. macOS ve iPhone denetimini proje sahibi kendi Mac'inde başlatır; her grubun sonunda bir kez yeterlidir.
- **Elle:** Ekran okuyucuyu, macOS'i, Linux'u ve gerçek telefonları proje sahibi hazır bir adım listesiyle dener. Her grubun sonunda o grubun listesi verilir. Ekran okuyucular Windows Ekran Okuyucusu, VoiceOver, Orca ve TalkBack'tir.

Sonuçlar kullanılan sürümlerle birlikte bu belgeye yazılır. Sürüm, bütün denemeler geçince yayımlanır.

## Telefon uygulaması kurmak

Kotlin parçaları `android/` klasöründe bir Gradle kitaplığı, Swift parçaları `ios/` klasöründe bir Swift paketidir. Kotlin paketinin adı `io.github.atifdag.turevia` olur. Bir uygulama şöyle kurulur:

1. Uygulama depoyu sürüm etiketiyle indirir.
2. Form tanımını ve kendi kurallarını küçük bir Rust paketinde yazar. Bu paket `turevia-mobile` üzerine kurulur ve UniFFI'yi kendisi de ekler. Aynı tanım web ve masaüstü uygulamasında da kullanılır.
3. Depodaki derleme betiği bu paketi telefon için derler, Kotlin ve Swift kodunu üretir.
4. Uygulama ekranını Kotlin veya Swift ile, hazır parçaları kullanarak kurar.

Android için Rust, Android SDK, NDK, JDK ve Gradle; iPhone için Mac, Rust ve Xcode gerekir. Derlenmiş hazır kitaplık dağıtılmaz. Örnek uygulama aynı yolu izler, adımları kullanım kitabı anlatır.
