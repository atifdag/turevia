package io.github.atifdag.turevia

import android.app.Activity
import android.content.Intent
import android.net.Uri
import androidx.activity.compose.LocalActivityResultRegistryOwner
import androidx.activity.result.ActivityResultRegistry
import androidx.activity.result.ActivityResultRegistryOwner
import androidx.activity.result.contract.ActivityResultContract
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.core.app.ActivityOptionsCompat
import androidx.test.platform.app.InstrumentationRegistry
import io.github.atifdag.turevia.gallery.priceSheet
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

/**
 * Hesap tablosunun hücre hücre düzenlenmesi ve dışa aktarma.
 * Editing the sheet cell by cell, and exporting.
 */
class SheetTest {
    @get:Rule
    val screen = createComposeRule()

    private lateinit var sheet: TureviaSheet
    private var saves = 0
    private val target = File(InstrumentationRegistry.getInstrumentation().targetContext.cacheDir, "prices.xlsx")

    /**
     * Telefonun dosya penceresi yerine kullanıcının seçtiği yeri döndürür.
     * Returns the place the user chose, instead of the file window of the phone.
     */
    private val window = object : ActivityResultRegistryOwner {
        override val activityResultRegistry = object : ActivityResultRegistry() {
            override fun <I, O> onLaunch(code: Int, contract: ActivityResultContract<I, O>, input: I, options: ActivityOptionsCompat?) {
                dispatchResult(code, Activity.RESULT_OK, Intent().setData(Uri.fromFile(target)))
            }
        }
    }

    private fun show() = screen.setContent {
        CompositionLocalProvider(LocalActivityResultRegistryOwner provides window) {
            Turevia(language = chooseLanguage("tr")) {
                sheet = rememberTureviaSheet(::priceSheet)
                Column(Modifier.verticalScroll(rememberScrollState())) {
                    TureviaSheetView("Fiyatlar", sheet, tools = { TureviaExport { sheet.core.report("Fiyatlar") } }) { saves++ }
                }
            }
        }
    }

    private fun closed() = screen.waitUntil(5_000) { screen.onAllNodes(isDialog()).fetchSemanticsNodes().isEmpty() }

    /**
     * Neyi: bir tutarın düzenlenmesi, önceki değerinin yazması ve kaydın yalnız doğruyken çalışması.
     * Niçin: kullanıcı neyi değiştirdiğini görmeden kaydederse yanlış fiyatı fark etmez. Nasıl:
     * tutara basılır, yeni tutar yazılır, kaydete basılır.
     * What: an amount is edited, its value before is written and saving runs only when all is right.
     * Why: if the user saved without seeing what they changed, a wrong price would go unnoticed. How:
     * the amount is pressed, a new one is typed and save is pressed.
     */
    @Test
    fun anAmountIsEditedAndSaved() {
        show()
        screen.onNodeWithText("₺42,50").performScrollTo().performClick()
        screen.onNode(hasSetTextAction()).performTextReplacement("50")
        screen.onNodeWithText("Tamam").performClick()
        closed()
        screen.onNodeWithText("Önceki değer: ₺42,50", substring = true).assertExists()
        screen.onNodeWithText("Kaydet").performScrollTo().performClick()
        screen.runOnIdle {
            assertEquals("₺50,00", sheet.state.records.first().cells[1].text)
            assertEquals(1, saves)
        }
    }

    /**
     * Neyi: eksik yeni kayıt kaydedilirken eksik hücrenin kutusunun açılması. Niçin: hata yalnız
     * listede dursa kullanıcı uzun listede neresinin eksik olduğunu bulamaz. Nasıl: yeni kaydın yalnız
     * adı yazılır ve kaydete basılır.
     * What: the box of the missing cell opens when an incomplete new record is saved. Why: if the error
     * were only in the list, the user could not find what is missing in a long one. How: only the name
     * of a new record is written and save is pressed.
     */
    @Test
    fun theMissingCellOpensWhenSaving() {
        show()
        screen.onNodeWithText("Yeni kayıt").performClick()
        screen.onNode(hasSetTextAction()).performTextInput("Şekerlik")
        screen.onNodeWithText("Tamam").performClick()
        closed()
        screen.onNodeWithText("Kaydet").performScrollTo().performClick()
        val price = sheet.state.headings[1]
        screen.onNode(hasSetTextAction() and SemanticsMatcher("fiyat kutusu") { node ->
            node.config.getOrElse(SemanticsProperties.Text) { emptyList() }.any { it.text.startsWith(price) }
        }).assertExists()
        screen.runOnIdle { assertEquals(0, saves) }
    }

    /**
     * Neyi: Excel dosyasının kullanıcının seçtiği yere bütün olarak yazılması. Niçin: yarım yazılan
     * dosya açılmaz ve kullanıcı bunu ancak sonra fark eder. Nasıl: dosya penceresinin yanıtı taklit
     * edilir, yazılan dosya tablonun kendi dosyasıyla karşılaştırılır.
     * What: the Excel file is written whole to the place the user chose. Why: a file written halfway
     * does not open and the user notices it only later. How: the answer of the file window is
     * imitated and the written file is compared with the sheet's own file.
     */
    @Test
    fun theExcelFileIsWrittenWhereTheUserChose() {
        target.delete()
        show()
        screen.onNodeWithContentDescription("Dışa aktar").performClick()
        screen.onNodeWithText("Excel dosyası (.xlsx)").performClick()
        val wanted = sheet.core.report("Fiyatlar").excel
        screen.waitUntil(5_000) { target.length() == wanted.size.toLong() }
        assertTrue(target.readBytes().contentEquals(wanted))
    }
}
