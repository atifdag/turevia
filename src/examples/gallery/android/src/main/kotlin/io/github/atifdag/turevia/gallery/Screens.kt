package io.github.atifdag.turevia.gallery

import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.text.font.FontWeight
import io.github.atifdag.turevia.MailWork
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaAgendaView
import io.github.atifdag.turevia.TureviaBoardView
import io.github.atifdag.turevia.TureviaButton
import io.github.atifdag.turevia.TureviaButtonKind
import io.github.atifdag.turevia.TureviaCard
import io.github.atifdag.turevia.TureviaChat
import io.github.atifdag.turevia.TureviaFlowEditor
import io.github.atifdag.turevia.TureviaIcon
import io.github.atifdag.turevia.TureviaMail
import io.github.atifdag.turevia.TureviaNotes
import io.github.atifdag.turevia.TureviaPeopleFilter
import io.github.atifdag.turevia.TureviaPersonCard
import io.github.atifdag.turevia.TureviaSegments
import io.github.atifdag.turevia.TureviaSlides
import io.github.atifdag.turevia.TureviaStream
import io.github.atifdag.turevia.rememberTureviaScreen
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlin.time.Duration.Companion.seconds

/**
 * İş panosu; kişi resimleri kartları süzer.
 * The task board; the pictures of people filter the cards.
 */
@Composable
internal fun Work(texts: GalleryTexts) {
    val board = rememberTureviaScreen({ fillTasks(this, it) }, ::taskBoard)
    val say = say()
    TureviaPeopleFilter(texts.assignees, team(), board.read { shownPeople() }) { board.change { showPeople(it) } }
    val language = Turevia.language
    TureviaBoardView(texts.work, board, onOpen = { id ->
        val cards = board.read { columns(language) }.flatMap { it.cards }
        say(cards.first { it.id == id }.title)
    })
}

@Composable
internal fun Calendar() {
    val agenda = rememberTureviaScreen({ fillEvents(this, it) }, ::eventAgenda)
    val say = say()
    val (today, language) = sampleToday() to Turevia.language
    TureviaAgendaView(agenda, today) { id ->
        say(agenda.read { month(language, today) }.events.first { it.id == id }.title)
    }
}

@Composable
internal fun Stream(texts: GalleryTexts) {
    var writers by rememberSaveable { mutableStateOf(listOf<String>()) }
    var older by rememberSaveable { mutableStateOf(false) }
    val language = Turevia.language
    val say = say()
    val days = remember(language, older, writers) { recentWork(language, older, writers) }
    TureviaPeopleFilter(texts.persons, team(), writers) { writers = it }
    TureviaCard { TureviaStream(days, onOpen = { say(it) }, onMore = { older = true }.takeIf { !older }) }
}

@Composable
internal fun Approval(texts: GalleryTexts) {
    var kind by rememberSaveable { mutableStateOf("offer") }
    val kinds = listOf(
        "offer" to texts.flowOffer,
        "contract" to texts.flowContract,
        "invoice" to texts.flowInvoice,
    )
    TureviaSegments(texts.flowReady, kinds, kind) { kind = it }
    key(kind) {
        val flow = rememberTureviaScreen { sampleFlow(kind) }
        val say = say()
        val me = remember { sampleMe() }
        if (!flow.read { isStarted() }) {
            TureviaButton(texts.flowBegin, kind = TureviaButtonKind.Primary, icon = TureviaIcon.Send) {
                say(if (flow.change { start() }) texts.didStart else texts.flowEmptyStep)
            }
        } else if (flow.read { waitsFor(me) }) {
            TureviaButton(texts.approve, kind = TureviaButtonKind.Primary, icon = TureviaIcon.Check) {
                if (flow.change { approve(me) }) say(texts.flowApproved)
            }
        }
        TureviaFlowEditor(texts.flows, flow, locked = flow.read { isFinished() })
    }
}

/**
 * Yazışma; sunucunun yanıtı taklittir.
 * Chat; the answer of the server is imitated.
 */
@Composable
internal fun Chatting() {
    val chats = rememberTureviaScreen(make = ::officeChats)
    val scope = rememberCoroutineScope()
    val deliver = { chat: String, message: String, again: Boolean ->
        scope.launch {
            delay(900)
            chats.change { deliverMessage(this, chat, message, again) }
        }
        Unit
    }
    TureviaChat(chats, sampleToday(), onRetry = { chat, message ->
        chats.change { retryMessage(this, chat, message) }
        deliver(chat, message, true)
    }) { chat, text ->
        deliver(chat, chats.change { sendMessage(this, chat, text) }, false)
    }
}

@Composable
internal fun Mailing() {
    val mails = rememberTureviaScreen(make = ::officeMails)
    val words = Turevia.words
    val say = say()
    TureviaMail(mails, sampleToday()) { work ->
        when (work) {
            is MailWork.Write -> say(words.writeMail)
            is MailWork.Reply -> say(words.reply)
            is MailWork.Forward -> say(words.forward)
            else -> Unit
        }
    }
}

@Composable
internal fun Notes() = TureviaNotes(rememberTureviaScreen({ fillLabels(this, it) }, ::officeNotes))

/**
 * Kayan kartlar ve kişi kartları.
 * The sliding cards and the cards of people.
 */
@Composable
internal fun Cards(texts: GalleryTexts) {
    val slides = listOf(
        texts.eventFair to texts.sayOrder,
        texts.eventMeeting to texts.saySlides,
        texts.taskTraining to texts.sayReady,
    )
    TureviaSlides(texts.cardsSlide, slides.size, beside = true, every = 6.seconds) { at ->
        val (title, text) = slides[at]
        TureviaCard {
            Text(title, fontWeight = FontWeight.SemiBold)
            Text(text, color = Turevia.colors.muted)
        }
    }
    Heading(texts.persons)
    val say = say()
    for (person in team().take(2)) {
        TureviaPersonCard(person, text = texts.title) {
            TureviaButton(Turevia.words.writeMail, icon = TureviaIcon.Mail) { say(person.name) }
        }
    }
}

@Composable
private fun team() = remember { sampleTeam() }

/**
 * Basılanın karşılığı olmayan örnekte yalnız adını bildirir.
 * In an example where a press has nothing to open, it only tells the name.
 */
@Composable
internal fun say(): (String) -> Unit {
    val notices = Turevia.notices
    return { notices.show(it) }
}
