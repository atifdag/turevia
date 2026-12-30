package io.github.atifdag.turevia

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import kotlin.math.max

/**
 * Yazışma: sohbetler ve açık sohbetin iletileri. Bütün sayfayı kaplar ve kendi içinde kayar;
 * [TureviaApp] içinde `fixed` ile kullanılır.
 * Chat: the conversations and the messages of the open one. It covers the whole page and scrolls
 * inside itself; in [TureviaApp] it is used with `fixed`.
 *
 * @param today günlerin adı için bugün.
 * Today, for the names of the days.
 * @param onSend sohbetin kısa adını ve yazılanı alır; iletiyi eklemek ve göndermek uygulamanındır.
 * Takes the short name of the chat and what was written; adding and sending the message belong to the
 * app.
 * @param onRetry sohbetin ve gönderilemeyen iletinin kısa adını alır.
 * Takes the short names of the chat and of the message that could not be sent.
 */
@Composable
fun TureviaChat(
    chats: TureviaScreen<PhoneChats>,
    today: Day,
    modifier: Modifier = Modifier,
    onRetry: (chat: String, message: String) -> Unit = { _, _ -> },
    onSend: (chat: String, text: String) -> Unit,
) {
    val words = Turevia.words
    val page = chats.seen(today) { page(it, today) }
    val drafts = rememberSaveableStateHolder()
    val close = { chats.change { open(null) } }
    InboxFrame(page != null, modifier, close, {
        val lines = chats.seen(today) { lines(it, today) }
        val open = { id: String -> chats.change { open(id) } }
        InboxList(lines, TureviaIcon.Search to words.noResults, { chats.change { search(it) } }, open) {
            val shows = listOf(false to words.all, true to words.unread)
            TureviaSegments(words.filter, shows, chats.read { showsUnread() }) { chats.change { showUnread(it) } }
        }
    }) { beside ->
        if (page == null) return@InboxFrame InboxNone(words.chooseChat)
        Column(Modifier.fillMaxSize(), Arrangement.spacedBy(TureviaSize.gap)) {
            InboxHead(page.name, close.takeIf { !beside })
            TureviaSeparator()
            // Yarım kalan yazı ve kaydırılan yer, başka sohbete geçip dönünce durur.
            // Unfinished text and the scrolled place stay after going to another chat and coming back.
            drafts.SaveableStateProvider(page.id) {
                Messages(page, Modifier.weight(1f)) { onRetry(page.id, it) }
                Composer { onSend(page.id, it) }
            }
        }
    }
}

/**
 * Listede bir ileti; öbeğinin ilkiyse günü ve yazanı da gösterir.
 * A message in the list; it also shows the day and the writer if it is the first of its group.
 */
private class Said(val run: ChatRun, val line: ChatLine, val first: Boolean)

@Composable
private fun Messages(page: ChatPage, modifier: Modifier, onRetry: (String) -> Unit) {
    val list = rememberLazyListState()
    val said = remember(page) {
        page.groups.flatMap { run ->
            run.messages.mapIndexed { at, line -> Said(run, line, at == 0) }
        }.asReversed()
    }
    // En sondaki veya kendi yazan yeni iletiyi görür; yukarıda okuyanın yeri değişmez.
    // Someone at the end, or the one who writes, sees the new message; the place of someone reading
    // above does not change.
    val newest = said.firstOrNull()
    var seen by rememberSaveable { mutableStateOf(newest?.line?.id) }
    LaunchedEffect(newest?.line?.id) {
        if (seen == newest?.line?.id) return@LaunchedEffect
        seen = newest?.line?.id
        if (newest?.run?.from == null || list.firstVisibleItemIndex <= 1) list.animateScrollToItem(0)
    }
    LazyColumn(
        modifier.fillMaxWidth().semantics { contentDescription = page.name },
        list,
        PaddingValues(vertical = TureviaSize.gap),
        reverseLayout = true,
    ) {
        items(said, { it.line.id }) { one -> Bubble(one, onRetry) }
    }
}

@Composable
private fun Bubble(said: Said, onRetry: (String) -> Unit) {
    val (colors, words) = Turevia.colors to Turevia.words
    val small = MaterialTheme.typography.bodySmall
    val own = said.run.from == null
    val context = LocalContext.current
    Column(
        Modifier.fillMaxWidth().padding(top = if (said.first) TureviaSize.gap * 2 else TureviaSize.gap / 2),
        Arrangement.spacedBy(TureviaSize.gap / 2),
        if (own) Alignment.End else Alignment.Start,
    ) {
        if (said.first) {
            said.run.day?.let {
                val day = Modifier.fillMaxWidth().semantics { heading() }
                Text(it, day, colors.muted, textAlign = TextAlign.Center, style = small)
            }
            said.run.from?.let { Text(it, fontWeight = FontWeight.SemiBold, style = small) }
        }
        val shape = RoundedCornerShape(TureviaSize.panelRadius)
        val copy = TureviaMenuItem(words.copy, TureviaIcon.Copy) { copyText(context, said.line.text) }
        TureviaContextMenu(listOf(copy), Modifier.widthIn(max = 320.dp).semantics(mergeDescendants = true) {}) {
            Column(horizontalAlignment = if (own) Alignment.End else Alignment.Start) {
                Text(
                    said.line.text,
                    Modifier
                        .background(if (own) colors.accent else colors.selected, shape)
                        .padding(TureviaSize.gap * 1.5f, TureviaSize.gap),
                    color = if (own) colors.onAccent else colors.text,
                )
                Text(said.line.note, color = if (said.line.failed) colors.danger else colors.muted, style = small)
            }
        }
        if (said.line.failed) {
            TureviaButton(words.retry, kind = TureviaButtonKind.Quiet, icon = TureviaIcon.Refresh) {
                onRetry(said.line.id)
            }
        }
    }
}

/**
 * İleti kutusu. Takılı klavyede Enter gönderir, Shift ile alt satıra geçer.
 * The message box. On an attached keyboard Enter sends and goes to the next line with Shift.
 */
@Composable
private fun Composer(onSend: (String) -> Unit) {
    val words = Turevia.words
    var draft by rememberSaveable(stateSaver = TextFieldValue.Saver) { mutableStateOf(TextFieldValue()) }
    val send = {
        if (draft.text.isNotBlank()) {
            onSend(draft.text.trim())
            draft = TextFieldValue()
        }
    }
    Row(
        Modifier.fillMaxWidth(),
        Arrangement.spacedBy(TureviaSize.gap),
        Alignment.Bottom,
    ) {
        EntryBox(
            TureviaNaming(words.writeMessage),
            draft,
            { draft = it },
            Modifier.weight(1f).onPreviewKeyEvent {
                val sends = (it.key == Key.Enter || it.key == Key.NumPadEnter) && !it.isShiftPressed
                if (sends && it.type == KeyEventType.KeyDown) send()
                sends
            },
            KeyboardOptions(KeyboardCapitalization.Sentences),
            lines = 1..5,
            noted = false,
        )
        TureviaIconButton(
            TureviaIcon.Send,
            words.send,
            Modifier.padding(bottom = TureviaSize.gap / 2),
            kind = TureviaButtonKind.Primary,
            enabled = draft.text.isNotBlank(),
            onClick = send,
        )
    }
}

/**
 * Yazıyı panoya koyar; kopyalandığını telefon kendi söyler.
 * Puts the text on the clipboard; the phone itself tells that it was copied.
 */
internal fun copyText(context: Context, text: String) {
    val board = context.getSystemService(ClipboardManager::class.java)
    board.setPrimaryClip(ClipData.newPlainText(null, text))
}
