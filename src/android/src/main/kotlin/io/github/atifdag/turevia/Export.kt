package io.github.atifdag.turevia

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.ContentResolver
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.print.PrintAttributes
import android.print.PrintManager
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContract
import androidx.compose.foundation.clickable
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * “Dışa aktar” düğmesi; Excel ve PDF seçeneklerini açar. Dosyanın yerini telefonun kendi penceresi
 * sorar, PDF telefonun yazdırma penceresinden saklanır.
 * The “Export” button; it opens the Excel and PDF options. The phone's own window asks where the file
 * goes, and the PDF is stored from the phone's print window.
 *
 * @param report raporu verir; dışa aktarılacağı anda çağrılır.
 * Gives the report; it is called at the moment of exporting.
 */
@Composable
fun TureviaExport(modifier: Modifier = Modifier, report: () -> PhoneReport) = Exporting(modifier) { report() }

/**
 * Tablonun “Dışa aktar” düğmesi. Filtreden geçen bütün kayıtlar girer; kayıtlar sunucudaysa bölüm
 * bölüm istenir ve o sırada düğmeye basılamaz. Yapılamazsa veya kayıtlar sınırı aşarsa bildirim
 * gösterir.
 * The “Export” button of a table. All records that pass the filters go in; if they are on a server
 * they are asked for part by part and the button cannot be pressed meanwhile. If that cannot be done,
 * or if there are more records than the limit, it shows a notice.
 *
 * @param title raporun adı; dosyanın adı da bundan gelir.
 * The name of the report; the name of the file comes from it too.
 * @param most sunucudan en çok aktarılacak kayıt sayısı.
 * The largest number of records to export from the server.
 */
@Composable
fun TureviaExport(title: String, table: TureviaTable, modifier: Modifier = Modifier, most: Int = 50_000) {
    val notices = Turevia.notices
    val language = Turevia.language
    Exporting(modifier) {
        val whole = withContext(Dispatchers.IO) { table.core.wholeReport(title, most.toUInt()) }
        whole.fault?.let { notices.show(it, language) }
        whole.note?.let { notices.show(it, TureviaTone.Warning) }
        whole.report
    }
}

/**
 * @param make raporu kurar; yapılamadıysa nedenini gösterip `null` döner.
 * Builds the report; if it could not, it shows the reason and returns `null`.
 */
@Composable
private fun Exporting(modifier: Modifier, make: suspend () -> PhoneReport?) {
    val words = Turevia.words
    val notices = Turevia.notices
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var open by rememberSaveable { mutableStateOf(false) }
    var busy by remember { mutableStateOf(false) }
    // Dosyanın yeri sorulurken rapor bellekte tutulur. Telefon uygulamayı o sırada kapattıysa
    // yeniden kurulur.
    // The report is kept in memory while the place of the file is asked. If the phone closed the app
    // meanwhile, it is built again.
    var kept by remember { mutableStateOf<PhoneReport?>(null) }
    // Yazdırma penceresi kapanana kadar sayfa bellekte tutulur.
    // The page is kept in memory until the print window closes.
    var printed by remember { mutableStateOf<WebView?>(null) }
    val fail = { notices.show(words.fileNotSaved, TureviaTone.Danger) }
    val place = rememberLauncherForActivityResult(NewFile) { uri ->
        val ready = kept.also { kept = null }
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            val bytes = (ready ?: make())?.excel ?: return@launch
            val saved = withContext(Dispatchers.IO) { context.contentResolver.write(uri, bytes) }
            if (saved) notices.show(words.fileSaved) else fail()
        }
    }
    TureviaIconButton(TureviaIcon.Download, words.export, modifier, enabled = !busy) { open = true }
    if (!open) return
    ListSheet(words.export, { open = false }) { hide ->
        val row = @Composable { name: String, act: (PhoneReport) -> Unit ->
            Option(
                Modifier.clickable(role = Role.Button) {
                    hide()
                    busy = true
                    scope.launch {
                        try {
                            make()?.let(act)
                        } finally {
                            busy = false
                        }
                    }
                },
            ) { Text(name) }
        }
        row(words.exportExcel) { report ->
            kept = report
            try {
                place.launch(report)
            } catch (_: ActivityNotFoundException) {
                kept = null
                fail()
            }
        }
        row(words.exportPdf) { report -> printed = print(context, report) }
    }
}

private fun print(context: Context, report: PhoneReport) = WebView(context).apply {
    webViewClient = object : WebViewClient() {
        override fun onPageFinished(view: WebView, url: String?) {
            val printer = context.getSystemService(PrintManager::class.java)
            printer.print(report.title, view.createPrintDocumentAdapter(report.title), PrintAttributes.Builder().build())
        }
    }
    loadDataWithBaseURL(null, report.page, "text/html", "utf-8", null)
}

/**
 * Yazılabildiyse doğru döner. Yazılamayan dosya silinmez; kullanıcı var olan bir dosyanın üstüne
 * yazmayı seçmiş olabilir.
 * Returns true if it could be written. A file that could not be written is not deleted; the user may
 * have chosen to write over an existing one.
 */
private fun ContentResolver.write(place: Uri, bytes: ByteArray): Boolean = try {
    openOutputStream(place, "wt")?.use { it.write(bytes) } != null
} catch (_: IOException) {
    false
} catch (_: SecurityException) {
    false
}

/**
 * Telefonun, dosyanın adını ve yerini soran penceresi.
 * The phone's window that asks for the name and the place of the file.
 */
private object NewFile : ActivityResultContract<PhoneReport, Uri?>() {
    override fun createIntent(context: Context, input: PhoneReport): Intent =
        Intent(Intent.ACTION_CREATE_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType(input.mediaType)
            .putExtra(Intent.EXTRA_TITLE, input.fileName)

    override fun parseResult(resultCode: Int, intent: Intent?): Uri? =
        intent?.data.takeIf { resultCode == Activity.RESULT_OK }
}
