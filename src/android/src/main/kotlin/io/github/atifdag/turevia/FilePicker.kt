package io.github.atifdag.turevia

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import android.webkit.MimeTypeMap
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.OpenDocument
import androidx.activity.result.contract.ActivityResultContracts.OpenMultipleDocuments
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/**
 * Telefonda seçilen dosya: yeri, adı ve boyutu.
 * A file chosen on the phone: its place, name and size.
 */
data class TureviaPicked(val uri: Uri, val name: String, val size: Long)

/**
 * Dosya seçme ve seçilenlerin listesi. Düğme telefonun dosya penceresini açar.
 * Choosing files and the list of the chosen ones. The button opens the phone's file window.
 *
 * @param many birden çok dosya seçilir mi?
 * Can more than one file be chosen?
 * @param kinds kabul edilen uzantılar; boşsa hepsi.
 * The extensions accepted; all of them if empty.
 */
@Composable
fun TureviaFilePicker(
    naming: TureviaNaming,
    files: List<ListedFile>,
    modifier: Modifier = Modifier,
    many: Boolean = true,
    kinds: List<String> = emptyList(),
    onRetry: (Long) -> Unit = {},
    onRemove: (Long) -> Unit,
    onPick: (List<TureviaPicked>) -> Unit,
) = Headed(naming, modifier) {
    val (words, colors) = Turevia.words to Turevia.colors
    val context = LocalContext.current
    val take = { places: List<Uri> ->
        val picked = places.mapNotNull { about(context, it) }
        if (picked.isNotEmpty()) onPick(picked)
    }
    val several = rememberLauncherForActivityResult(OpenMultipleDocuments()) { take(it) }
    val single = rememberLauncherForActivityResult(OpenDocument()) { take(listOfNotNull(it)) }
    val shape = RoundedCornerShape(TureviaSize.controlRadius)
    Column(
        Modifier
            .fillMaxWidth()
            .background(colors.field, shape)
            .border(1.dp, if (naming.error == null) colors.control else colors.danger, shape)
            .padding(TureviaSize.gap * 2),
        Arrangement.spacedBy(TureviaSize.gap),
        Alignment.CenterHorizontally,
    ) {
        TureviaButton(
            words.chooseFiles,
            Modifier.telling(naming),
            icon = TureviaIcon.Upload,
            enabled = !naming.locked,
            tip = naming.label,
        ) { if (many) several.launch(types(kinds)) else single.launch(types(kinds)) }
    }
    for (file in files) Line(file, naming.locked, onRetry, onRemove)
}

@Composable
private fun Line(file: ListedFile, locked: Boolean, onRetry: (Long) -> Unit, onRemove: (Long) -> Unit) {
    val (words, colors) = Turevia.words to Turevia.colors
    val failed = file.state == Sending.Failed
    val (icon, tone) = when (file.state) {
        Sending.Done -> TureviaIcon.Success to colors.success
        Sending.Failed -> TureviaIcon.Error to colors.danger
        else -> TureviaIcon.File to colors.muted
    }
    val small = MaterialTheme.typography.bodySmall
    Column(Modifier.fillMaxWidth()) {
        Row(horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap), verticalAlignment = Alignment.CenterVertically) {
            Row(
                Modifier.weight(1f).clearAndSetSemantics {
                    contentDescription = "${file.name}, ${file.size}, ${file.told}"
                    // Gönderilemeyen dosyayı ekran okuyucu kendiliğinden söyler.
                    // The screen reader says a file that could not be sent by itself.
                    if (failed) liveRegion = LiveRegionMode.Polite
                },
                Arrangement.spacedBy(TureviaSize.gap),
                Alignment.CenterVertically,
            ) {
                TureviaIcon(icon, color = tone)
                Column(Modifier.weight(1f)) {
                    Text(file.name, maxLines = 1, overflow = TextOverflow.MiddleEllipsis)
                    Text("${file.size} · ${file.told}", color = if (failed) colors.danger else colors.muted, style = small)
                }
            }
            if (failed) {
                val label = "${words.retry}: ${file.name}"
                TureviaIconButton(TureviaIcon.Refresh, label, enabled = !locked) { onRetry(file.id) }
            }
            TureviaIconButton(TureviaIcon.Close, "${words.remove}: ${file.name}", enabled = !locked) { onRemove(file.id) }
        }
        (file.state as? Sending.Going)?.let { going ->
            LinearProgressIndicator(
                { going.percent / 100f },
                // Yüzde, dosyanın kendi satırında okunur.
                // The percentage is read in the file's own row.
                Modifier.fillMaxWidth().clearAndSetSemantics {},
                trackColor = colors.line,
            )
        }
    }
}

private fun types(kinds: List<String>): Array<String> {
    val known = kinds.map { MimeTypeMap.getSingleton().getMimeTypeFromExtension(it) }
    // Telefonun tanımadığı bir uzantı varsa pencere bütün dosyaları gösterir; kuralı form denetler.
    // If the phone does not know one of the extensions, the window shows all files; the form checks
    // the rule.
    return if (known.isEmpty() || null in known) arrayOf("*/*") else known.filterNotNull().distinct().toTypedArray()
}

private fun about(context: Context, uri: Uri): TureviaPicked? {
    val columns = arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE)
    return context.contentResolver.query(uri, columns, null, null, null)?.use {
        if (!it.moveToFirst()) return null
        TureviaPicked(uri, it.getString(0) ?: return null, if (it.isNull(1)) 0 else it.getLong(1))
    }
}
