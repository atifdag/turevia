# Rust köprüsü sınıfları ve alanları adlarıyla bulur; küçültme bu adları değiştirmez.
# The Rust bridge finds classes and fields by name; shrinking must not change those names.
-keep class com.sun.jna.** { *; }
-keep class * extends com.sun.jna.** { *; }
-keepclasseswithmembers class * { native <methods>; }
# Bilgisayarların pencere kitaplığı Android'de yoktur.
# The computers' window library does not exist on Android.
-dontwarn java.awt.**
