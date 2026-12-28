# Rust köprüsü sınıfları ve alanları adlarıyla bulur; küçültme bu adları değiştirmez.
-keep class com.sun.jna.** { *; }
-keep class * extends com.sun.jna.** { *; }
-keepclasseswithmembers class * { native <methods>; }
# Bilgisayarların pencere kitaplığı Android'de yoktur.
-dontwarn java.awt.**
