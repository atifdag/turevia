// swift-tools-version: 5.9
import PackageDescription

// Hazırlık programı bu paketi uygulamanın çıktı klasörüne kopyalar ve üretilen kodu, yazı
// tiplerini, simgeleri ve Rust kitaplığını (Core.xcframework) yanına koyar.
// The preparation program copies this package into the app's output folder and puts the generated
// code, the fonts, the icons and the Rust library (Core.xcframework) next to it.
let package = Package(
    name: "Turevia",
    platforms: [.iOS(.v17)],
    products: [.library(name: "Turevia", targets: ["Turevia"])],
    targets: [
        .target(
            name: "Turevia",
            dependencies: ["Core"],
            resources: [.copy("Resources/fonts"), .copy("Resources/scenes"), .process("Resources/Icons.xcassets")]
        ),
        .binaryTarget(name: "Core", path: "Core.xcframework"),
    ]
)
