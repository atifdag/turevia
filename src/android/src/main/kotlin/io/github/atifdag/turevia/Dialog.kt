package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties

/**
 * Öne açılan pencere. Çarpı ve geri hareketi kapatır, dışına dokunmak kapatmaz.
 * A window that opens in front. The cross and the back gesture close it, touching outside does not.
 *
 * Yalnız açıkken çizilir: `if (open) TureviaDialog(...)`.
 * It is drawn only while it is open: `if (open) TureviaDialog(...)`.
 *
 * @param onClose kullanıcı kapatmak isteyince çalışır.
 * Runs when the user wants to close it.
 * @param busy iş sürüyor mu? Süren işte pencere kapanmaz.
 * Is work in progress? The window does not close while work goes on.
 * @param wide sütunlu içerik için geniş pencere.
 * A wide window for content with columns.
 * @param actions altta duran düğmeler; içerik kayınca da görünür. Asıl işin düğmesi sondadır.
 * The buttons at the bottom; they are seen while the content scrolls too. The button of the main
 * action is the last one.
 */
@Composable
fun TureviaDialog(
    title: String,
    onClose: () -> Unit,
    busy: Boolean = false,
    wide: Boolean = false,
    actions: (@Composable () -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    val language = Turevia.language
    Dialog(
        { if (!busy) onClose() },
        DialogProperties(dismissOnClickOutside = false, usePlatformDefaultWidth = false, decorFitsSystemWindows = false),
    ) {
        InLanguage(language) {
            Box(Modifier.fillMaxSize().safeDrawingPadding().padding(TureviaSize.gap * 2), Alignment.Center) {
                val colors = Turevia.colors
                val shape = RoundedCornerShape(TureviaSize.panelRadius)
                Column(
                    Modifier
                        .widthIn(max = if (wide) 800.dp else 480.dp)
                        .fillMaxWidth()
                        .background(colors.surface, shape)
                        .border(1.dp, colors.line, shape)
                        // Ekran okuyucu açılan pencereyi adıyla söyler.
                        // The screen reader says the window that opens by its name.
                        .semantics { paneTitle = title }
                        .padding(TureviaSize.gap * 2),
                    Arrangement.spacedBy(TureviaSize.gap * 2),
                ) {
                    Row(horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
                        SheetTitle(title, Modifier.weight(1f).align(Alignment.CenterVertically))
                        TureviaIconButton(TureviaIcon.Close, Turevia.words.close, enabled = !busy, onClick = onClose)
                    }
                    Column(
                        Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()),
                        Arrangement.spacedBy(TureviaSize.gap),
                        content = content,
                    )
                    if (actions != null) {
                        FlowRow(
                            Modifier.fillMaxWidth(),
                            Arrangement.spacedBy(TureviaSize.gap, Alignment.End),
                            Arrangement.spacedBy(TureviaSize.gap),
                        ) { actions() }
                    }
                }
            }
        }
    }
}

/**
 * Sonucu ağır bir işten önce sorulan soru. Klavyeyle açılınca odak “Vazgeç” düğmesindedir.
 * The question asked before an action with heavy results. When it opens with a keyboard the focus
 * is on “Cancel”.
 *
 * Başlık işi ve kaydı söyler, [action] işin adını taşır: “Ada Brook silinsin mi?” ve “Sil”.
 * The title tells the action and the record, [action] carries the name of the action: “Delete Ada
 * Brook?” and “Delete”.
 *
 * @param text sonucu ve geri dönüş yolunu anlatır.
 * Explains the result and the way back.
 */
@Composable
fun TureviaConfirm(
    title: String,
    text: String,
    action: String,
    onConfirm: () -> Unit,
    onClose: () -> Unit,
    busy: Boolean = false,
    kind: TureviaButtonKind = TureviaButtonKind.Danger,
) {
    val cancel = remember { FocusRequester() }
    TureviaDialog(
        title,
        onClose,
        busy,
        actions = {
            TureviaButton(
                Turevia.words.cancel,
                Modifier.focusRequester(cancel),
                TureviaButtonKind.Quiet,
                enabled = !busy,
                onClick = onClose,
            )
            TureviaButton(action, kind = kind, busy = busy, onClick = onConfirm)
            LaunchedEffect(Unit) { cancel.requestFocus() }
        },
    ) { Text(text) }
}

/**
 * Geri gelmeyecek kayıt silinmeden önce soran pencere; yazıları hazırdır.
 * The window that asks before deleting a record that will not come back; its texts are ready.
 *
 * @param name kaydın ekranda görünen adı.
 * The name of the record on the screen.
 */
@Composable
fun TureviaConfirmDelete(name: String, onDelete: () -> Unit, onClose: () -> Unit, busy: Boolean = false) {
    val words = Turevia.words
    val title = fillText(words.deleteQuestion, Turevia.language, mapOf("name" to TextValue.Text(name)))
    TureviaConfirm(title, words.deleteForever, words.delete, onDelete, onClose, busy)
}
