package io.github.atifdag.turevia

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

/**
 * Kutunun etiketi, açıklaması ve hatası.
 * The label, the explanation and the error of a box.
 *
 * @param help kutunun altında yazan açıklama; hata onun yerini alır.
 * The explanation below the box; an error takes its place.
 * @param required yanlış verilirse etiketin yanında “isteğe bağlı” yazar.
 * If false is given, “optional” is written next to the label.
 * @param locked kayıt sürerken doğru verilir; kutu değişmez.
 * Given as true while saving; the box does not change.
 */
@Immutable
data class TureviaNaming(
    val label: String,
    val help: String? = null,
    val error: String? = null,
    val required: Boolean = true,
    val locked: Boolean = false,
)

internal val TureviaNaming.title: String
    @Composable get() = if (required) label else "$label (${Turevia.words.optional})"

/**
 * Hatayı ekran okuyucuya kutunun kendi hatası olarak verir.
 * Gives the error to the screen reader as the box's own error.
 */
internal fun Modifier.telling(naming: TureviaNaming) = semantics { naming.error?.let { error(it) } }

/**
 * Açıklama veya hata. Yeri hep durur; hata çıkınca alttaki kutu kaymaz.
 * The explanation or the error. Its place is always kept; the box below does not move when an error
 * appears.
 */
@Composable
internal fun Note(naming: TureviaNaming, modifier: Modifier = Modifier) {
    val colors = Turevia.colors
    val text = naming.error ?: naming.help.orEmpty()
    // Boş satır yalnız yer tutar; ekran okuyucu orada durmaz.
    // An empty line only keeps the place; the screen reader does not stop there.
    val told = if (text.isEmpty()) Modifier.clearAndSetSemantics {} else Modifier
    Text(
        text,
        modifier.fillMaxWidth().then(told),
        color = if (naming.error == null) colors.muted else colors.danger,
        style = MaterialTheme.typography.bodySmall,
    )
}

/**
 * Kutusu olmayan parçanın çerçevesi: etiket üstte, açıklama veya hata altta durur.
 * The frame of a part without a box: the label is above, the explanation or the error is below.
 */
@Composable
internal fun Headed(naming: TureviaNaming, modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) =
    Column(modifier.fillMaxWidth(), Arrangement.spacedBy(TureviaSize.gap / 2)) {
        val colors = Turevia.colors
        Text(
            naming.title,
            color = if (naming.error == null) colors.muted else colors.danger,
            style = MaterialTheme.typography.bodySmall,
        )
        content()
        // Odağın yerini değiştirmeden çıkan hatayı ekran okuyucu kendiliğinden okur.
        // The screen reader reads by itself an error that appears without moving the focus.
        val spoken = if (naming.error == null) Modifier else Modifier.semantics { liveRegion = LiveRegionMode.Polite }
        Note(naming, spoken.heightIn(min = 18.dp))
    }
