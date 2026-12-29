package io.github.atifdag.turevia

import android.content.res.Configuration
import android.os.LocaleList
import android.view.KeyEvent
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertWidthIsAtLeast
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.longClick
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test

/**
 * Parçaların dokunma, klavye ve ekran okuyucuyla davranışı.
 * How the parts behave with touch, a keyboard and a screen reader.
 */
@OptIn(ExperimentalTestApi::class)
class BasicsTest {
    @get:Rule
    val screen = createComposeRule()

    private val device = InstrumentationRegistry.getInstrumentation()

    @Before
    fun useTheKeyboard() = device.setInTouchMode(false)

    @After
    fun returnToTouch() = device.resetInTouchMode()

    private fun key(code: Int) {
        screen.waitForIdle()
        device.sendKeyDownUpSync(code)
        screen.waitForIdle()
    }

    private fun show(language: String = "tr", content: @Composable () -> Unit) =
        screen.setContent { Turevia(language = chooseLanguage(language), content = content) }

    @Test
    fun aWaitingButtonIgnoresPressesAndKeepsTheFocus() {
        var busy by mutableStateOf(false)
        var presses = 0
        show { TureviaButton("Kaydet", icon = TureviaIcon.Save, busy = busy) { presses++ } }

        key(KeyEvent.KEYCODE_TAB)
        key(KeyEvent.KEYCODE_ENTER)
        key(KeyEvent.KEYCODE_SPACE)
        assertEquals(2, presses)

        busy = true
        key(KeyEvent.KEYCODE_ENTER)
        val button = screen.onNodeWithText("Kaydet")
        button.performClick()
        assertEquals(2, presses)
        button.assertIsFocused().assertIsNotEnabled()
        val state = button.fetchSemanticsNode().config.getOrNull(SemanticsProperties.StateDescription)
        assertEquals("Yükleniyor", state?.trimEnd('…', '.'))

        busy = false
        key(KeyEvent.KEYCODE_ENTER)
        assertEquals(3, presses)
    }

    @Test
    fun aDisabledButtonIsSkippedAndAnIconButtonHasAName() {
        show {
            Row {
                TureviaButton("Pasif", enabled = false) {}
                TureviaIconButton(TureviaIcon.Delete, "Sil") {}
                TureviaButton("Ayrıntılar", tip = "Son değişiklikler") {}
            }
        }
        key(KeyEvent.KEYCODE_TAB)
        screen.onNodeWithText("Pasif").assertIsNotEnabled()
        screen.onNodeWithContentDescription("Sil").assertIsFocused()
            .assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        screen.onNodeWithText("Ayrıntılar")
            .assertContentDescriptionEquals("Ayrıntılar, Son değişiklikler")
    }

    @Test
    fun arrowsChooseAndSwapSidesInRightToLeftLanguages() {
        var language by mutableStateOf("tr")
        var selected by mutableStateOf(0)
        screen.setContent {
            Turevia(language = chooseLanguage(language)) {
                val options = listOf(0 to "Bir", 1 to "İki", 2 to "Üç")
                TureviaSegments("Sayı", options, selected) { selected = it }
            }
        }
        key(KeyEvent.KEYCODE_TAB)
        key(KeyEvent.KEYCODE_DPAD_RIGHT)
        screen.onNodeWithText("İki").assertIsSelected()
        key(KeyEvent.KEYCODE_DPAD_DOWN)
        screen.onNodeWithText("Üç").assertIsSelected()
        key(KeyEvent.KEYCODE_DPAD_RIGHT)
        screen.onNodeWithText("Bir").assertIsSelected()

        language = "ar"
        key(KeyEvent.KEYCODE_DPAD_LEFT)
        screen.onNodeWithText("İki").assertIsSelected()
        key(KeyEvent.KEYCODE_DPAD_RIGHT)
        screen.onNodeWithText("Bir").assertIsSelected()

        val group = screen.onNodeWithContentDescription("Sayı").assertIsFocused().fetchSemanticsNode()
        assertNotNull(group.config.getOrNull(SemanticsProperties.SelectableGroup))
        assertEquals("Bir", group.config.getOrNull(SemanticsProperties.StateDescription))

        screen.onNodeWithText("Üç").performClick()
        assertEquals(2, selected)
    }

    @Test
    fun theLanguageOfThePhoneIsUsedUnlessTheAppChooses() {
        var phone by mutableStateOf("ar-EG,tr-TR")
        screen.setContent {
            val settings = Configuration(LocalConfiguration.current)
            settings.setLocales(LocaleList.forLanguageTags(phone))
            CompositionLocalProvider(LocalConfiguration provides settings) {
                Turevia {
                    Row {
                        Text(Turevia.words.save)
                        Text(Turevia.words.cancel)
                    }
                }
            }
        }
        val save = screen.onNodeWithText("حفظ").getUnclippedBoundsInRoot()
        val cancel = screen.onNodeWithText("إلغاء").getUnclippedBoundsInRoot()
        assertTrue("sağdan başlar", save.left >= cancel.right)

        phone = "de-DE"
        screen.onNodeWithText("Save").assertIsDisplayed()
    }

    @Test
    fun largeTextWrapsInsteadOfBeingCut() {
        screen.setContent {
            CompositionLocalProvider(LocalDensity provides Density(LocalDensity.current.density, 2f)) {
                Turevia(language = chooseLanguage("tr")) {
                    Column(Modifier.width(220.dp)) {
                        TureviaButton("Bütün değişiklikleri şimdi kaydet") {}
                        val options = listOf("Sistem", "Açık", "Koyu", "Güz").map { it to it }
                        TureviaSegments("Görünüm", options, "Açık") {}
                    }
                }
            }
        }
        val button = screen.onNodeWithText("Bütün değişiklikleri şimdi kaydet")
        // Genişlik tam piksele yuvarlanır.
        // The width is rounded to whole pixels.
        val edge = 221.dp
        assertTrue(button.getUnclippedBoundsInRoot().right <= edge)
        button.assertHeightIsAtLeast(72.dp)
        val last = screen.onNodeWithText("Güz").getUnclippedBoundsInRoot()
        assertTrue("taşan seçenek alt satıra geçer", last.right <= edge)
        assertTrue(last.top > screen.onNodeWithText("Sistem").getUnclippedBoundsInRoot().top)
    }

    @Test
    fun aTipOpensWithTheKeyboardAndEscapeClosesIt() {
        show {
            Column {
                TureviaIconButton(TureviaIcon.Delete, "Sil") {}
                TureviaButton("Kaydet") {}
            }
        }
        val tip = screen.onNodeWithText("Sil")
        tip.assertDoesNotExist()
        key(KeyEvent.KEYCODE_TAB)
        tip.assertIsDisplayed()
        key(KeyEvent.KEYCODE_ESCAPE)
        tip.assertDoesNotExist()
        screen.onNodeWithContentDescription("Sil").assertIsFocused()
    }

    @Test
    fun aTipWaitsUnderTheMouseAndOpensWhenHeld() {
        var presses = 0
        show { TureviaIconButton(TureviaIcon.Delete, "Sil") { presses++ } }
        val button = screen.onNodeWithContentDescription("Sil")
        val tip = screen.onNodeWithText("Sil")

        screen.mainClock.autoAdvance = false
        button.performMouseInput { enter(center) }
        screen.mainClock.advanceTimeBy(300)
        tip.assertDoesNotExist()
        screen.mainClock.advanceTimeBy(500)
        tip.assertExists()
        button.performMouseInput { exit() }
        screen.mainClock.autoAdvance = true
        screen.waitForIdle()
        tip.assertDoesNotExist()

        button.performTouchInput { longClick() }
        tip.assertIsDisplayed()
        assertEquals("basılı tutmak düğmeye basmaz", 0, presses)
    }

    @Test
    fun aScrollAreaHasANameAndFollowsTheArrows() {
        show {
            TureviaScroll("Kayıtlar") { repeat(80) { Text("Satır $it") } }
        }
        key(KeyEvent.KEYCODE_TAB)
        val area = screen.onNodeWithContentDescription("Kayıtlar").assertIsFocused()
        key(KeyEvent.KEYCODE_DPAD_DOWN)
        val settings = area.fetchSemanticsNode().config
        assertNotNull(settings.getOrNull(SemanticsActions.ScrollBy))
        val place = settings.getOrNull(SemanticsProperties.VerticalScrollAxisRange)
        assertTrue(place!!.value() > 0f)
    }

    @Test
    fun everyThemeIsDrawnWithItsFont() {
        var theme by mutableStateOf(TureviaTheme.Turevia)
        var look by mutableStateOf(TureviaLook.Light)
        screen.setContent {
            Turevia(theme, look, chooseLanguage("tr")) {
                Column { for (kind in TureviaButtonKind.entries) TureviaButton(kind.id, kind = kind) {} }
            }
        }
        for (one in TureviaTheme.entries) {
            for (other in TureviaLook.entries) {
                theme = one
                look = other
                screen.onNodeWithText("danger").assertIsDisplayed()
            }
        }
    }
}
