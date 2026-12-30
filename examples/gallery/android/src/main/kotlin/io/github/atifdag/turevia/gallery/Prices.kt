package io.github.atifdag.turevia.gallery

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaExport
import io.github.atifdag.turevia.TureviaSheetView
import io.github.atifdag.turevia.rememberTureviaSheet
import kotlinx.coroutines.delay

/**
 * Hücre hücre düzenlenen fiyat listesi. Kaydetmek taklittir.
 * The price list edited cell by cell. Saving is imitated.
 */
@Composable
internal fun Prices(texts: GalleryTexts) {
    val notices = Turevia.notices
    val sheet = rememberTureviaSheet(::priceSheet)
    var saving by remember { mutableStateOf(false) }
    if (saving) {
        LaunchedEffect(Unit) {
            delay(800)
            sheet.change { keepPrices(this) }
            saving = false
            notices.show(texts.noticeSaved)
        }
    }
    Heading(texts.prices)
    TureviaSheetView(
        texts.prices,
        sheet,
        busy = saving,
        tools = { TureviaExport { sheet.core.report(texts.prices) } },
    ) { saving = true }
}
