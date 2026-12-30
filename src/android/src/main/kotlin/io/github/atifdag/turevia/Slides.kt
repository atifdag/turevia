package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch

/**
 * Kayan kartlar. Parmakla, düğmelerle ve noktalarla gezilir; kendiliğinden ilerlemez. İlk ve son
 * kartta durur.
 * Sliding cards. They are gone through with the finger, the buttons and the dots; they do not move on
 * by themselves. They stop at the first and the last card.
 *
 * @param label ekran okuyucuda okunan adı.
 * Its name read by the screen reader.
 */
@Composable
fun TureviaSlides(label: String, count: Int, modifier: Modifier = Modifier, slide: @Composable (Int) -> Unit) {
    val state = rememberPagerState { count }
    val scope = rememberCoroutineScope()
    val words = Turevia.words
    val go = { at: Int -> scope.launch { state.animateScrollToPage(at) }; Unit }
    Column(
        modifier.fillMaxWidth().semantics { contentDescription = label },
        Arrangement.spacedBy(TureviaSize.gap),
        Alignment.CenterHorizontally,
    ) {
        HorizontalPager(state, pageSpacing = TureviaSize.gap * 2, verticalAlignment = Alignment.Top) { at ->
            val name = filled(words.slide, "at" to at + 1, "count" to count)
            Box(Modifier.fillMaxWidth().semantics { paneTitle = name }) { slide(at) }
        }
        if (count < 2) return@Column
        FlowRow(itemVerticalAlignment = Alignment.CenterVertically) {
            val now = state.currentPage
            TureviaIconButton(TureviaIcon.ChevronStart, words.previous, enabled = now > 0) { go(now - 1) }
            for (at in 0 until count) {
                val name = filled(words.slide, "at" to at + 1, "count" to count)
                val source = remember { MutableInteractionSource() }
                Box(
                    Modifier
                        .size(width = 32.dp, height = TureviaSize.touch)
                        .focusRing(keyboardFocus(source), TureviaSize.itemRadius, inside = true)
                        .selectable(at == now, source, null, role = Role.Tab) { go(at) }
                        .semantics { contentDescription = name },
                    Alignment.Center,
                ) {
                    val color = if (at == now) Turevia.colors.accent else Turevia.colors.control
                    Box(Modifier.size(if (at == now) 10.dp else 8.dp).background(color, CircleShape))
                }
            }
            TureviaIconButton(TureviaIcon.ChevronEnd, words.next, enabled = now < count - 1) { go(now + 1) }
        }
    }
}
