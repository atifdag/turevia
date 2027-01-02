package io.github.atifdag.turevia

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import io.github.atifdag.turevia.gallery.OrgRules
import io.github.atifdag.turevia.gallery.changeHistory
import io.github.atifdag.turevia.gallery.sampleToday
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

/**
 * Değişiklik izinin ve ayar ekranının dokunmayla davranışı.
 * How the record of changes and the settings screen behave with touch.
 */
class RulesTest {
    @get:Rule
    val screen = createComposeRule()

    private fun count(text: String) = screen.onAllNodesWithText(text).fetchSemanticsNodes().size

    /**
     * Neyi: izin sunucudan bölüm bölüm gelmesi ve seçilen işe göre daralması. Niçin: soru arka planda gider;
     * ekran yanıtı duymazsa akış boş kalır. Nasıl: eskiler düğmeyle istenir, sonra yalnız silinenler seçilir.
     * What: the record of changes comes from the server part by part and is narrowed to the chosen action.
     * Why: the query goes in the background; if the screen does not hear the answer the timeline stays empty.
     * How: the older ones are asked for with the button and then only the deleted ones are chosen.
     */
    @Test
    fun theHistoryGrowsAndIsNarrowed() {
        lateinit var table: TureviaTable
        screen.setContent {
            Turevia(language = chooseLanguage("tr")) {
                table = rememberTureviaTable(::changeHistory)
                Column(Modifier.verticalScroll(rememberScrollState())) {
                    TureviaHistory(table, today = sampleToday())
                }
            }
        }
        val rows = { table.core.days(sampleToday()).sumOf { it.records.size } }
        screen.waitUntil(5_000) { count("Bugün") == 1 }
        screen.onAllNodesWithText("Ara").assertCountEquals(0)
        screen.onNodeWithText("Daha fazla göster").performScrollTo().performClick()
        screen.waitUntil(5_000) { rows() == 50 }
        screen.onNodeWithText("Filtre ekle").performScrollTo().performClick()
        screen.onAllNodesWithText("İşlem").onLast().performClick()
        screen.onAllNodesWithText("Silme").onLast().performClick()
        screen.waitUntil(5_000) { rows() == 25 && count("Filtre ekle") == 1 }
        val titles = table.core.days(sampleToday()).flatMap { it.records }.map { it.title }.toSet()
        assertEquals(setOf("Müşteriler bölümünde kaydı sildi"), titles)
    }

    /**
     * Neyi: değerin nereden geldiğinin yazması ve bırakılınca varsayılana dönmesi. Niçin: yönetici neyin
     * kendi değeri olduğunu göremezse yanlış ayarı değiştirir. Nasıl: vade değiştirilip kaydedilir, düğmeyle
     * geri bırakılır ve kutudaki değer okunur.
     * What: the screen tells where the value comes from and goes back to the default when it is let go of.
     * Why: an administrator who cannot see which values are their own changes the wrong setting. How: the due
     * days are changed and saved, let go of with the button and the value in the box is read.
     */
    @Test
    fun aValueTellsItsSourceAndIsLetGo() {
        val rules = OrgRules()
        val form = TureviaForm(rules.form(chooseLanguage("tr")))
        screen.setContent {
            Turevia(language = chooseLanguage("tr")) {
                var version by remember { mutableIntStateOf(0) }
                val language = Turevia.language
                val parts = remember(version) { rules.parts(language) }
                Column(Modifier.verticalScroll(rememberScrollState())) {
                    TureviaSettings(form, parts, onBack = { name ->
                        form.change { rules.back(this, name) }
                        version++
                    }) {
                        form.change { rules.save(this) }
                        form.finish(true)
                        version++
                    }
                }
            }
        }
        assertTrue(count("Kurumlar için sınır") == 0)
        screen.onAllNodes(hasSetTextAction()).onFirst().performTextReplacement("45")
        screen.onNodeWithText("Kaydet").performScrollTo().performClick()
        screen.waitUntil(5_000) { count("Sistemin değeri") == 1 }
        screen.onNodeWithText("Varsayılana dön").performScrollTo().performClick()
        screen.waitUntil(5_000) { count("Sistemin değeri") == 0 }
        screen.runOnIdle { assertEquals("30", form.read { field("invoice.due_days") }.text) }
    }
}
