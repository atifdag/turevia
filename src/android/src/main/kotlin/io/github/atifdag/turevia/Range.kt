package io.github.atifdag.turevia

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.SliderState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import kotlin.math.roundToLong

/**
 * Sürgü; değeri yanında yazar.
 * Slider; its value is written next to it.
 *
 * @param unit değerin birimi.
 * The unit of the value.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TureviaRange(
    naming: TureviaNaming,
    value: Long,
    range: LongRange,
    modifier: Modifier = Modifier,
    step: Long = 1,
    unit: String? = null,
    onSlide: (Long) -> Unit,
) = Headed(naming, modifier) {
    val title = naming.title
    val number = formatNumber(value, 0u, Turevia.language)
    val told = if (unit == null) number else "$number $unit"
    val state = remember(range, step) {
        val stops = ((range.last - range.first) / step - 1).coerceIn(0, 1000).toInt()
        SliderState(value.toFloat(), stops, range.first.toFloat()..range.last.toFloat())
    }
    state.value = value.toFloat()
    Row(horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap * 2), verticalAlignment = Alignment.CenterVertically) {
        Slider(
            state,
            { onSlide(it.roundToLong()) },
            Modifier.weight(1f).semantics {
                contentDescription = title
                stateDescription = told
            },
            !naming.locked,
            track = { SliderDefaults.Track(it, enabled = !naming.locked, drawTick = { _, _ -> }) },
        )
        Text(told)
    }
}
