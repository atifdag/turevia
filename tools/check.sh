#!/bin/sh
# Denetimlerin tek kaynağı. Her bilgisayarda aynı betik çalışır.
# Çıkış değeri: 0 sorun yok, 1 kurala uymayan yer var, 2 yanlış kullanım veya eksik araç.
set -u
cd "$(dirname "$0")/.." || exit 2

run() {
    echo "> $*"
    "$@" || exit 1
}

missing() {
    echo "Eksik: $1" >&2
    exit 2
}

# `cargo tree` çıktısında Turevia'ya ait olmayan paketleri yazar.
foreign() {
    grep -vE '^turevia(-[a-z]+)* v[0-9]' | grep -v '^$'
}

# Kod açıklaması tek başına okunur; belge adı geçen açıklama satırlarını yazar.
doc_mentions() {
    names='(\.md|devbook|userbook|CHANGELOG|README|PLAN)([^a-zA-Z]|$)'
    grep -rnE "//.*$names" --include='*.rs' --include='*.kt' --include='*.kts' \
        --include='*.swift' --include='*.css' --include='*.mjs' "$@"
    grep -rnE "^[[:space:]]*#.*$names" --include='*.sh' --include='*.toml' --include='*.yml' "$@"
}

comments() {
    echo "> kod açıklamalarında belge adı"
    if mentions="$(doc_mentions src tools examples)" || [ -n "$mentions" ]; then
        echo "Kod açıklaması belgeye gönderme yapamaz:" >&2
        echo "$mentions" >&2
        exit 1
    fi
    echo "> kanonik belgelerde iş planı göndermesi"
    if mentions="$(grep -rnE 'PLAN|doc/plans|\(plans/|/plans/' README.md CONTRIBUTING.md SECURITY.md doc/devbook doc/userbook)"; then
        echo "Kanonik belge iş planına gönderme yapamaz:" >&2
        echo "$mentions" >&2
        exit 1
    fi
}

lint() {
    run cargo fmt --all -- --check
    run cargo clippy --workspace --exclude gallery-web --all-targets --all-features --locked -- -D warnings
    run env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --exclude gallery-web --all-features --no-deps --locked
}

code_blocks() {
    awk '/^```(rust|kotlin|swift)/ { on = 1 } on { print } /^```$/ { on = 0 }' "$1"
}

# Üç dilin kitabında aynı sayfalar ve aynı kod bulunur; çevirisi unutulan sayfa burada görünür.
book() {
    echo "> üç dilin kitabı"
    pages="$(ls doc/userbook/tr)"
    for language in en ar; do
        [ "$(ls "doc/userbook/$language")" = "$pages" ] || {
            echo "doc/userbook/$language sayfaları Türkçe kitapla aynı değil" >&2
            exit 1
        }
        for page in $pages; do
            [ "$(code_blocks "doc/userbook/$language/$page")" = "$(code_blocks "doc/userbook/tr/$page")" ] || {
                echo "doc/userbook/$language/$page örnekleri Türkçe kitapla aynı değil" >&2
                exit 1
            }
        done
    done
}

tests() {
    book
    run cargo test --workspace --exclude gallery-web --all-features --locked
}

features() {
    run cargo check -p turevia --no-default-features --locked
    run cargo check -p turevia --no-default-features --features locale --locked
    run cargo check -p turevia --no-default-features --features validation --locked
    run cargo check -p turevia --no-default-features --features messages --locked
    run cargo check -p turevia --no-default-features --features theme --locked
    run cargo check -p turevia --no-default-features --features desktop --locked

    wasm=wasm32-unknown-unknown
    [ -d "$(rustc --print sysroot)/lib/rustlib/$wasm/lib" ] || missing "Rust hedefi $wasm"
    run cargo check -p turevia --features messages,theme --target "$wasm" --locked

    for mode in csr hydrate; do
        run cargo check -p turevia-web --features "leptos/$mode" --target "$wasm" --locked
    done

    tree="$(cargo tree -p turevia --no-default-features --features messages,theme \
        -e normal --prefix none --locked)" || exit 1
    if others="$(echo "$tree" | foreign)"; then
        echo "Kural ve görünüm paketleri başka üreticinin paketini kullanamaz:" >&2
        echo "$others" >&2
        exit 1
    fi
}

# Örnek uygulamanın iki sayfasını derler ve gerçek tarayıcıda sınar.
web() {
    command -v trunk >/dev/null || missing "trunk"
    command -v node >/dev/null || missing "node"
    pages="$(pwd)/target/gallery"
    for mode in csr hydrate; do
        run cargo clippy -p gallery-web --features "$mode" --target wasm32-unknown-unknown --locked -- -D warnings
        run trunk --skip-version-check --config examples/gallery/web/Trunk.toml build --features "$mode" --dist "$pages/$mode"
    done
    run cargo build -p gallery-web --features ssr --locked
    program=target/debug/gallery-web
    [ -f "$program" ] || program="$program.exe"
    run node tools/browser/gallery.mjs "$pages" "$program"
}

# Kitaptaki her Kotlin örneğini ayrı dosyaya yazar.
kotlin_book() {
    rm -f "$1"/*.kt
    mkdir -p "$1" || exit 1
    cp tools/book/*.kt "$1" || exit 1
    awk -v folder="$1" '
        /^```kotlin$/ { count++; on = 1; next }
        /^```$/ { on = 0 }
        on { print > (folder "/Example" count ".kt") }
    ' doc/userbook/tr/*.md
}

# Örnek uygulamayı derler, parçaları bağlı telefonda veya sanal telefonda sınar.
android() {
    for tool in gradle adb; do
        command -v "$tool" >/dev/null || missing "$tool"
    done
    [ -d "${ANDROID_HOME:-}" ] || missing "ANDROID_HOME klasörü"
    [ "$(adb get-state 2>/dev/null)" = device ] || missing "bağlı bir Android telefonu veya açık bir sanal telefon"
    run cargo run -p gallery-mobile --example phone --locked -- android
    kotlin_book target/android/book
    cd examples/gallery/android || exit 1
    run gradle --console=plain --quiet --project-cache-dir ../../../target/android/cache \
        -Pturevia.book=../../../target/android/book assembleDebug :turevia:connectedDebugAndroidTest
    cd ../../..
}

# Örnek uygulamayı sanal iPhone'da derler ve sınar. Yalnız Mac'te çalışır.
ios() {
    for tool in xcodebuild xcrun; do
        command -v "$tool" >/dev/null || missing "$tool (Mac ve Xcode)"
    done
    phone=$(xcrun simctl list devices available | sed -n 's/^ *iPhone.*(\([0-9A-F-]\{36\}\)).*/\1/p' | head -n 1)
    [ -n "$phone" ] || missing "sanal iPhone"
    run cargo run -p gallery-mobile --example phone --locked -- ios
    run xcodebuild test -quiet -project examples/gallery/ios/Gallery.xcodeproj -scheme Gallery \
        -destination "id=$phone" -derivedDataPath target/ios
}

licenses() {
    for crate in src/turevia*/; do
        for file in LICENSE-MIT LICENSE-APACHE; do
            run cmp "$file" "$crate$file"
        done
    done
    for font in src/turevia-fonts/fonts/*-Regular.ttf; do
        [ -s "${font%-Regular.ttf}-LICENSE.txt" ] || {
            echo "$font lisans metni yok" >&2
            exit 1
        }
    done
}

command -v cargo >/dev/null || missing "cargo"
case "${1:-all}" in
    comments) comments ;;
    lint) lint ;;
    test) tests ;;
    features) features ;;
    licenses) licenses ;;
    web) web ;;
    android) android ;;
    ios) ios ;;
    all)
        licenses
        comments
        lint
        tests
        features
        web
        ;;
    *)
        echo "Kullanım: sh tools/check.sh [comments|lint|test|features|licenses|web|android|ios]" >&2
        exit 2
        ;;
esac
