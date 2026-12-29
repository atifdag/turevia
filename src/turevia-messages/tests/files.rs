//! Hazır çeviri dosyaları, onları açacak çeviri araçları için geçerli Fluent olmalıdır.
//! The ready translation files must be valid Fluent for the translation tools that will open them.

#[test]
fn every_file_is_valid_fluent() {
    let mut count = 0;
    for kind in ["calendar", "messages", "words"] {
        let folder = format!("{}/texts/{kind}", env!("CARGO_MANIFEST_DIR"));
        for file in std::fs::read_dir(folder).expect("çeviri klasörü") {
            let path = file.expect("dosya").path();
            let text = std::fs::read_to_string(&path).expect("UTF-8");
            if let Err((_, errors)) = fluent_syntax::parser::parse(text.as_str()) {
                panic!("{}: {errors:?}", path.display());
            }
            count += 1;
        }
    }
    assert_eq!(count, 9);
}
