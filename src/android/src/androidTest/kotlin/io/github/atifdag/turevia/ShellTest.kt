package io.github.atifdag.turevia

import android.view.KeyEvent
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertHasClickAction
import androidx.compose.ui.test.assertHasNoClickAction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.Density
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

/**
 * Uygulama çerçevesinin, menülerin, sekmelerin ve giriş ekranının davranışı.
 * How the app frame, the menus, the tabs and the sign-in screen behave.
 */
class ShellTest {
    @get:Rule
    val screen = createComposeRule()

    private val device = InstrumentationRegistry.getInstrumentation()
    private var current by mutableStateOf("home")

    @After
    fun returnToTouch() = device.resetInTouchMode()

    private val home = NavItem("home", "Pano")
    private val customers = NavItem("customers", "Müşteriler")
    private val orders = NavItem("orders", "Siparişler")
    private val records = NavItem("records", "Kayıtlar", listOf(customers, orders))

    private fun key(code: Int) {
        screen.waitForIdle()
        device.sendKeyDownUpSync(code)
        screen.waitForIdle()
    }

    private fun show(language: String = "tr", content: @Composable () -> Unit) = screen.setContent {
        Turevia(language = chooseLanguage(language), content = content)
    }

    @Composable
    private fun App(items: List<NavItem>, page: @Composable () -> Unit = {}) =
        TureviaApp("Dükkân", items, current, { TureviaIcon.Folder }, { current = it }) {
            Text("Sayfa: $current")
            page()
        }

    /**
     * Neyi: az sayıdaki yerin altta durması ve sayfada yazılanın korunması. Niçin: telefonda yer
     * değiştirmek tek dokunuş olmalı, geri dönünce yarım kalan yazı silinmemelidir. Nasıl: üç yerli
     * çerçevede yazı yazılır, başka yere gidilip geri hareketiyle dönülür.
     * What: a few places stand at the bottom and what is written on a page is kept. Why: moving
     * between places on a phone must take one touch, and a half-written text must not be deleted on
     * the way back. How: a text is written in a frame with three places, another place is opened and
     * the back gesture returns.
     */
    @Test
    fun aFewPlacesStandAtTheBottomAndKeepTheirPages() {
        show {
            App(listOf(home, customers, orders)) {
                var text by rememberSaveable { mutableStateOf("") }
                TureviaTextBox(TureviaNaming("Not"), TextFieldValue(text), { text = it.text })
            }
        }
        screen.onNodeWithContentDescription("Menü").assertDoesNotExist()
        screen.onNode(hasSetTextAction()).performTextInput("yarım")
        screen.runOnUiThread { current = "customers" }
        screen.onNodeWithText("Sayfa: customers").assertIsDisplayed()
        screen.onNodeWithText("yarım").assertDoesNotExist()
        key(KeyEvent.KEYCODE_BACK)
        if (current != "home") key(KeyEvent.KEYCODE_BACK)
        screen.onNodeWithText("Sayfa: home").assertIsDisplayed()
        screen.onNodeWithText("yarım").assertExists()
    }

    /**
     * Neyi: çubuktaki düğmelerin sayfadaki kartlarla aynı yerde bitmesi. Niçin: düğmeler kartların
     * kenarından taşarsa ekran dağınık görünür. Nasıl: çubuğa bir düğme, sayfaya boydan boya bir kart
     * konur; soldan sağa ve sağdan sola okunan dilde bittikleri yer karşılaştırılır.
     * What: the buttons in the bar end where the cards of the page end. Why: the screen looks untidy
     * if the buttons go past the edge of the cards. How: a button is put in the bar and a card as wide
     * as the page on it; where they end is compared in a language read from left to right and in one
     * read from right to left.
     */
    @Test
    fun theButtonsInTheBarEndWhereTheCardsDo() {
        var language by mutableStateOf("tr")
        screen.setContent {
            Turevia(language = chooseLanguage(language)) {
                val tools: @Composable RowScope.() -> Unit = { TureviaIconButton(TureviaIcon.Search, "Bul") {} }
                TureviaApp("Dükkân", listOf(home), current, { TureviaIcon.Folder }, { current = it }, tools = tools) {
                    TureviaCard(Modifier.fillMaxWidth().testTag("kart")) { Text("Kart") }
                }
            }
        }
        for (one in listOf("tr", "ar")) {
            screen.runOnUiThread { language = one }
            val button = screen.onNodeWithContentDescription("Bul").getBoundsInRoot()
            val card = screen.onNodeWithTag("kart").getBoundsInRoot()
            val apart = if (one == "ar") button.left - card.left else button.right - card.right
            assertEquals(one, 0f, apart.value, 1f)
        }
    }

    /**
     * Neyi: bölümlü yerlerin menüde durması, geri hareketinin sırası. Niçin: menü açıkken geri
     * hareketi uygulamadan çıkarsa kullanıcı işini kaybeder. Nasıl: menü açılır, geri hareketiyle
     * kapatılır; yeniden açılıp bölümdeki yere gidilir ve geri hareketiyle ilk yere dönülür.
     * What: places with sections stand in the menu, and the order of the back gesture. Why: if the
     * back gesture left the app while the menu is open, the user would lose their work. How: the menu
     * is opened and closed with the back gesture; it is opened again, a place in the section is chosen
     * and the back gesture returns to the first place.
     */
    @Test
    fun sectionsAreInTheMenuAndBackClosesItFirst() {
        show { App(listOf(home, records)) }
        val menu = screen.onNodeWithContentDescription("Menü")
        menu.performClick()
        screen.onNodeWithText("Kayıtlar").assertIsDisplayed()
        // Arama kutusu odaklansaydı klavye menünün üstüne açılırdı.
        // If the search box had the focus, the keyboard would open over the menu.
        screen.onNode(hasSetTextAction()).assertIsNotFocused()
        key(KeyEvent.KEYCODE_BACK)
        screen.onNodeWithText("Kayıtlar").assertDoesNotExist()
        assertEquals("home", current)
        menu.performClick()
        screen.onNodeWithText("Müşteriler").assertDoesNotExist()
        screen.onNodeWithText("Kayıtlar").performClick()
        screen.onNodeWithText("Müşteriler").performClick()
        screen.onNodeWithText("Kayıtlar").assertDoesNotExist()
        assertEquals("customers", current)
        key(KeyEvent.KEYCODE_BACK)
        assertEquals("home", current)
    }

    /**
     * Neyi: uzun menünün bulunulan yere kayarak açılması. Niçin: seçili satır aşağıda kalırsa
     * kullanıcı nerede olduğunu göremez. Nasıl: otuz yerli bölümün sonundaki yerde menü iki kez açılır.
     * What: a long menu opens scrolled to the current place. Why: if the chosen row stays below, the
     * user cannot see where they are. How: the menu is opened twice at the last of thirty places.
     */
    @Test
    fun aLongMenuOpensAtTheCurrentPlace() {
        current = "place30"
        show { App(listOf(home, NavItem("many", "Yerler", (1..30).map { NavItem("place$it", "Yer $it") }))) }
        repeat(2) {
            screen.onNodeWithContentDescription("Menü").performClick()
            screen.onNodeWithText("Yer 30").assertIsDisplayed()
            key(KeyEvent.KEYCODE_BACK)
        }
    }

    /**
     * Neyi: geniş ekranda menünün hep durması ve araması. Niçin: tablette menüyü her seferinde açmak
     * gerekmez. Nasıl: ekran küçük yoğunlukla genişletilir, kapalı bölümdeki yer aranır.
     * What: the menu always stands on a wide screen, and its search. Why: on a tablet the menu need
     * not be opened every time. How: the screen is widened with a low density and a place in a closed
     * section is searched for.
     */
    @Test
    fun onAWideScreenTheMenuAlwaysStands() {
        show {
            CompositionLocalProvider(LocalDensity provides Density(1f)) { App(listOf(home, records)) }
        }
        screen.onNodeWithContentDescription("Menü").assertDoesNotExist()
        screen.onNodeWithText("Pano").assertIsSelected()
        screen.onNodeWithText("Müşteriler").assertDoesNotExist()
        screen.onNode(hasSetTextAction()).performTextInput("müş")
        screen.onNodeWithText("Pano").assertDoesNotExist()
        screen.onNodeWithText("Müşteriler").performClick()
        assertEquals("customers", current)
    }

    /**
     * Neyi: sekmelerin sağdan sola dilde klavyeyle gezilmesi. Niçin: Arapçada sonraki sekme
     * soldadır; ok ters çalışırsa kullanıcı kaybolur. Nasıl: Arapça ekranda sol oka iki, sağ oka bir
     * kez basılır.
     * What: tabs are walked with the keyboard in a right-to-left language. Why: in Arabic the next tab
     * is on the left; if the arrow worked the other way the user would get lost. How: on an Arabic
     * screen the left arrow is pressed twice and the right arrow once.
     */
    @Test
    fun arrowsFollowTheReadingDirectionInTabs() {
        var tab by mutableStateOf(0)
        device.setInTouchMode(false)
        show("ar") {
            TureviaTabs("أقسام", listOf(0 to "أول", 1 to "ثان", 2 to "ثالث"), tab, { tab = it }) { Text("$tab") }
        }
        key(KeyEvent.KEYCODE_TAB)
        screen.onNodeWithContentDescription("أقسام").assertIsFocused()
        key(KeyEvent.KEYCODE_DPAD_LEFT)
        key(KeyEvent.KEYCODE_DPAD_LEFT)
        assertEquals(2, tab)
        key(KeyEvent.KEYCODE_DPAD_RIGHT)
        assertEquals(1, tab)
        screen.onNodeWithText("ثان").assertIsSelected()
    }

    /**
     * Neyi: hesap menüsünün üstündeki ad. Niçin: basılabilir görünen ama iş yapmayan satır yanıltır.
     * Nasıl: menü açılır; ad ile adresin tek başlık olarak okunduğuna ve basılamadığına bakılır.
     * What: the name at the top of an account menu. Why: a row that looks pressable but does nothing
     * misleads. How: the menu is opened; the name and the address must be read as one heading that
     * cannot be pressed.
     */
    @Test
    fun theHeadingOfAMenuIsReadButNotPressed() {
        show {
            TureviaPersonMenu(
                "Ada",
                listOf(TureviaMenuItem.heading("Ada Brook", "ada@example.com"), TureviaMenuItem("Çıkış") {}),
            )
        }
        screen.onNodeWithContentDescription("Ada").performClick()
        val name = screen.onNode(hasText("Ada Brook") and hasText("ada@example.com"))
        name.assertIsDisplayed().assertHasNoClickAction()
        screen.onNodeWithText("Çıkış").assertHasClickAction()
    }

    /**
     * Neyi: basılı tutunca açılan menünün parmakla ve ekran okuyucuyla kullanılması. Niçin: ekran
     * okuyucuda basılı tutma bilinmez; aynı işler öğenin kendi işleri olmalıdır. Nasıl: öğe basılı
     * tutulup bir satır seçilir, sonra aynı iş ekran okuyucunun yoluyla çalıştırılır.
     * What: the menu that opens on a long press is used with a finger and with the screen reader. Why:
     * a long press is not known in the screen reader; the same actions must be the item's own actions.
     * How: the item is held and a row is chosen, then the same action is run the screen reader's way.
     */
    @Test
    fun theLongPressMenuWorksWithTheScreenReaderToo() {
        var copied = 0
        var pressed = 0
        show {
            Column {
                TureviaContextMenu(listOf(TureviaMenuItem("Kopyala") { copied++ })) {
                    TureviaButton("A-1042") { pressed++ }
                }
            }
        }
        screen.onNodeWithText("A-1042").performTouchInput { longClick() }
        screen.onNodeWithText("Kopyala").performClick()
        screen.onNodeWithText("Kopyala").assertDoesNotExist()
        assertEquals(1 to 0, copied to pressed)
        val own = SemanticsMatcher.keyIsDefined(SemanticsActions.CustomActions)
        val actions = screen.onNode(own).fetchSemanticsNode().config[SemanticsActions.CustomActions]
        screen.runOnUiThread { assertTrue(actions.single { it.label == "Kopyala" }.action()) }
        assertEquals(2, copied)
    }

    /**
     * Neyi: eksik ve yanlış girişin söylenmesi, sürerken ikinci kez gönderilmemesi. Niçin: iki kez
     * basan kullanıcı iki istek göndermemelidir. Nasıl: boş form gönderilir, doldurulup iki kez
     * basılır, sonuç yanlış bildirilir.
     * What: a missing or wrong sign-in is told, and it is not sent twice while it goes on. Why: a user
     * who presses twice must not send two requests. How: an empty form is sent, it is filled and
     * pressed twice, and the result is told as wrong.
     */
    @Test
    fun signInTellsWhatIsWrongAndIsSentOnce() {
        var sent = 0
        var error by mutableStateOf<String?>(null)
        lateinit var form: TureviaForm
        show {
            form = rememberTureviaForm(::signInForm)
            TureviaSignIn(form, { sent++ }, error = error)
        }
        val button = SemanticsMatcher("düğme") { SemanticsActions.OnClick in it.config } and hasText("Giriş yap")
        screen.onNode(button).performClick()
        assertEquals(0, sent)
        val email = screen.onNode(hasText("E-posta") and hasSetTextAction())
        email.assertIsFocused()
        email.performTextInput("ada@example.com")
        screen.onNode(hasText("Parola") and hasSetTextAction()).performTextInput("gizli")
        screen.onNode(button).performClick()
        screen.onNode(button).performClick()
        assertEquals(1, sent)
        screen.runOnUiThread {
            form.finish(false)
            error = "E-posta veya parola yanlış."
        }
        screen.onNode(hasContentDescription("yanlış", substring = true) or hasText("yanlış", substring = true))
            .assertExists()
        assertEquals("ada@example.com", form.read { field("email").text })
    }
}
