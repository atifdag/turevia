// Kitaptaki uygulamanın üretilen dosyaları yerine geçer; yalnız Kotlin örneklerini derlemek içindir.
package com.example.shop

import io.github.atifdag.turevia.Language

class ShopTexts(texts: Map<String, String>) {
    val basket: String = texts.getValue("basket")
    val items: String = texts.getValue("items")
}

fun shopTexts(language: Language): Map<String, String> =
    mapOf("basket" to language.id, "items" to language.id)
