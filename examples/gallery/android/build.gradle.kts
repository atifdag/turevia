// Örnek uygulamanın Android sürümü.
buildscript {
    // Android eklentisinin içindeki Kotlin, Compose derleyicisiyle aynı sürümde olmalıdır.
    dependencies { classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.4.21") }
}
plugins {
    id("com.android.application") version "9.4.1"
    id("com.android.library") version "9.4.1" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.4.21"
}

// Derleme çıktıları Rust'ınkilerle aynı klasörde durur.
allprojects {
    layout.buildDirectory.set(rootDir.resolve("../../../target/android/${project.name}"))
}

android {
    namespace = "io.github.atifdag.turevia.gallery"
    compileSdk = 37
    defaultConfig {
        applicationId = "io.github.atifdag.turevia.gallery"
        minSdk = 30
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
    }
    buildTypes.getByName("release") {
        isMinifyEnabled = true
        isShrinkResources = true
        proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
        // Mağazaya gitmez; yalnız küçültülmüş sürümü denemek içindir.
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
providers.gradleProperty("turevia.book").orNull?.let { book ->
    androidComponents.onVariants {
        it.sources.kotlin?.addStaticSourceDirectory(rootDir.resolve(book).path)
    }
}

dependencies {
    implementation(project(":turevia"))
    implementation("androidx.activity:activity-compose:1.13.0")
}
