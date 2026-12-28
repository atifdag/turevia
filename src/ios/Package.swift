// swift-tools-version: 5.9
import PackageDescription

// Hazırlık programı bu paketi uygulamanın çıktı klasörüne kopyalar ve üretilen kodu, yazı
// tiplerini, simgeleri ve Rust kitaplığını (Core.xcframework) yanına koyar.
let package = Package(
    name: "Turevia",
    platforms: [.iOS(.v17)],
    products: [.library(name: "Turevia", targets: ["Turevia"])],
    targets: [
        .target(
            name: "Turevia",
            dependencies: ["Core"],
            resources: [.copy("Resources/fonts"), .process("Resources/Icons.xcassets")]
        ),
        .binaryTarget(name: "Core", path: "Core.xcframework"),
    ]
)
