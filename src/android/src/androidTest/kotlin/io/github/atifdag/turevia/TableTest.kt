package io.github.atifdag.turevia

import android.accessibilityservice.AccessibilityService.GLOBAL_ACTION_BACK
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.isHeading
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.test.platform.app.InstrumentationRegistry
import io.github.atifdag.turevia.gallery.customerTable
import io.github.atifdag.turevia.gallery.largeTable
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

/**
 * Listenin ve filtre çubuğunun dokunmayla davranışı.
 * How the list and the filter bar behave with touch.
 */
class TableTest {
    @get:Rule
    val screen = createComposeRule()

    private lateinit var table: TureviaTable
    private val done = mutableListOf<String>()

    private fun show(actions: List<TureviaRowAction> = emptyList()) = screen.setContent {
        Turevia(language = chooseLanguage("tr")) {
            table = rememberTureviaTable(::customerTable)
            Column(Modifier.verticalScroll(rememberScrollState())) {
                TureviaFilterBar(table)
                TureviaTableView("Müşteriler", table, actions = actions, pickable = true)
            }
        }
    }

    private fun press(label: String) = screen.onNodeWithContentDescription(label).performScrollTo().performClick()

    private fun values(column: String) =
        table.state.records.map { record -> record.values.first { it.column == column }.text }

    /**
     * Neyi: filtrenin eklenmesi, penceresinin kendiliğinden açılması ve listeyi hemen süzmesi.
     * Niçin: penceresi açılmayan filtre boş kalır ve kullanıcı neden bir şeyin değişmediğini anlamaz.
     * Nasıl: seçenek ve sınır filtresi dokunarak eklenir, kalan kayıtların değerlerine bakılır.
     * What: a filter is added, its window opens by itself and it narrows the list at once. Why: a
     * filter whose window does not open stays empty and the user does not see why nothing changed.
     * How: an option and a limit filter are added by touch and the values of the records left are
     * checked.
     */
    @Test
    fun aFilterNarrowsTheListAtOnce() {
        show()
        val headings = table.state.columns.associate { it.id to it.heading }
        screen.onNodeWithText("Filtre ekle").performClick()
        screen.onAllNodesWithText(headings.getValue("city")).onLast().performClick()
        screen.onAllNodesWithText("Konya").onLast().performClick()
        screen.runOnIdle { assertEquals(setOf("Konya"), values("city").toSet()) }
        screen.runOnIdle { table.change { removeFilter("city") } }
        screen.onNodeWithText("Filtre ekle").performClick()
        screen.onAllNodesWithText(headings.getValue("orders")).onLast().performClick()
        screen.onNode(hasSetTextAction() and SemanticsMatcher("en az") { node ->
            node.config.getOrElse(SemanticsProperties.Text) { emptyList() }.any { it.text.startsWith("En az") }
        }).performTextInput("50")
        screen.runOnIdle {
            assertEquals("${headings["orders"]}: ≥ 50", table.state.filters.single().label)
            assertTrue(values("orders").all { it.toInt() >= 50 })
        }
    }

    /**
     * Neyi: sıralamanın yönünün ekran okuyucuya söylenmesi ve gizlenen sütunun kayıtlardan çıkması.
     * Niçin: yön yalnız okla gösterilirse ekranı görmeyen kişi sırayı bilemez. Nasıl: pencerede
     * sütuna iki kez basılır, sonra başka bir sütun gizlenir.
     * What: the direction of the sorting is told to the screen reader and a hidden column leaves the
     * records. Why: if the direction were shown only by an arrow, someone who cannot see the screen
     * would not know the order. How: a column is pressed twice in the window and then another one is
     * hidden.
     */
    @Test
    fun theDirectionOfTheSortingIsTold() {
        show()
        val headings = table.state.columns.associate { it.id to it.heading }
        press("Sırala")
        val orders = screen.onAllNodesWithText(headings.getValue("orders")).onLast()
        orders.performClick()
        orders.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Artan"))
        orders.performClick()
        orders.assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Azalan"))
        screen.runOnIdle { assertEquals(values("orders").map(String::toInt).sortedDescending(), values("orders").map(String::toInt)) }
        screen.waitForIdle()
        InstrumentationRegistry.getInstrumentation().uiAutomation.performGlobalAction(GLOBAL_ACTION_BACK)
        screen.waitUntil(5_000) { screen.onAllNodes(isDialog()).fetchSemanticsNodes().isEmpty() }
        press("Sütunlar")
        screen.onAllNodesWithText(headings.getValue("city")).onLast().performClick()
        screen.runOnIdle { assertTrue(table.state.records.first().values.none { it.column == "city" }) }
    }

    /**
     * Neyi: sayfa değişince seçimin korunması ve ilk sayfada geri düğmesinin kapalı olması. Niçin:
     * seçim kaybolursa kullanıcı önceki sayfada seçtiklerini fark etmeden işe katmaz. Nasıl: sayfa
     * seçilir, sonraki sayfaya geçilir ve sayı okunur.
     * What: the selection is kept when the page changes, and the back button is off on the first
     * page. Why: if the selection were lost, the user would leave out the ones chosen on the page
     * before without noticing. How: the page is chosen, the next page is opened and the count is
     * read.
     */
    @Test
    fun theSelectionIsKeptOnTheNextPage() {
        show()
        press("Tümünü seç")
        val first = table.state.records.map { it.id }
        screen.onNodeWithContentDescription("Önceki sayfa").assertIsNotEnabled()
        press("Sonraki sayfa")
        screen.runOnIdle {
            assertEquals(1, table.state.page)
            assertEquals(first.toSet(), table.core.picked().toSet())
            assertEquals(false, table.state.pagePicked)
        }
    }

    /**
     * Neyi: ikiden çok işin tek düğmenin penceresinde durması ve doğru kayda uygulanması. Niçin:
     * yan yana dizilen düğmeler telefonda ada yer bırakmaz. Nasıl: ikinci kaydın penceresi açılır ve
     * son işe basılır.
     * What: more than two actions are in the window of one button and are done on the right record.
     * Why: buttons side by side leave no room for the name on a phone. How: the window of the second
     * record is opened and the last action is pressed.
     */
    @Test
    fun manyActionsAreInOneWindow() {
        show(listOf("Aç", "Kopyala", "Arşivle").map { label -> TureviaRowAction(label, TureviaIcon.File) { done += "$label $it" } })
        val second = table.state.records[1]
        press("${second.title} seçenekleri")
        screen.onAllNodesWithText("Arşivle").onFirst().performClick()
        screen.runOnIdle { assertEquals(listOf("Arşivle ${second.id}"), done) }
    }

    /**
     * Neyi: tablonun adının yalnız düğme sırasında durması. Niçin: ad tablonun tamamında olunca
     * TalkBack ekrandan uzun bir alanda durur ve tabloya başlıktan geçilemez. Nasıl: adın bir başlık
     * olduğuna ve yüksekliğinin iki dokunma boyunu geçmediğine bakılır.
     * What: the name of the table stands only on the row of buttons. Why: if the name
     * were on the whole table, TalkBack would stop on an area taller than the screen and the table
     * could not be reached by its heading. How: the name is seen to be a heading and not taller than
     * two touch sizes.
     */
    @Test
    fun theNameOfTheTableDoesNotCoverItsRecords() {
        show()
        val name = screen.onNodeWithContentDescription("Müşteriler")
        name.assert(isHeading())
        val height = name.fetchSemanticsNode().size.height
        assertTrue(height in 1..with(screen.density) { (TureviaSize.touch * 2).roundToPx() })
    }

    /**
     * Neyi: kayıtlarını sunucudan isteyen listenin beklemesi, dolması, sonraki sayfayı açması ve
     * aranması. Niçin: soru arka planda gider; ekran yanıtı duymazsa liste sonsuza dek bekler.
     * Nasıl: örnek uygulamanın büyük listesi açılır, sayfa çevrilir ve arama yazılır.
     * What: a list that asks a server for its records waits, fills, opens the next page and is
     * searched. Why: the query goes in the background; if the screen does not hear the answer the list
     * waits forever. How: the large list of the example app is opened, the page is turned and a search
     * is typed.
     */
    @Test
    fun theListAsksTheServerForEachPage() {
        screen.setContent {
            Turevia(language = chooseLanguage("tr")) {
                table = rememberTureviaTable(::largeTable)
                Column(Modifier.verticalScroll(rememberScrollState())) {
                    TureviaFilterBar(table)
                    TureviaTableView("Büyük liste", table)
                }
            }
        }
        fun waitFor(text: String) =
            screen.waitUntil(5_000) { screen.onAllNodesWithText(text).fetchSemanticsNodes().isNotEmpty() }
        waitFor("1-10 / 10.000+")
        screen.onNodeWithContentDescription("Son sayfa").performScrollTo().assertIsNotEnabled()
        press("Sonraki sayfa")
        waitFor("11-20 / 10.000+")
        screen.onAllNodes(hasSetTextAction()).onFirst().performScrollTo().performTextInput("yalman 125")
        waitFor("1-4 / 4")
        screen.runOnIdle { assertTrue(table.state.records.all { "Yalman 125" in it.title }) }
    }
}
