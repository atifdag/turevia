// Android ekran parçaları. Uygulama bu klasörü kendi Gradle projesine ekler; Kotlin köprüsünü,
// temaları ve Rust kitaplığını uygulamanın hazırlık programı üretir.
// Android screen parts. The app adds this folder to its own Gradle project; the app's preparation
// program generates the Kotlin bridge, the themes and the Rust library.
plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.compose")
}

// Üretilen dosyaların klasörü, uygulamanın Gradle klasöründen başlar.
// The folder of the generated files, starting from the app's Gradle folder.
val generated = rootProject.file(providers.gradleProperty("turevia.generated").get())
require(generated.resolve("kotlin").isDirectory) {
    "Önce uygulamanın Rust bölümü hazırlanmalıdır; $generated klasörü yok."
}

android {
    namespace = "io.github.atifdag.turevia"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }
    buildToolsVersion = "37.0.0"
    defaultConfig {
        minSdk = 30
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        consumerProguardFiles("consumer-rules.pro")
    }
    buildFeatures { compose = true }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    // Kitaplığı Cargo küçültür; yeniden küçültmek NDK ister.
    // Cargo shrinks the library; shrinking it again needs the NDK.
    packaging { jniLibs.keepDebugSymbols += "**/*.so" }
}

androidComponents.onVariants { variant ->
    variant.sources.kotlin?.addStaticSourceDirectory(generated.resolve("kotlin").path)
    variant.sources.assets?.addStaticSourceDirectory(generated.resolve("assets").path)
    variant.sources.jniLibs?.addStaticSourceDirectory(generated.resolve("jniLibs").path)
}

dependencies {
    api("androidx.compose.material3:material3:1.5.0")
    implementation("androidx.activity:activity-compose:1.13.0")
    // Üretilen Kotlin kodu Rust kitaplığını bununla çağırır.
    // The generated Kotlin code calls the Rust library through this.
    implementation("net.java.dev.jna:jna:5.19.1@aar")

    androidTestImplementation("androidx.compose.ui:ui-test-junit4:1.12.0")
    // Compose'un getirdiği eski sürüm Android 17'de çalışmaz.
    // The old version that Compose brings does not run on Android 17.
    androidTestImplementation("androidx.test.espresso:espresso-core:3.7.0")
    debugImplementation("androidx.compose.ui:ui-test-manifest:1.12.0")
}
