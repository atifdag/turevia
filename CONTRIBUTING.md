# Katkı

Büyük bir değişikliğe başlamadan önce bir konu açın; yapılacak işin kapsamında anlaşalım.

## Hazırlık

Rust'ın güncel kararlı sürümü ve WebAssembly hedefi gerekir. Windows'ta komutlar Git Bash ile çalıştırılır.

```sh
rustup target add wasm32-unknown-unknown
sh tools/check.sh
```

Betik biçimi, testleri, kitaptaki örnekleri, özellikleri ve lisansları denetler. Tek bölümü çalıştırmak için adını yazın: `sh tools/check.sh test`.

Android parçalarını değiştirdiyseniz telefonu bağlayın veya sanal telefonu açın ve `sh tools/check.sh android` çalıştırın. Android SDK, NDK, JDK, Gradle ve iki Rust hedefi gerekir:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
```

iPhone parçaları Mac'te, Xcode 16 veya üstüyle `sh tools/check.sh ios` çalıştırılarak denetlenir:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
```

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

## Kurallar

Kod, belge, test ve commit kuralları [mühendislik belgesindedir](doc/devbook/engineering.md). Kullanım kitabının üç dilinden birini bilmiyorsanız bunu isteğinizde belirtin.

## Lisans

Aksini açıkça belirtmediğiniz sürece, gönderdiğiniz katkı ek koşul olmadan `MIT OR Apache-2.0` ile lisanslanır.
