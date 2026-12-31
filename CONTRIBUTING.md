# Katkı

Büyük bir değişikliğe başlamadan önce bir konu açın; yapılacak işin kapsamında anlaşalım.

## Hazırlık

Depo Windows, Ubuntu ve macOS'ta aynı komutlarla kullanılır. Rust'ın güncel kararlı sürümünü ve WebAssembly hedefini kurun, sonra eksiklere bakın:

```sh
rustup target add wasm32-unknown-unknown
cargo xtask tools
```

Son komut her bölüm için `hazır` yazar veya eksik aracın adını verir. Yalnız çalışacağınız bölümün araçları yeter.

| Bölüm | Windows | Ubuntu | macOS | Gerekenler |
| --- | --- | --- | --- | --- |
| Kurallar ve web | evet | evet | evet | Node.js, [Trunk](https://trunkrs.dev), Playwright |
| Masaüstü | evet | evet | evet | Ubuntu'da `build-essential` ve `pkg-config`, macOS'ta Xcode komut satırı araçları |
| Android | evet | evet | evet | Android SDK 37.2, derleme araçları 37.0.0, NDK, JDK, Gradle |
| iPhone | hayır | hayır | evet | Xcode 16 veya üstü |

- Araçlar `PATH` üzerinden bulunur. `ANDROID_HOME` Android SDK klasörünü gösterir; NDK başka yerdeyse `ANDROID_NDK_HOME` da yazılır.
- Windows'ta `sh` komutları Git Bash ile çalıştırılır.
- Masaüstü parçaları bulunduğu sistemde sınanır. Onları değiştirdiyseniz isteğinizde hangi sistemlerde denediğinizi yazın.

Android ve iPhone için Rust hedefleri:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
```

## Denetimler

```sh
cargo xtask check
```

Bu komut biçimi, testleri, kitaptaki örnekleri, özellikleri, lisansları ve web parçalarını denetler. Tek bölümü çalıştırmak için adını yazın: `cargo xtask check test`.

- `web`, örnek uygulamayı Chrome, Firefox ve WebKit'te baştan sona dener. Playwright bir kez `npm install --global playwright` ile kurulur. `PATH` üzerindeki Chrome kullanılır, yoksa indirilir; Firefox ve WebKit her zaman Playwright'ın indirdiğidir. Ubuntu'da WebKit'in sistem paketlerini `sudo playwright install-deps webkit` kurar. Düşen testin kaydı `src/target/browser-tests` klasöründedir ve `playwright show-trace <dosya>` ile açılır.
- `android`, bağlı telefonda veya açık sanal telefonda çalışır.
- `ios` yalnız Mac'te çalışır.

## Örnek uygulamayı çalıştırmak

```sh
cargo xtask demo web
cargo xtask demo desktop
cargo xtask demo android
cargo xtask demo ios
```

- `web` sayfayı tarayıcıda açar ve kaynak değişince yeniler; [Trunk](https://trunkrs.dev) gerekir. Durdurmak için Ctrl+C'ye basın. Başka kapı için sonuna `--port 9000` ekleyin.
- `android` bağlı telefona kurar. Telefon yoksa kurulu ilk sanal telefonu başlatır.
- `ios` yalnız Mac'te çalışır ve sanal iPhone'a kurar.

## Görüntü almak

```sh
cargo xtask shots web data "lang=ar&look=dark&theme=winter"
cargo xtask shots android tap=Veri scroll=2 shot=veri
```

Görüntüler `src/target/shots` klasörüne yazılır.

- `web`, `cargo xtask check web` ile derlenmiş sayfayı telefondan geniş ekrana beş genişlikte çeker. Sayfada hata çıkarsa yazar ve başarısız olur.
- `android`, bağlı telefonda açık olan uygulamada adımları sırayla yapar: yazısına veya ekran okuyucudaki adına göre basar (`tap`) veya basılı tutar (`hold`), yazar (`type`), tuşa basar (`key`), kaydırır (`scroll`, yukarı için eksi sayı), görüntü alır (`shot`).

## Dağıtılacak program

Dağıtılacak masaüstü programını `cargo xtask build desktop` derler; hangi sistemde çalıştırılırsa onun için üretir ve `src/target/gallery/desktop/<sistem>` klasörüne koyar.

Yayımlanacak web sayfasını `cargo xtask build web` derler ve `src/target/gallery/site` klasörüne koyar. Çıktı yalnız dosyalardan oluşur, sunucu programı istemez. Yayımlanan örnek, bu klasörün içeriğini taşıyan `gh-pages` dalından sunulur.

## Kurallar

Kod, belge, test ve commit kuralları [mühendislik belgesindedir](doc/devbook/engineering.md). Kullanım kitabının üç dilinden birini bilmiyorsanız bunu isteğinizde belirtin.

## Lisans

Aksini açıkça belirtmediğiniz sürece, gönderdiğiniz katkı ek koşul olmadan `MIT OR Apache-2.0` ile lisanslanır.
