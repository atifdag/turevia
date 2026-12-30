package io.github.atifdag.turevia

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState

/**
 * E-posta kutusu: klasörler, e-postalar ve açık olan. Bütün sayfayı kaplar ve kendi içinde kayar;
 * [TureviaApp] içinde `fixed` ile kullanılır.
 * Mailbox: the folders, the emails and the open one. It covers the whole page and scrolls inside
 * itself; in [TureviaApp] it is used with `fixed`.
 *
 * @param today günlerin adı için bugün.
 * Today, for the names of the days.
 * @param onAct kullanıcının yaptığını alır. Açma, yıldızlama ve silme kutuya işlenmiştir; yazma,
 * yanıtlama ve iletme ekranı uygulamanındır.
 * Takes what the user did. Opening, starring and deleting are already in the box; the screens for
 * writing, replying and forwarding belong to the app.
 */
@Composable
fun TureviaMail(
    mails: TureviaScreen<PhoneMails>,
    today: Day,
    modifier: Modifier = Modifier,
    onAct: (MailWork) -> Unit,
) {
    val words = Turevia.words
    val state = mails.seen(today) { state(it, today) }
    val page = mails.seen { page(it) }
    val act = { work: MailWork ->
        mails.change { apply(work) }
        onAct(work)
    }
    val close = { mails.change { closeMail() } }
    InboxFrame(page != null, modifier, close, {
        InboxList(
            state.lines,
            TureviaIcon.Mail to words.noMessages,
            { mails.change { search(it) } },
            { act(MailWork.Open(it)) },
            {
                TureviaIconButton(TureviaIcon.Edit, words.writeMail, kind = TureviaButtonKind.Primary) {
                    act(MailWork.Write)
                }
            },
        ) {
            val folders = state.folders.map { it.id to it.label }
            TureviaSegments(words.folders, folders, state.folder) { mails.change { go(it) } }
            val shows = listOf(
                MailFilter.ALL to words.all,
                MailFilter.UNREAD to words.unread,
                MailFilter.STARRED to words.starred,
            )
            TureviaSegments(words.filter, shows, state.filter) { mails.change { show(it) } }
        }
    }) { beside ->
        if (page == null) InboxNone(words.chooseMail) else Opened(page, close.takeIf { !beside }, act)
    }
}

@Composable
private fun Opened(mail: MailPage, onBack: (() -> Unit)?, act: (MailWork) -> Unit) {
    val words = Turevia.words
    val context = LocalContext.current
    var asks by rememberSaveable(mail.id) { mutableStateOf(false) }
    val delete = { act(MailWork.Delete(mail.id)) }
    Column(Modifier.fillMaxSize(), Arrangement.spacedBy(TureviaSize.gap)) {
        InboxHead(mail.person, onBack, mail.`when`)
        FlowRow {
            val star = if (mail.starred) words.starred else words.star
            TureviaIconButton(
                TureviaIcon.Star,
                words.star,
                Modifier.semantics {
                    toggleableState = ToggleableState(mail.starred)
                    stateDescription = star
                },
                kind = if (mail.starred) TureviaButtonKind.Secondary else TureviaButtonKind.Quiet,
            ) { act(MailWork.Star(mail.id)) }
            TureviaIconButton(TureviaIcon.Copy, words.copy) { copyText(context, mail.text) }
            TureviaIconButton(TureviaIcon.Reply, words.reply) { act(MailWork.Reply(mail.id)) }
            TureviaIconButton(TureviaIcon.Forward, words.forward) { act(MailWork.Forward(mail.id)) }
            TureviaIconButton(TureviaIcon.Delete, words.delete) { if (mail.lastDelete) asks = true else delete() }
        }
        TureviaSeparator()
        TureviaScroll(mail.subject, Modifier.weight(1f).fillMaxWidth(), TureviaSize.gap * 2) {
            Text(mail.subject, Modifier.semantics { heading() }, style = MaterialTheme.typography.titleLarge)
            SelectionContainer { Text(mail.text) }
            for (file in mail.files) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    TureviaIcon(TureviaIcon.Attach, color = Turevia.colors.muted)
                    Text(file)
                }
            }
        }
    }
    if (asks) TureviaConfirmDelete(mail.name, delete, { asks = false })
}
