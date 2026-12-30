package io.github.atifdag.turevia

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.width
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.unit.dp
import io.github.atifdag.turevia.gallery.documentTree
import io.github.atifdag.turevia.gallery.fillDocuments
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

/**
 * Ağacın ve konum yolunun davranışı.
 * How the tree and the path bar behave.
 */
class TreeTest {
    @get:Rule
    val screen = createComposeRule()

    private val turkish = chooseLanguage("tr")
    private lateinit var tree: TureviaTree
    private val asked = mutableListOf<String>()

    private fun show(width: Int) = screen.setContent {
        Turevia(language = turkish) {
            tree = rememberTureviaTree(::documentTree)
            Column(Modifier.width(width.dp)) {
                TureviaPath(tree)
                TureviaTreeView("Belgeler", tree) { asked += it }
            }
        }
    }

    /**
     * Neyi: dalın ekran okuyucunun aç işiyle açılması ve içeriğinin istenmesi. Niçin: ok ayrıca
     * okunmadığı için dal yalnız bu işle açılır; çalışmazsa içindekilere ulaşılamaz. Nasıl: içeriği
     * sonra gelen dal açılır, içerik verilir ve satırları aranır.
     * What: a branch is opened with the expand action of the screen reader and its content is asked
     * for. Why: the arrow is not read apart, so the branch is opened only with this action; if it did
     * not work its content could not be reached. How: a branch whose content comes later is opened,
     * the content is given and its rows are looked for.
     */
    @Test
    fun theScreenReaderOpensABranch() {
        show(360)
        val backups = screen.onNodeWithText("Yedekler")
        backups.performSemanticsAction(SemanticsActions.Expand)
        screen.runOnIdle {
            assertEquals(listOf("backups"), asked)
            assertTrue(tree.lines.single { it.id == "backups" }.waiting)
            tree.change { fillDocuments(this, turkish, true) }
        }
        backups.performSemanticsAction(SemanticsActions.Collapse)
        backups.performSemanticsAction(SemanticsActions.Expand)
        screen.runOnIdle {
            assertEquals(1, asked.size)
            assertEquals(2, tree.lines.last().level)
        }
    }

    /**
     * Neyi: dar ekranda ara adımların menüden seçilmesi. Niçin: uzun yol telefona sığmaz; menü
     * çalışmazsa kullanıcı üst klasöre dönemez. Nasıl: dar yerde menü açılır, ara adıma basılır ve
     * ağaçta seçildiğine bakılır.
     * What: a step in the middle is chosen from the menu on a narrow screen. Why: a long path does not
     * fit on a phone; if the menu did not work the user could not go back to a folder above. How: the
     * menu is opened in a narrow room, a step in it is pressed and it must be chosen in the tree.
     */
    @Test
    fun theMiddleStepsAreInAMenu() {
        show(240)
        screen.onNodeWithContentDescription("Ara adımlar").performClick()
        val inMenu = tree.path(1.0).first { it.hidden }
        val rows = screen.onAllNodes(hasText(inMenu.label) and hasClickAction())
        rows[rows.fetchSemanticsNodes().lastIndex].performClick()
        screen.waitUntil(5_000) { tree.lines.single { it.chosen }.id == inMenu.id }
        screen.onNode(hasText(inMenu.label) and hasClickAction()).assertIsSelected()
    }
}
