package io.github.atifdag.turevia.gallery

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.text.input.TextFieldValue
import io.github.atifdag.turevia.NoticeLook
import io.github.atifdag.turevia.NoticePlace
import io.github.atifdag.turevia.PhoneFault
import io.github.atifdag.turevia.TextValue
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaAlert
import io.github.atifdag.turevia.TureviaBadge
import io.github.atifdag.turevia.TureviaButton
import io.github.atifdag.turevia.TureviaButtonKind
import io.github.atifdag.turevia.TureviaCheckbox
import io.github.atifdag.turevia.TureviaConfirm
import io.github.atifdag.turevia.TureviaCountBadge
import io.github.atifdag.turevia.TureviaDialog
import io.github.atifdag.turevia.TureviaEmpty
import io.github.atifdag.turevia.TureviaFault
import io.github.atifdag.turevia.TureviaIcon
import io.github.atifdag.turevia.TureviaLoading
import io.github.atifdag.turevia.TureviaNaming
import io.github.atifdag.turevia.TureviaProgress
import io.github.atifdag.turevia.TureviaSegments
import io.github.atifdag.turevia.TureviaSize
import io.github.atifdag.turevia.TureviaSkeleton
import io.github.atifdag.turevia.TureviaTextBox
import io.github.atifdag.turevia.TureviaTone
import io.github.atifdag.turevia.fillText
import io.github.atifdag.turevia.show
import kotlinx.coroutines.delay

// Sunucunun örnek hata yanıtı.
// A sample error response of the server.
private const val FAULT = """{"kind":"temporary","code":"7K3M9QX2V0AB"}"""

/**
 * Bildirimler, pencereler, rozetler ve bekleme parçaları. Silme taklittir.
 * Notices, windows, badges and the waiting parts. Deleting is imitated.
 */
@Composable
internal fun Feedback(texts: GalleryTexts) = Column(verticalArrangement = Arrangement.spacedBy(TureviaSize.gap * 2)) {
    val (words, notices) = Turevia.words to Turevia.notices
    var unread by rememberSaveable { mutableStateOf(3) }
    TureviaAlert(texts.offline) {
        TureviaButton(words.retry) { notices.show(texts.noticeLater, TureviaTone.Info) }
    }
    // Telefonda bildirimler ortalanır; yalnız üst ve alt fark eder.
    // The notices are centered on a phone; only the top and the bottom make a difference.
    Wrap {
        val places = listOf(NoticePlace.TOP to texts.placeTop, NoticePlace.BOTTOM to texts.placeBottom)
        val place = if (notices.place == NoticePlace.TOP) NoticePlace.TOP else NoticePlace.BOTTOM
        TureviaSegments(texts.noticePlace, places, place) {
            notices.place = it
            notices.show(texts.noticeSaved)
        }
        val looks = listOf(
            NoticeLook.FILLED to texts.lookFilled,
            NoticeLook.OUTLINED to texts.lookOutlined,
            NoticeLook.SOFT to texts.lookSoft,
        )
        TureviaSegments(texts.noticeLook, looks, notices.look) {
            notices.look = it
            notices.show(texts.noticeSaved)
        }
        TureviaCheckbox(TureviaNaming(texts.noticeClosable), notices.closable, switch = true) {
            notices.closable = it
            notices.show(texts.noticeSaved)
        }
    }
    Wrap {
        TureviaButton(words.info) { notices.show(texts.noticeLater, TureviaTone.Info) }
        TureviaButton(words.success) { notices.show(texts.noticeSaved) }
        TureviaButton(words.warning) { notices.show(texts.noticeSpace, TureviaTone.Warning) }
        TureviaButton(words.error) { notices.show(texts.noticeFailed, TureviaTone.Danger) }
    }
    Wrap {
        EditName(texts)
        DeletePerson(texts)
        val label = fillText(texts.unread, Turevia.language, mapOf("count" to TextValue.Number(unread.toLong())))
        TureviaCountBadge(unread, label) { TureviaButton(words.messages) { unread = 0 } }
    }
    Wrap {
        TureviaBadge(texts.paid, tone = TureviaTone.Success)
        TureviaBadge(texts.pending, tone = TureviaTone.Warning)
        TureviaBadge(texts.late, tone = TureviaTone.Danger)
        TureviaBadge(texts.draft)
        TureviaBadge(texts.active, active = true)
    }
    TureviaProgress(texts.exporting, percent = 60)
    TureviaProgress(texts.connecting)
    TureviaLoading()
    TureviaSkeleton(2)
    TureviaEmpty(words.noMessages, text = texts.noMessagesHelp, icon = TureviaIcon.File) {
        TureviaButton(words.refresh, icon = TureviaIcon.Refresh) { unread = 120 }
    }
    val language = Turevia.language
    TureviaFault(remember { PhoneFault.read(503u, FAULT) }, onRetry = {
        notices.show(PhoneFault.read(404u, ""), language)
    })
}

@Composable
private fun EditName(texts: GalleryTexts) = Box {
    val (words, notices) = Turevia.words to Turevia.notices
    var open by rememberSaveable { mutableStateOf(false) }
    var name by rememberSaveable(stateSaver = TextFieldValue.Saver) { mutableStateOf(TextFieldValue("Ada Brook")) }
    TureviaButton(texts.editTitle, icon = TureviaIcon.Edit) { open = true }
    if (open) {
        TureviaDialog(texts.editTitle, { open = false }, actions = {
            TureviaButton(words.cancel, kind = TureviaButtonKind.Quiet) { open = false }
            TureviaButton(words.save, kind = TureviaButtonKind.Primary, icon = TureviaIcon.Save) {
                open = false
                notices.show(texts.noticeSaved)
            }
        }) { TureviaTextBox(TureviaNaming(words.fullName), name, { name = it }) }
    }
}

@Composable
private fun DeletePerson(texts: GalleryTexts) = Box {
    val (words, notices) = Turevia.words to Turevia.notices
    var open by rememberSaveable { mutableStateOf(false) }
    var busy by remember { mutableStateOf(false) }
    TureviaButton(words.delete, icon = TureviaIcon.Delete) { open = true }
    if (busy) {
        LaunchedEffect(Unit) {
            delay(1200)
            busy = false
            open = false
            notices.show(texts.deleted, action = words.undo) { notices.show(texts.restored) }
        }
    }
    if (open) {
        TureviaConfirm(texts.deleteTitle, texts.deleteText, words.delete, { busy = true }, { open = false }, busy)
    }
}
