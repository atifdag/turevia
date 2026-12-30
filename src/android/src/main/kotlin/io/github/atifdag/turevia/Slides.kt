package io.github.atifdag.turevia

import android.animation.ValueAnimator
import android.view.accessibility.AccessibilityManager
import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlin.time.Duration
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/**
 * Kayan kartlar. Parmakla, düğmelerle ve noktalarla gezilir. İlk ve son kartta durur.
 * Sliding cards. They are gone through with the finger, the buttons and the dots. They stop at the
 * first and the last card.
 *
 * @param label ekran okuyucuda okunan adı.
 * Its name read by the screen reader.
 * @param beside doğruysa sığdığı kadar kart yan yana durur ve birlikte geçer.
 * If true, as many cards as fit stand side by side and move together.
 * @param every verilirse kartlar bu sürede bir kendiliğinden geçer; bir düğme durdurur.
 * If given, the cards move by themselves each time this much time has passed; a button stops them.
 */
@Composable
fun TureviaSlides(
    label: String,
    count: Int,
    modifier: Modifier = Modifier,
    beside: Boolean = false,
    every: Duration? = null,
    slide: @Composable (Int) -> Unit,
) = BoxWithConstraints(modifier.fillMaxWidth().semantics { contentDescription = label }) {
    val gap = TureviaSize.gap * 2
    val fits = if (beside) cardsBeside(count.toUInt(), maxWidth.value, gap.value).toInt() else 1
    val parts = (count + fits - 1) / fits
    // Telefon döndürülünce yan yana sığan sayı değişir; okunan kart yerinde kalır.
    // The number that fits changes when the phone is turned; the card being read stays.
    var card by rememberSaveable { mutableIntStateOf(0) }
    val state = rememberPagerState { parts }
    LaunchedEffect(fits) { state.scrollToPage((card / fits).coerceIn(0, maxOf(parts - 1, 0))) }
    LaunchedEffect(state.settledPage) { card = state.settledPage * fits }
    val scope = rememberCoroutineScope()
    val words = Turevia.words
    val go = { at: Int -> scope.launch { state.animateScrollToPage(at) }; Unit }
    val context = LocalContext.current
    var playing by remember {
        val reads = context.getSystemService(AccessibilityManager::class.java)?.isTouchExplorationEnabled == true
        mutableStateOf(every != null && ValueAnimator.areAnimatorsEnabled() && !reads)
    }
    var inside by remember { mutableStateOf(false) }
    if (every != null && playing && !inside && parts > 1 && !state.isScrollInProgress) {
        LaunchedEffect(state.settledPage, every, parts) {
            delay(every)
            go((state.settledPage + 1) % parts)
        }
    }
    Column(
        Modifier.fillMaxWidth().onFocusChanged { inside = it.hasFocus },
        Arrangement.spacedBy(TureviaSize.gap),
        Alignment.CenterHorizontally,
    ) {
        HorizontalPager(state, pageSpacing = gap, verticalAlignment = Alignment.Top) { part ->
            // Eksik kalan son bölüm, öncekilerle dolar.
            // The last part that is not full is filled with the ones before.
            val first = minOf(part * fits, maxOf(count - fits, 0))
            Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(gap)) {
                for (at in first until minOf(first + fits, count)) {
                    val name = filled(words.slide, "at" to at + 1, "count" to count)
                    Box(Modifier.weight(1f).semantics { paneTitle = name }) { slide(at) }
                }
            }
        }
        if (parts < 2) return@Column
        FlowRow(itemVerticalAlignment = Alignment.CenterVertically) {
            val now = state.currentPage
            if (every != null) {
                val icon = if (playing) TureviaIcon.Pause else TureviaIcon.Play
                TureviaIconButton(icon, if (playing) words.stopCards else words.playCards) { playing = !playing }
            }
            TureviaIconButton(TureviaIcon.ChevronStart, words.previous, enabled = now > 0) { go(now - 1) }
            for (at in 0 until parts) {
                val name = filled(words.slide, "at" to at * fits + 1, "count" to count)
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
            TureviaIconButton(TureviaIcon.ChevronEnd, words.next, enabled = now < parts - 1) { go(now + 1) }
        }
    }
}
