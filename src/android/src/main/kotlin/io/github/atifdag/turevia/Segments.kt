package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.focusable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp

/**
 * Şeritteki yazı renginin payı.
 * The share of the text color in the strip.
 */
private const val STRIP = 0.08f

/**
 * Yan yana duran, biri hep seçili olan seçenekler. Klavye odağı grupta bir kez durur, ok tuşları
 * seçer.
 * Options side by side, one of which is always selected. The keyboard focus stops once in the group
 * and the arrow keys select.
 *
 * @param label ekran okuyucuda okunan adı.
 * The name read by the screen reader.
 * @param options değerler ve yazıları.
 * The values and their texts.
 */
@Composable
fun <T> TureviaSegments(
    label: String,
    options: List<Pair<T, String>>,
    selected: T,
    modifier: Modifier = Modifier,
    onSelect: (T) -> Unit,
) {
    val colors = Turevia.colors
    val rightToLeft = Turevia.language.rightToLeft
    val source = remember { MutableInteractionSource() }
    val shape = RoundedCornerShape(TureviaSize.controlRadius)
    val now = options.indexOfFirst { it.first == selected }

    FlowRow(
        modifier
            .focusRing(keyboardFocus(source), TureviaSize.controlRadius)
            .background(colors.surface.mix(colors.text, STRIP), shape)
            .padding(1.dp)
            .semantics {
                contentDescription = label
                options.getOrNull(now)?.let { stateDescription = it.second }
            }
            .selectableGroup()
            .arrows(rightToLeft) { step ->
                if (options.isNotEmpty()) {
                    onSelect(options[(now.coerceAtLeast(0) + step).mod(options.size)].first)
                }
            }
            .focusable(interactionSource = source),
    ) {
        for ((value, text) in options) Segment(text, value == selected) { onSelect(value) }
    }
}

@Composable
private fun Segment(text: String, selected: Boolean, onSelect: () -> Unit) {
    val colors = Turevia.colors
    val source = remember { MutableInteractionSource() }
    val hovered by source.collectIsHoveredAsState()
    val ground = when {
        selected -> colors.surface
        hovered -> colors.surface.mix(colors.text, STRIP + HOVER)
        else -> colors.surface.mix(colors.text, STRIP)
    }
    val shape = RoundedCornerShape(TureviaSize.controlRadius - 3.dp)
    Box(
        Modifier
            .focusProperties { canFocus = false }
            .selectable(selected, source, indication = null, role = Role.RadioButton, onClick = onSelect)
            .padding(2.dp)
            // Seçili olan yalnız renkle değil, şeritten kabarık durmasıyla da belli olur.
            // The selected one is told apart not only by color but also by standing out of the
            // strip.
            .shadow(if (selected) 2.dp else 0.dp, shape)
            .background(ground, shape)
            .border(1.dp, if (selected) colors.line else ground, shape)
            .sizeIn(minWidth = TureviaSize.touch, minHeight = TureviaSize.touch)
            .padding(horizontal = TureviaSize.gap * 1.5f, vertical = TureviaSize.gap),
        Alignment.Center,
    ) { Text(text, color = if (selected) colors.accent else colors.muted) }
}

/**
 * Tek durakta gezilen grubun ok tuşları.
 * The arrow keys of a group that is a single stop.
 */
internal fun Modifier.arrows(rightToLeft: Boolean, move: (Int) -> Unit) = onKeyEvent {
    val step = step(it.key, rightToLeft) ?: return@onKeyEvent false
    if (it.type == KeyEventType.KeyDown) move(step)
    true
}

/**
 * Ok tuşunun kaç seçenek ilerlettiği. Sağdan sola dilde sağ ve sol yer değiştirir.
 * How many options an arrow key moves. In a right-to-left language right and left change places.
 */
private fun step(key: Key, rightToLeft: Boolean): Int? = when (key) {
    Key.DirectionDown -> 1
    Key.DirectionUp -> -1
    Key.DirectionRight -> if (rightToLeft) -1 else 1
    Key.DirectionLeft -> if (rightToLeft) 1 else -1
    else -> null
}
