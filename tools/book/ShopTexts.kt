// Kitaptaki uygulamanın üretilen dosyaları yerine geçer; yalnız Kotlin örneklerini derlemek içindir.
// Stands in for the generated files of the app in the book; it is only for compiling the Kotlin
// examples.
package com.example.shop

import io.github.atifdag.turevia.Language
import io.github.atifdag.turevia.PhoneChart
import io.github.atifdag.turevia.PhoneForm
import io.github.atifdag.turevia.gallery.sampleCharts
import io.github.atifdag.turevia.gallery.sampleForm

class ShopTexts(texts: Map<String, String>) {
    val basket: String = texts.getValue("basket")
    val price: String = texts.getValue("price")
    val tax: String = texts.getValue("tax")
    val items: String = texts.getValue("items")
    val email: String = texts.getValue("email")
    val birthday: String = texts.getValue("birthday")
    val city: String = texts.getValue("city")
    val ankara: String = texts.getValue("ankara")
    val izmir: String = texts.getValue("izmir")
    val lastYear: String = texts.getValue("last_year")
}

fun shopTexts(language: Language): Map<String, String> =
    mapOf("basket" to language.id, "items" to language.id)

fun salesChart(language: Language): PhoneChart = sampleCharts(language).first().chart

fun joinForm(language: Language): PhoneForm = sampleForm(language)
