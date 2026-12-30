// Kitaptaki uygulamanın üretilen dosyaları yerine geçer; yalnız Kotlin örneklerini derlemek içindir.
// Stands in for the generated files of the app in the book; it is only for compiling the Kotlin
// examples.
package com.example.shop

import io.github.atifdag.turevia.Language
import io.github.atifdag.turevia.PhoneBoard
import io.github.atifdag.turevia.PhoneChart
import io.github.atifdag.turevia.PhoneChats
import io.github.atifdag.turevia.PhoneForm
import io.github.atifdag.turevia.PhoneSheet
import io.github.atifdag.turevia.PhoneTable
import io.github.atifdag.turevia.PhoneTree
import io.github.atifdag.turevia.chooseLanguage
import io.github.atifdag.turevia.gallery.customerTable
import io.github.atifdag.turevia.gallery.deleteCustomer
import io.github.atifdag.turevia.gallery.documentTree
import io.github.atifdag.turevia.gallery.fillDocuments
import io.github.atifdag.turevia.gallery.keepPrices
import io.github.atifdag.turevia.gallery.officeChats
import io.github.atifdag.turevia.gallery.priceSheet
import io.github.atifdag.turevia.gallery.sampleCharts
import io.github.atifdag.turevia.gallery.sampleForm
import io.github.atifdag.turevia.gallery.sendMessage
import io.github.atifdag.turevia.gallery.taskBoard

class ShopTexts(texts: Map<String, String>) {
    val basket: String = texts.getValue("basket")
    val price: String = texts.getValue("price")
    val taxIncluded: String = texts.getValue("tax_included")
    val items: String = texts.getValue("items")
    val email: String = texts.getValue("email")
    val birthday: String = texts.getValue("birthday")
    val city: String = texts.getValue("city")
    val ankara: String = texts.getValue("ankara")
    val izmir: String = texts.getValue("izmir")
    val lastYear: String = texts.getValue("last_year")
    val title: String = texts.getValue("title")
}

fun shopTexts(language: Language): Map<String, String> =
    mapOf("basket" to language.id, "items" to language.id)

fun salesChart(language: Language): PhoneChart = sampleCharts(language).first().chart

fun joinForm(language: Language): PhoneForm = sampleForm(language)

fun basketTable(language: Language): PhoneTable = customerTable(language)

fun deleteItem(table: PhoneTable, id: String) = deleteCustomer(table, id)

fun fileTree(language: Language): PhoneTree = documentTree(language)

fun fillFolder(tree: PhoneTree, id: String, files: List<String>) =
    fillDocuments(tree, chooseLanguage(id), files.isNotEmpty())

fun stockSheet(language: Language): PhoneSheet = priceSheet(language)

fun keepStock(sheet: PhoneSheet) = keepPrices(sheet)

fun jobBoard(language: Language): PhoneBoard = taskBoard(language)

fun teamChats(language: Language): PhoneChats = officeChats(language)

fun addMessage(chats: PhoneChats, chat: String, id: String, text: String) {
    require(id.isNotEmpty())
    sendMessage(chats, chat, text)
}

// Uygulamanın kendi yazacağı işlevler.
// The functions the app writes itself.
fun saveLanguage(id: String) = require(id.isNotEmpty())

fun saveJob(card: String, place: String) = require(card.isNotEmpty() && place.isNotEmpty())
