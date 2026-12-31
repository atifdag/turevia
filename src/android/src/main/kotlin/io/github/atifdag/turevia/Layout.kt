package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.animateScrollBy
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch

/**
 * Simge. Yanında yazı yoksa ekran okuyucu için [label] verilir.
 * Icon. If there is no text next to it, [label] is given for the screen reader.
 */
@Composable
fun TureviaIcon(
    icon: TureviaIcon,
    modifier: Modifier = Modifier,
    label: String? = null,
    color: Color = LocalContentColor.current,
    size: Dp = TureviaSize.icon,
) = Icon(remember(icon) { drawing(icon) }, label, modifier.size(size), color)

private fun drawing(icon: TureviaIcon) =
    ImageVector.Builder(icon.id, 24.dp, 24.dp, 24f, 24f, autoMirror = icon.turns).addPath(
        addPathNodes(icon.path),
        stroke = SolidColor(Color.Black),
        strokeLineWidth = TureviaIcon.STROKE,
        strokeLineCap = StrokeCap.Round,
        strokeLineJoin = StrokeJoin.Round,
    ).build()

/**
 * Kart. İçindekiler alt alta dizilir.
 * Card. Its content is stacked vertically.
 */
@Composable
fun TureviaCard(
    modifier: Modifier = Modifier,
    spacing: Dp = TureviaSize.gap,
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(modifier.panel().padding(TureviaSize.gap * 2), Arrangement.spacedBy(spacing), content = content)
}

/**
 * Kartın zemini ve kenarı.
 * The ground and the border of the card.
 */
@Composable
internal fun Modifier.panel(): Modifier {
    val colors = Turevia.colors
    val shape = RoundedCornerShape(TureviaSize.panelRadius)
    return fillMaxWidth().background(colors.surface, shape).border(1.dp, colors.line, shape)
}

/**
 * İnce ayırma çizgisi.
 * Thin dividing line.
 */
@Composable
fun TureviaSeparator(modifier: Modifier = Modifier) =
    HorizontalDivider(modifier, 1.dp, Turevia.colors.line)

/**
 * Dikey kaydırma alanı. Klavyeyle gelinince [label] okunur ve ok tuşları kaydırır. TalkBack açıkken
 * alan bir durak değildir: ekran boyunda bir durağa takılan sıra, içindekilerin bir kısmını atlar.
 * Vertical scroll area. When it is reached by keyboard, [label] is read and the arrow keys scroll it.
 * While TalkBack is on the area is not a stop: an order caught on a stop as tall as the screen skips
 * some of what is inside.
 */
@Composable
fun TureviaScroll(
    label: String,
    modifier: Modifier = Modifier,
    spacing: Dp = TureviaSize.gap,
    content: @Composable ColumnScope.() -> Unit,
) {
    val place = rememberScrollState()
    val scope = rememberCoroutineScope()
    val source = remember { MutableInteractionSource() }
    val focused by source.collectIsFocusedAsState()
    val read = screenReader()
    Column(
        modifier
            .focusRing(keyboardFocus(source), 0.dp, inside = true)
            .semantics { if (!read) contentDescription = label }
            .onKeyEvent {
                val way = when (it.key) {
                    Key.DirectionDown -> 1
                    Key.DirectionUp -> -1
                    else -> 0
                }
                // İçindeki bir parça odaktayken ok tuşları o parçanındır.
                // While a part inside has the focus, the arrow keys belong to that part.
                val own = focused && way != 0
                if (own && it.type == KeyEventType.KeyDown) {
                    scope.launch { place.animateScrollBy(way * place.viewportSize / 4f) }
                }
                own
            }
            .focusable(!read, source)
            .verticalScroll(place),
        Arrangement.spacedBy(spacing),
        content = content,
    )
}
