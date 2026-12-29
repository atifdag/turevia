package io.github.atifdag.turevia

import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.SheetValue
import androidx.compose.material3.Text
import androidx.compose.material3.rememberBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import kotlinx.coroutines.launch

/**
 * Alttan açılan pencere; içindekiler ekranın dilinde ve yönündedir.
 * A window that opens from the bottom; its content is in the language and direction of the screen.
 *
 * @param onClose pencere kapanınca çalışır.
 * Runs when the window closes.
 * @param content verilen iş pencereyi aşağı kaydırarak kapatır.
 * The action given slides the window down and closes it.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun Sheet(title: String, onClose: () -> Unit, content: @Composable (hide: () -> Unit) -> Unit) {
    // Pencere yarım açılmaz.
    // The window does not open halfway.
    val state = rememberBottomSheetState(SheetValue.Hidden, setOf(SheetValue.Hidden, SheetValue.Expanded))
    val scope = rememberCoroutineScope()
    val language = Turevia.language
    ModalBottomSheet(
        onDismissRequest = onClose,
        // Ekran okuyucu açılan pencereyi adıyla söyler.
        // The screen reader says the window that opens by its name.
        modifier = Modifier.semantics { paneTitle = title },
        sheetState = state,
        dragHandle = { InLanguage(language) { BottomSheetDefaults.DragHandle() } },
    ) {
        InLanguage(language) {
            content { scope.launch { state.hide() }.invokeOnCompletion { onClose() } }
        }
    }
}

@Composable
internal fun SheetTitle(title: String, modifier: Modifier = Modifier) =
    Text(title, modifier.semantics { heading() }, style = MaterialTheme.typography.titleLarge)
