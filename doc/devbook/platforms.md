# Platformlar

| Platform | Kütüphane | Denendiği yer |
| --- | --- | --- |
| Web | Leptos, WebAssembly | Chrome ve Firefox |
| Windows | Iced | Windows 11, 64 bit |
| Android | Jetpack Compose, UniFFI | Android 11 ve üstü; ARM telefon ve Intel tabanlı sanal telefon |

Android parçaları `android/` klasöründe bir Gradle kitaplığıdır. Kotlin paketinin adı `io.github.atifdag.turevia` olur. Bir Android uygulaması şöyle kurulur:

1. Uygulama depoyu sürüm etiketiyle indirir.
2. Form tanımını ve kendi kurallarını küçük bir Rust paketinde yazar. Bu paket `turevia-android` üzerine kurulur ve UniFFI'yi kendisi de ekler. Aynı form tanımı web ve masaüstü uygulamasında da kullanılır.
3. Depodaki derleme betiği bu paketi Android için derler ve Kotlin kodunu üretir.
4. Uygulama ekranını Kotlin ile, `android/` klasöründeki parçalarla kurar.

Bunun için bilgisayarda Rust, Android SDK, NDK, JDK ve Gradle bulunur. Derlenmiş hazır kitaplık dağıtılmaz. Örnek uygulama aynı yolu izler, adımları kullanım kitabı anlatır.

Belgelerde her platformun durumu ayrı yazılır: denendi, yalnızca derlendi veya desteklenmiyor.
