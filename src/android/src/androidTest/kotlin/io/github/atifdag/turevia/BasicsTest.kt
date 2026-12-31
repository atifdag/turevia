package io.github.atifdag.turevia

import android.accessibilityservice.AccessibilityServiceInfo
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
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertWidthIsAtLeast
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.isDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.requestFocus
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

    /**
     * Neyi: bekleyen düğmenin basışı almaması ama odağı bırakmaması. Niçin: iş iki kez başlamamalı,
     * klavye kullanan da yerini kaybetmemelidir. Nasıl: beklemezken, beklerken ve bekleme bitince
     * klavyeyle ve dokunarak basılır.
     * What: a waiting button takes no press but keeps the focus. Why: the work must not start twice
     * and a keyboard user must not lose the place. How: it is pressed by keyboard and by touch
     * before, during and after the wait.
     */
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

    /**
     * Neyi: Tab tuşunun kapalı düğmeyi atlaması, simgeli düğmenin adı ve boyu. Niçin: adsız düğme
     * ekran okuyucuda anlaşılmaz, küçük düğmeye parmakla basılamaz. Nasıl: dört düğmeli satırda
     * odak ilk düğmeye verilip Tab'a basılır, odaktaki düğmenin adı ve ölçüsü okunur.
     * What: Tab skips a disabled button, and an icon button has a name and a size. Why: a button
     * without a name means nothing to a screen reader and a small one cannot be pressed by finger.
     * How: in a row of four buttons the first one gets the focus and Tab is pressed; the name and
     * size of the one in focus are read.
     */
    @Test
    fun aDisabledButtonIsSkippedAndAnIconButtonHasAName() {
        show {
            Row {
                TureviaButton("Ekle") {}
                TureviaButton("Pasif", enabled = false) {}
                TureviaIconButton(TureviaIcon.Delete, "Sil") {}
                TureviaButton("Ayrıntılar", tip = "Son değişiklikler") {}
            }
        }
        // Android pencereyi açınca ilk düğmeye kendisi de odak verebilir; başlangıç bu yüzden bellidir.
        // Android may give the focus to the first button itself when the window opens, so the start
        // is fixed.
        screen.onNodeWithText("Ekle").requestFocus().assertIsFocused()
        key(KeyEvent.KEYCODE_TAB)
        screen.onNodeWithText("Pasif").assertIsNotEnabled()
        screen.onNodeWithContentDescription("Sil").assertIsFocused()
            .assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
        screen.onNodeWithText("Ayrıntılar")
            .assertContentDescriptionEquals("Ayrıntılar, Son değişiklikler")
    }

    /**
     * Neyi: okların seçimi değiştirmesi ve sağdan sola dilde yer değiştirmesi. Niçin: Arapçada
     * sonraki seçenek soldadır; ok ters yöne giderse kullanıcı şaşırır. Nasıl: aynı liste iki dilde
     * oklarla gezilir, sonra dokunularak seçilir.
     * What: the arrows choose and swap sides in right to left languages. Why: in Arabic the next
     * option is on the left; an arrow that goes the other way confuses the user. How: the same list
     * is walked with the arrows in two languages, then an option is chosen by touch.
     */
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

    /**
     * Neyi: uygulama dil vermezse telefonun dilinin kullanılması. Niçin: hazır olmayan dilde ekran
     * boş kalmamalı, Arapçada sağdan başlamalıdır. Nasıl: telefon önce Arapça, sonra Almanca
     * yapılır; Almancada İngilizce beklenir.
     * What: the language of the phone is used when the app gives none. Why: the screen must not
     * stay empty in a language that is not ready, and must start from the right in Arabic. How: the
     * phone is set to Arabic and then to German, where English is expected.
     */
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

    /**
     * Neyi: büyük yazıda düğmenin ve seçeneklerin alt satıra geçmesi. Niçin: kesilen yazı okunmaz,
     * taşan seçeneğe basılamaz. Nasıl: yazı iki katına çıkarılıp dar bir yere çizilir, kenarlar
     * ölçülür.
     * What: a button and its options wrap with large text. Why: text that is cut cannot be read and
     * an option that goes outside cannot be pressed. How: the text is doubled and drawn in a narrow
     * place, and the edges are measured.
     */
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

    /**
     * Neyi: ipucunun klavyeyle açılması ve Esc ile kapanması. Niçin: açık ipucu altındaki yazıyı
     * örter; kullanıcı odağını yitirmeden onu kapatabilmelidir. Nasıl: Tab ile düğmeye gelinir,
     * Esc'ye basılır, odağa bakılır.
     * What: a tip opens with the keyboard and Escape closes it. Why: an open tip covers the text
     * below, and the user must be able to close it without losing the focus. How: the button is
     * reached with Tab, Escape is pressed and the focus is looked at.
     */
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

    /**
     * Neyi: ipucunun farede beklemesi, basılı tutunca hemen çıkması. Niçin: fare geçerken ipuçları
     * yanıp sönmemeli, basılı tutmak da işi başlatmamalıdır. Nasıl: saat elle ilerletilir, sonra
     * düğme parmakla tutulur ve basış sayılır.
     * What: a tip waits under the mouse and opens when held. Why: tips must not flash while the
     * mouse passes, and holding must not start the work. How: the clock is moved by hand, then the
     * button is held by finger and the presses are counted.
     */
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

    /**
     * Neyi: kayan alanın adının olması ve oklarla kayması. Niçin: içinde düğme olmayan uzun yazıya
     * klavyeyle başka türlü ulaşılamaz. Nasıl: Tab ile alana gelinir, aşağı oka basılır ve kaydığı
     * yer okunur.
     * What: a scroll area has a name and follows the arrows. Why: long text without a button in it
     * cannot be reached by keyboard in any other way. How: the area is reached with Tab, the down
     * arrow is pressed and its place is read.
     */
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

    /**
     * Neyi: TalkBack açıkken kaydırma alanının durak olmaması. Niçin: TalkBack ekran boyundaki alanda
     * durur ve klavyeyle ilerlerken sayfanın bir kısmını atlar. Nasıl: ekran okuyucunun dokunarak
     * gezme kipi açılır, alanın adının ve odağının kalktığına, kapanınca geri geldiğine bakılır.
     * What: a scroll area is not a stop while TalkBack is on. Why: TalkBack stops on an area as tall
     * as the screen and skips part of the page when moving by keyboard. How: the touch exploration of
     * a screen reader is turned on, the name and the focus of the area must go, and must come back
     * when it is turned off.
     */
    @Test
    fun aScrollAreaIsNotAStopOfTalkBack() {
        show { TureviaScroll("Kayıtlar") { Text("Satır") } }
        val area = screen.onNodeWithContentDescription("Kayıtlar").assertExists()
        val reader = InstrumentationRegistry.getInstrumentation().uiAutomation
        fun explore(on: Boolean) {
            val flag = AccessibilityServiceInfo.FLAG_REQUEST_TOUCH_EXPLORATION_MODE
            reader.serviceInfo = reader.serviceInfo.apply { flags = if (on) flags or flag else flags and flag.inv() }
        }
        try {
            explore(true)
            screen.waitUntil(5_000) { screen.onAllNodesWithContentDescription("Kayıtlar").fetchSemanticsNodes().isEmpty() }
            screen.onNode(hasScrollAction()).assert(SemanticsMatcher.keyNotDefined(SemanticsProperties.Focused))
        } finally {
            explore(false)
        }
        screen.waitUntil(5_000) { area.isDisplayed() }
    }

    /**
     * Neyi: bütün temaların açık ve koyu çizilmesi. Niçin: pakete girmeyen bir yazı tipi uygulamayı
     * ancak o tema seçilince durdurur. Nasıl: temalar ve görünümler sırayla seçilir, düğmelerin
     * çizildiğine bakılır.
     * What: every theme is drawn light and dark. Why: a font missing from the package would stop
     * the app only when that theme is chosen. How: the themes and looks are chosen in turn and the
     * buttons must be drawn.
     */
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
