package io.github.atifdag.turevia

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasAnyChild
import androidx.compose.ui.test.hasAnyDescendant
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.unit.dp
import io.github.atifdag.turevia.gallery.eventAgenda
import io.github.atifdag.turevia.gallery.officeChats
import io.github.atifdag.turevia.gallery.officeMails
import io.github.atifdag.turevia.gallery.officeNotes
import io.github.atifdag.turevia.gallery.sampleFlow
import io.github.atifdag.turevia.gallery.sampleToday
import io.github.atifdag.turevia.gallery.taskBoard
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Rule
import org.junit.Test
import kotlin.time.Duration.Companion.seconds

/**
 * Hazır ekranların davranışı. Kuralların kendisi Rust'ta sınanır; burada dokunma, klavye ve ekran
 * okuyucu sınanır.
 * How the ready screens behave. The rules themselves are tested in Rust; touch, keyboard and the
 * screen reader are tested here.
 */
class ScreensTest {
    @get:Rule
    val screen = createComposeRule()

    private val turkish = chooseLanguage("tr")
    private val today = sampleToday()

    private fun show(content: @Composable () -> Unit) = screen.setContent {
        Turevia(language = turkish) { Box(Modifier.size(380.dp, 700.dp)) { content() } }
    }

    private fun told(text: String) = screen.onNodeWithContentDescription(text, substring = true)

    private fun board(): TureviaScreen<PhoneBoard> {
        val board = TureviaScreen(taskBoard(turkish), turkish)
        show { TureviaBoardView("İşler", board) }
        return board
    }

    private fun TureviaScreen<PhoneBoard>.titles(column: Int) =
        core.columns(turkish)[column].cards.map { it.title }

    /**
     * Neyi: kartın basılı tutulup sürüklenerek taşınması. Niçin: kart kaldırılınca yeniden kurulursa
     * parmağı izleyemez ve yerinde kalır. Nasıl: ilk kart basılı tutulur, ikincinin altına götürülüp
     * bırakılır.
     * What: a card is moved by holding and dragging it. Why: if the card is built again when it is
     * lifted, it cannot follow the finger and stays where it is. How: the first card is held, taken
     * below the second one and dropped.
     */
    @Test
    fun aHeldCardIsDragged() {
        val board = board()
        val before = board.titles(0)
        val card = told("${before[0]}, TRV")
        card.performTouchInput {
            down(center)
            advanceEventTime(1000)
            moveBy(Offset(0f, 10f))
            moveBy(Offset(0f, height * 1.3f))
            advanceEventTime(100)
            up()
        }
        screen.runOnIdle { assertEquals(listOf(before[1], before[0], before[2]), board.titles(0)) }
    }

    /**
     * Neyi: panonun sütun sütun okunması. Niçin: sütunlar yan yanadır; TalkBack ayrı olduklarını
     * bilmezse kartları iki sütunu karıştırarak okur. Nasıl: ilk sütunun başlığı ve kartı aynı grupta
     * aranır, yandaki sütunun başlığı o grupta olmamalıdır.
     * What: the board is read column by column. Why: the columns are side by side; if TalkBack does
     * not know that they are apart, it reads the cards of two columns mixed. How: the heading and the
     * card of the first column are looked for in the same group, and the heading of the column beside
     * it must not be in that group.
     */
    @Test
    fun theBoardIsReadColumnByColumn() {
        val board = board()
        val group = SemanticsMatcher.expectValue(SemanticsProperties.IsTraversalGroup, true)
        val card = hasContentDescription(board.titles(0)[0], substring = true)
        val lane = screen.onNode(group and hasAnyChild(hasText("Yapılacak")))
        lane.assert(hasAnyDescendant(card)).assert(!hasAnyDescendant(hasText("Sürüyor")))
    }

    /**
     * Neyi: ekran okuyucunun taşıma işi ve sonucunun duyurulması. Niçin: sürükleyemeyen kullanıcı
     * kartı yalnız bu işle taşır, nereye gittiğini de yalnız bu sözden öğrenir. Nasıl: kartın öteki
     * sütuna taşıma işi çalıştırılır.
     * What: the move action of the screen reader and the telling of its result. Why: a user who cannot
     * drag moves the card only with this action and learns where it went only from these words. How:
     * the action that moves the card to another column is run.
     */
    @Test
    fun theScreenReaderMovesACard() {
        val board = board()
        val title = board.titles(0)[0]
        val actions = told("$title, TRV").fetchSemanticsNode().config[SemanticsActions.CustomActions]
        screen.runOnIdle { actions.first { it.label == "Taşı: Sürüyor" }.action() }
        screen.runOnIdle { assertEquals(title, board.titles(1)[0]) }
        told("$title: Sürüyor, 1 / 3").assertExists()
    }

    /**
     * Neyi: takvimde güne basınca o günün olaylarının yazılması. Niçin: dar ekranda çizgilerin adı
     * yoktur; olay yalnız bu listeden okunur. Nasıl: boş bir güne, sonra olaylı güne basılır.
     * What: pressing a day in the calendar writes the events of that day. Why: the lines have no names
     * on a narrow screen; an event is read only from this list. How: an empty day is pressed, then a
     * day with an event.
     */
    @Test
    fun aPressedDayShowsItsEvents() {
        val agenda = TureviaScreen(eventAgenda(turkish), turkish)
        show { Column(Modifier.verticalScroll(rememberScrollState())) { TureviaAgendaView(agenda, today) } }
        screen.onNodeWithContentDescription("2 Aralık 2026, Etkinlik sayısı: 0").performClick()
        screen.onNodeWithText("Etkinlik yok").assertExists()
        told("24 Aralık").performClick()
        told("24 Aralık").assertIsSelected()
        screen.onNodeWithText("Dün").assertExists()
        screen.onNodeWithText("Etkinlik yok").assertDoesNotExist()
    }

    /**
     * Neyi: noktanın pencerede düzenlenmesi ve bilgilendirmeye çevrilince yanıt ayarlarının kalkması.
     * Niçin: yanıt beklemeyen noktada süre sorulursa kullanıcı işlemeyen bir ayar yapar. Nasıl: yeni
     * nokta eklenir, türü değiştirilip kaydedilir.
     * What: a step is edited in the window, and the settings about the answer go away when it becomes
     * an informing one. Why: if a step that waits for no answer asked for a time limit, the user would
     * make a setting that does nothing. How: a new step is added, its kind is changed and saved.
     */
    @Test
    fun aStepIsAddedAndEdited() {
        val flow = TureviaScreen(sampleFlow("invoice"), turkish)
        show { Column(Modifier.verticalScroll(rememberScrollState())) { TureviaFlowEditor("Akış", flow) } }
        screen.onAllNodesWithContentDescription("Buraya nokta ekle")[0].performClick()
        screen.onNodeWithText("Süre").assertExists()
        screen.onNodeWithText("Türü", substring = true).performClick()
        screen.onNode(hasText("Bilgilendirme") and !hasContentDescription("Bilgilendirme", true)).performClick()
        screen.onNodeWithText("Süre").assertDoesNotExist()
        screen.onNodeWithText("Kaydet").performScrollTo().performClick()
        screen.runOnIdle {
            val lines = flow.core.lines(turkish)
            assertEquals(3, lines.size)
            assertEquals("Bilgilendirme", lines[0].name)
            assertNotNull(lines[0].warning)
        }
    }

    /**
     * Neyi: yarım kalan yazının sohbetler arasında durması ve Enter ile gönderilmesi. Niçin: yazarken
     * başka sohbete bakan kullanıcı yazdığını kaybeder. Nasıl: bir sohbete yazılır, başkasına gidilip
     * dönülür ve Enter'a basılır.
     * What: unfinished text stays while moving between chats, and Enter sends it. Why: a user who
     * looks at another chat while writing would lose the text. How: text is written in one chat,
     * another is opened, and after coming back Enter is pressed.
     */
    @Test
    fun aDraftWaitsForTheUser() {
        val chats = TureviaScreen(officeChats(turkish), turkish)
        val sent = mutableListOf<String>()
        show { TureviaChat(chats, today) { chat, text -> sent += "$chat $text" } }
        val names = chats.core.lines(turkish, today).map { it.id }
        val open = { id: String? -> screen.runOnIdle { chats.change { open(id) } } }
        val box = screen.onNode(hasSetTextAction())
        open(names[0])
        box.performTextInput("Yoldayım")
        open(names[1])
        box.assert(hasText("Yoldayım").not())
        open(names[0])
        box.assert(hasText("Yoldayım"))
        box.performClick()
        box.performKeyInput { pressKey(Key.Enter) }
        screen.runOnIdle { assertEquals(listOf("${names[0]} Yoldayım"), sent) }
        box.assert(hasText("Yoldayım").not())
    }

    /**
     * Neyi: silinenlerdeki e-postanın sorulmadan silinmemesi. Niçin: oradan silinen geri gelmez.
     * Nasıl: e-posta silinir, silinenlerde açılıp yeniden silinir; önce vazgeçilir, sonra onaylanır.
     * What: an email among the deleted ones is not deleted without asking. Why: what is deleted from
     * there does not come back. How: an email is deleted, opened among the deleted ones and deleted
     * again; first it is cancelled, then confirmed.
     */
    @Test
    fun theLastDeleteOfAnEmailIsAsked() {
        val mails = TureviaScreen(officeMails(turkish), turkish)
        val count = { mails.core.state(turkish, today).lines.size }
        show { TureviaMail(mails, today) {} }
        val first = mails.core.state(turkish, today).lines[0]
        told(first.told).performClick()
        told("Sil").performClick()
        screen.onNodeWithText("Silinen").performClick()
        told(first.name).performClick()
        val held = screen.runOnIdle { count() }
        told("Sil").performClick()
        screen.onNodeWithText("Vazgeç").performClick()
        screen.runOnIdle { assertEquals(held, count()) }
        told("Sil").performClick()
        screen.onNodeWithText("Sil").performClick()
        screen.runOnIdle { assertEquals(held - 1, count()) }
    }

    /**
     * Neyi: notun yapılacağının kart üstünden işaretlenmesi ve silmenin sorulması. Niçin: yanlışlıkla
     * silinen not geri gelmez. Nasıl: yapılacağa basılır, sonra not silinir ve onaylanır.
     * What: a thing to do is ticked on the card, and deleting asks first. Why: a note deleted by
     * mistake does not come back. How: a thing to do is pressed, then the note is deleted and
     * confirmed.
     */
    @Test
    fun aNoteIsTickedAndDeleted() {
        val notes = TureviaScreen(officeNotes(turkish), turkish)
        val did = mutableListOf<NoteWork>()
        show { Column(Modifier.verticalScroll(rememberScrollState())) { TureviaNotes(notes) { did += it } } }
        val note = notes.core.state(turkish).pinned[0]
        screen.onNodeWithText(note.todos[1].text).performClick()
        screen.onNodeWithText(note.todos[1].text).assertIsOn()
        told("Sil: ${note.name}").performScrollTo().performClick()
        screen.onNodeWithText("Sil").performClick()
        screen.onNodeWithText(note.todos[1].text).assertDoesNotExist()
        screen.runOnIdle { assertEquals(listOf(NoteWork.Tick(note.id, 1), NoteWork.Delete(note.id)), did) }
    }

    /**
     * Neyi: kayan kartların sonda durması. Niçin: başa dönen kartlarda ekran okuyucu kullanıcısı
     * bittiğini anlamaz. Nasıl: ileri düğmesine sona kadar basılır.
     * What: the sliding cards stop at the end. Why: with cards that go round, a user of a screen
     * reader does not learn that they have ended. How: the next button is pressed until the end.
     */
    @Test
    fun theSlidesStopAtTheEnd() {
        show { TureviaSlides("Haberler", 2) { Text("Kart $it") } }
        told("Önceki").assertIsNotEnabled()
        told("İleri").performClick()
        screen.onNodeWithText("Kart 1").assertIsDisplayed()
        told("İleri").assertIsNotEnabled()
        screen.onNode(hasContentDescription("2 karttan 2.") and hasClickAction()).assertIsSelected()
    }

    /**
     * Neyi: kartların kendiliğinden geçmesi ve durdurulması. Niçin: durdurulduktan sonra geçen kart
     * yazıyı kullanıcının elinden alır; sonda takılan kart bir daha geçmez. Nasıl: saat ilerletilir,
     * sondan başa dönüş görülür, sonra durdurma düğmesine basılıp uzun süre beklenir.
     * What: the cards move by themselves and are stopped. Why: a card that moves after it was stopped
     * takes the text away from the user, and a card stuck at the end never moves again. How: the clock
     * is moved on, the return from the end to the start is seen, then the stop button is pressed and a
     * long time passes.
     */
    @Test
    fun theSlidesTurnByThemselvesUntilStopped() {
        show { TureviaSlides("Haberler", 2, every = 5.seconds) { Text("Kart $it") } }
        val dot = { at: Int -> screen.onNode(hasContentDescription("2 karttan $at.") and hasClickAction()) }
        screen.waitForIdle()
        screen.mainClock.autoAdvance = false
        dot(1).assertIsSelected()
        screen.mainClock.advanceTimeBy(6_500)
        dot(2).assertIsSelected()
        screen.mainClock.advanceTimeBy(6_500)
        dot(1).assertIsSelected()
        told("Kartları durdur").performClick()
        screen.mainClock.advanceTimeBy(30_000)
        dot(1).assertIsSelected()
        told("Kartları oynat").assertExists()
    }
}
