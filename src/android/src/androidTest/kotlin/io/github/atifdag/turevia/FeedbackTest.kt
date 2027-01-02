package io.github.atifdag.turevia

import android.view.KeyEvent
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertRangeInfoEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test

/**
 * Bildirimlerin, pencerelerin ve rozetlerin davranışı.
 * How the notices, the windows and the badges behave.
 */
@OptIn(ExperimentalTestApi::class)
class FeedbackTest {
    @get:Rule
    val screen = createComposeRule()

    private val device = InstrumentationRegistry.getInstrumentation()
    private lateinit var notices: TureviaNotices

    @Before
    fun useTheKeyboard() = device.setInTouchMode(false)

    @After
    fun returnToTouch() = device.resetInTouchMode()

    private fun key(code: Int) {
        screen.waitForIdle()
        device.sendKeyDownUpSync(code)
        screen.waitForIdle()
    }

    private fun show(content: @Composable () -> Unit) = screen.setContent {
        Turevia(language = chooseLanguage("tr")) {
            notices = Turevia.notices
            content()
        }
    }

    private fun seconds(count: Long) = screen.mainClock.advanceTimeBy(count * 1000)

    /**
     * Biten iş kendiliğinden çekilmeli, okunmamış hata kalmalı. Üç bildirim gösterilir, saat
     * ilerletilir; düğmesizin 5, düğmelinin 10 saniyede gittiğine, hatanın ancak kapatılınca
     * kaybolduğuna bakılır.
     * Finished work must leave by itself, an unread error must stay. Three notices are shown and
     * the clock is moved on; the one without a button must leave in 5 seconds, the one with a
     * button in 10, and the error only when it is closed.
     */
    @Test
    fun noticesLeaveInTimeButAnErrorWaitsForTheUser() {
        show {}
        screen.runOnUiThread {
            notices.show("Kaydedildi")
            notices.show("Silindi", action = "Geri al")
            notices.show("Bağlanılamadı", TureviaTone.Danger)
        }
        screen.waitForIdle()
        screen.mainClock.autoAdvance = false
        seconds(4)
        screen.onNodeWithContentDescription("Başarılı: Kaydedildi").assertExists()
        seconds(2)
        screen.onNodeWithContentDescription("Başarılı: Kaydedildi").assertDoesNotExist()
        screen.onNodeWithContentDescription("Başarılı: Silindi").assertExists()
        seconds(5)
        screen.onNodeWithContentDescription("Başarılı: Silindi").assertDoesNotExist()
        seconds(60)
        screen.onNodeWithContentDescription("Hata: Bağlanılamadı").assertExists()
        screen.mainClock.autoAdvance = true
        screen.onNodeWithContentDescription("Kapat").performClick()
        screen.onNodeWithContentDescription("Hata: Bağlanılamadı").assertDoesNotExist()
    }

    /**
     * Sunucunun hatası sade cümleyle ve koduyla görünmeli, telefonda oluşan hata gönderilene kadar
     * saklanmalı. Bir yanıt okunup gösterilir ve düğmesine basılır; sonra bir hata saklanır, kodunun
     * bekleyen yazıda olduğuna ve gönderilince silindiğine bakılır.
     * The fault of the server must be seen with its plain sentence and code, and an error on the phone
     * must be kept until it is sent. A response is read and shown and its button is pressed; then an
     * error is kept, its code must be in the waiting text, and it must be deleted once sent.
     */
    @Test
    fun aFaultIsToldWithItsCodeAndACrashIsKeptUntilSent() {
        var tries by mutableStateOf(0)
        val fault = PhoneFault.read(503u, """{"kind":"temporary","code":"7K3M9QX2V0AB"}""")
        show { TureviaFault(fault, onRetry = { tries++ }) }
        screen.onNodeWithText("Şu anda bağlanılamıyor. Biraz sonra tekrar deneyin.").assertExists()
        screen.onNodeWithText("Hata kodu: 7K3M9QX2V0AB").assertExists()
        screen.onNodeWithText("Yeniden dene").performClick()
        assertEquals(1, tries)
        val memory = object : TureviaStore {
            val kept = mutableMapOf<String, String>()
            override fun names() = kept.keys.toList()
            override fun read(name: String) = kept[name]
            override fun write(name: String, text: String?) {
                if (text == null) kept.remove(name) else kept[name] = text
            }
        }
        val crashes = TureviaCrashes(memory, "deneme 1.0 android")
        val code = crashes.keep(IllegalStateException("boş liste"))
        val waiting = crashes.waiting()!!
        assertTrue(code in waiting && "boş liste" in waiting)
        crashes.sent(waiting)
        assertEquals(null, crashes.waiting())
    }

    /**
     * Kapatma düğmesi kaldırılınca hata yine kapatılabilmeli; yoksa hep ekranda kalır. Bildirimler
     * üste alınır, düğme kaldırılır; bildirimin yukarıda durduğuna ve düğmenin yalnız hatada
     * kaldığına bakılır.
     * An error must still be closable when the close button is taken away, or it stays on the screen
     * forever. The notices are moved to the top and the button is taken away; the notice must stand
     * at the top and the button must be left only on the error.
     */
    @Test
    fun noticesMoveToTheTopAndOnlyAnErrorKeepsItsButton() {
        show { Box(Modifier.fillMaxSize()) }
        screen.runOnUiThread {
            notices.place = NoticePlace.TOP
            notices.look = NoticeLook.SOFT
            notices.closable = false
            notices.show("Kaydedildi", action = "Geri al")
        }
        val told = screen.onNodeWithContentDescription("Başarılı: Kaydedildi")
        assertTrue(told.getUnclippedBoundsInRoot().top < 200.dp)
        screen.onNodeWithContentDescription("Kapat").assertDoesNotExist()
        screen.runOnUiThread { notices.show("Bağlanılamadı", TureviaTone.Danger) }
        screen.onNodeWithContentDescription("Kapat").performClick()
        screen.onNodeWithContentDescription("Hata: Bağlanılamadı").assertDoesNotExist()
    }

    /**
     * “Geri al” bir kez çalışmalı ve odaktaki düğme elden kaçmamalı. Düğmeye klavyeyle gelinip
     * uzun süre beklenir, sonra basılır; işin bir kez yapıldığına ve bildirimin gittiğine bakılır.
     * “Undo” must run once and the focused button must not slip away. The button is reached with
     * the keyboard, a long time passes and it is pressed; the work must be done once and the
     * notice must be gone.
     */
    @Test
    fun aFocusedNoticeWaitsAndItsButtonRunsOnce() {
        var undone = 0
        show {}
        screen.runOnUiThread { notices.show("Silindi", action = "Geri al") { undone++ } }
        key(KeyEvent.KEYCODE_TAB)
        screen.onNodeWithText("Geri al").assertIsFocused()
        seconds(60)
        key(KeyEvent.KEYCODE_ENTER)
        assertEquals(1, undone)
        screen.onNodeWithText("Geri al").assertDoesNotExist()
    }

    /**
     * Ağır iş yanlışlıkla başlatılmamalı ve sürerken pencere kaybolmamalı. Onay penceresi klavyeyle
     * açılır; odağın “Vazgeç”te olduğuna, sürerken geri tuşunun kapatmadığına, bitince kapattığına
     * ve odağın açan düğmeye döndüğüne bakılır.
     * An action with heavy results must not start by mistake, and its window must not vanish while
     * it goes on. The confirmation window is opened with the keyboard; the focus must be on
     * “Cancel”, the back key must not close it while busy and must close it afterwards, and the
     * focus must return to the button that opened it.
     */
    @Test
    fun aConfirmationIsSafeWithTheKeyboard() {
        var open by mutableStateOf(false)
        var busy by mutableStateOf(false)
        show {
            Column {
                TureviaButton("Sil") { open = true }
                if (open) TureviaConfirmDelete("Ada Brook", { busy = true }, { open = false }, busy)
            }
        }
        key(KeyEvent.KEYCODE_TAB)
        key(KeyEvent.KEYCODE_ENTER)
        screen.onNodeWithText("Ada Brook", substring = true).assertExists()
        screen.onNodeWithText("Vazgeç").assertIsFocused()
        busy = true
        key(KeyEvent.KEYCODE_BACK)
        screen.onNodeWithText("Vazgeç").assertExists()
        busy = false
        key(KeyEvent.KEYCODE_BACK)
        screen.onNodeWithText("Vazgeç").assertDoesNotExist()
        screen.onNodeWithText("Sil").assertIsFocused()
    }

    /**
     * Çizgi, taslak ve rozet ekran okuyucuda da anlaşılmalı. Her birinin okunan adına ve değerine,
     * sıfır sayının hiç okunmadığına bakılır.
     * The line, the placeholder and the badge must be understood with a screen reader too. The name
     * and the value read for each is checked, and that a zero is not read at all.
     */
    @Test
    fun waitingPartsAndBadgesAreReadByName() {
        var unread by mutableStateOf(120)
        show {
            Column {
                TureviaProgress("Aktarılıyor", percent = 60)
                TureviaSkeleton(3)
                TureviaCountBadge(unread, "$unread okunmamış ileti") { TureviaButton("İletiler") {} }
            }
        }
        val line = screen.onNodeWithContentDescription("Aktarılıyor")
        line.assertRangeInfoEquals(ProgressBarRangeInfo(60f, 0f..100f))
        assertEquals("%60", line.fetchSemanticsNode().config[SemanticsProperties.StateDescription])
        screen.onNode(hasContentDescription("Yükleniyor", substring = true)).assertExists()
        screen.onNodeWithContentDescription("120 okunmamış ileti").assertContentDescriptionEquals("120 okunmamış ileti")
        unread = 0
        screen.waitForIdle()
        screen.onNode(hasContentDescription("okunmamış", substring = true)).assertDoesNotExist()
    }
}
