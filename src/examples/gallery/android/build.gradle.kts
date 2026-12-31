// Örnek uygulamanın Android sürümü.
// The Android version of the example app.
buildscript {
    // Android eklentisinin içindeki Kotlin, Compose derleyicisiyle aynı sürümde olmalıdır.
    // The Kotlin inside the Android plugin must be the same version as the Compose compiler.
    dependencies { classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.4.21") }
}
plugins {
    id("com.android.application") version "9.4.1"
    id("com.android.library") version "9.4.1" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.4.21"
}

// Derleme çıktıları Rust'ınkilerle aynı klasörde durur.
// Build output sits in the same folder as Rust's.
allprojects {
    layout.buildDirectory.set(rootDir.resolve("../../../target/android/${project.name}"))
}

android {
    namespace = "io.github.atifdag.turevia.gallery"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }
    buildToolsVersion = "37.0.0"
    defaultConfig {
        applicationId = "io.github.atifdag.turevia.gallery"
        minSdk = 30
        targetSdk = 36
        versionCode = 2
        versionName = "0.1.0"
    }
    buildTypes.getByName("release") {
        isMinifyEnabled = true
        isShrinkResources = true
        proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
        // Mağazaya gitmez; yalnız küçültülmüş sürümü denemek içindir.
        // Not for the store; it only serves to try the shrunk build.
        signingConfig = signingConfigs.getByName("debug")
    }
    buildFeatures { compose = true }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    packaging { jniLibs.keepDebugSymbols += "**/*.so" }
}

// Kitaptaki Kotlin örnekleri de bu uygulamayla derlenir.
// The Kotlin examples in the book are compiled with this app too.
providers.gradleProperty("turevia.book").orNull?.let { book ->
    androidComponents.onVariants {
        it.sources.kotlin?.addStaticSourceDirectory(rootDir.resolve(book).path)
    }
}

dependencies {
    implementation(project(":turevia"))
    implementation("androidx.activity:activity-compose:1.13.0")
}
