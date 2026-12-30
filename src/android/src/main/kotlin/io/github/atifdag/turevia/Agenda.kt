package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import kotlin.math.abs
import kotlin.math.min

private const val DAYS = 7
private const val LANES = 3

/**
 * Olayların yazıyla çizildiği en dar yer.
 * The narrowest place where the events are drawn with their texts.
 */
private val WRITTEN = 640.dp

/**
 * Olay takvimi. Yana kaydırmak ayı değiştirir. Dar ekranda olaylar çizgiye iner ve seçili günün
 * olayları takvimin altında yazar; geniş ekranda güne basınca pencerede açılır.
 * Event calendar. Swiping sideways changes the month. On a narrow screen the events shrink to lines
 * and those of the chosen day are written below the calendar; on a wide screen they open in a window
 * when the day is pressed.
 *
 * @param onOpen basılan olayın kısa adını alır.
 * Takes the short name of the pressed event.
 */
@Composable
fun TureviaAgendaView(
    agenda: TureviaScreen<PhoneAgenda>,
    today: Day,
    modifier: Modifier = Modifier,
    onOpen: ((String) -> Unit)? = null,
) = BoxWithConstraints(modifier.fillMaxWidth()) {
    val written = maxWidth >= WRITTEN
    val month = agenda.seen(today) { month(it, today) }
    val words = Turevia.words
    var open by rememberSaveable { mutableStateOf(false) }
    val choose = { day: Day ->
        agenda.change { go(day) }
        open = written
    }
    val rtl = Turevia.language.rightToLeft
    Column(verticalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                month.title,
                Modifier.weight(1f).semantics {
                    heading()
                    liveRegion = LiveRegionMode.Polite
                },
                style = MaterialTheme.typography.titleLarge,
            )
            TureviaIconButton(TureviaIcon.ChevronStart, words.previousMonth) { agenda.change { turn(-1) } }
            TureviaButton(words.today, kind = TureviaButtonKind.Quiet) { agenda.change { go(today) } }
            TureviaIconButton(TureviaIcon.ChevronEnd, words.nextMonth) { agenda.change { turn(1) } }
        }
        Column(
            Modifier.panel().clip(RoundedCornerShape(TureviaSize.panelRadius)).swipes { forward ->
                agenda.change { turn(if (forward != rtl) 1 else -1) }
            },
        ) {
            // Günün tam adını hücresi okur.
            // The full name of the day is read by its cell.
            Row(Modifier.clearAndSetSemantics {}.padding(vertical = TureviaSize.gap)) {
                for (name in month.weekdays) {
                    Text(
                        name,
                        Modifier.weight(1f),
                        color = Turevia.colors.muted,
                        textAlign = TextAlign.Center,
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
            for (week in month.weeks) {
                TureviaSeparator()
                Week(week, written, choose)
            }
        }
        if (!written) {
            Text(month.day, Modifier.semantics { heading() }, style = MaterialTheme.typography.titleMedium)
            Events(month.events, onOpen)
        }
    }
    if (written && open) {
        TureviaDialog(month.day, { open = false }) { Events(month.events, onOpen) }
    }
}

/**
 * Parmağın yana kaydırılmasını bildirir; sola kaydırmak `true` verir.
 * Tells about a sideways swipe of the finger; swiping to the left gives `true`.
 */
private fun Modifier.swipes(act: (Boolean) -> Unit) = pointerInput(act) {
    var gone = 0f
    val far = TureviaSize.touch.toPx()
    detectHorizontalDragGestures({ gone = 0f }, { if (abs(gone) > far) act(gone < 0) }) { change, by ->
        change.consume()
        gone += by
    }
}

@Composable
private fun Week(week: AgendaWeek, written: Boolean, choose: (Day) -> Unit) {
    val lane = if (written) 22.dp else 6.dp
    Layout({
        for (day in week.days) DayCell(day, written) { choose(day.day) }
        for (strip in week.strips) Strip(strip, written)
    }) { parts, limits ->
        val head = (TureviaSize.gap * 5).roundToPx()
        val room = lane.roundToPx()
        val foot = if (written) 20.dp.roundToPx() else TureviaSize.gap.roundToPx()
        val high = head + room * LANES + foot
        val edge = { at: Int -> limits.maxWidth * at / DAYS }
        val days = parts.take(DAYS).mapIndexed { at, one ->
            one.measure(Constraints.fixed(edge(at + 1) - edge(at), high))
        }
        val strips = parts.drop(DAYS).mapIndexed { at, one ->
            val strip = week.strips[at]
            val wide = edge(strip.to + 1) - edge(strip.from)
            one.measure(Constraints.fixed(wide, room)) to strip
        }
        layout(limits.maxWidth, high) {
            days.forEachIndexed { at, one -> one.placeRelative(edge(at), 0) }
            for ((one, strip) in strips) one.placeRelative(edge(strip.from), head + room * strip.lane)
        }
    }
}

@Composable
private fun DayCell(day: AgendaDay, written: Boolean, choose: () -> Unit) {
    val colors = Turevia.colors
    val source = remember { MutableInteractionSource() }
    val ink = when {
        day.today -> colors.onAccent
        day.inside -> colors.text
        else -> colors.muted
    }
    Column(
        Modifier
            .focusRing(keyboardFocus(source), TureviaSize.itemRadius, inside = true)
            .background(if (day.chosen) colors.selected else Color.Transparent)
            .selectable(day.chosen, source, null, role = Role.Button, onClick = choose)
            .clearAndSetSemantics {
                contentDescription = day.told
                selected = day.chosen
                role = Role.Button
                onClick { choose(); true }
            }
            .padding(top = TureviaSize.gap / 2),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(
            Modifier.size(28.dp).background(if (day.today) colors.accent else Color.Transparent, CircleShape),
            Alignment.Center,
        ) {
            val weight = if (day.today || day.chosen) FontWeight.SemiBold else FontWeight.Normal
            Text("${day.day.day}", color = ink, fontWeight = weight)
        }
        if (written && day.more != null) {
            Spacer(Modifier.weight(1f))
            Text(day.more, color = colors.muted, maxLines = 1, style = MaterialTheme.typography.labelSmall)
        }
    }
}

@Composable
private fun Strip(strip: AgendaStrip, written: Boolean) {
    val color = Turevia.series[strip.color]
    val round = TureviaSize.smallRadius
    val (start, end) = (if (strip.starts) 2.dp else 0.dp) to (if (strip.ends) 2.dp else 0.dp)
    val shape = RoundedCornerShape(
        topStart = if (strip.starts) round else 0.dp,
        bottomStart = if (strip.starts) round else 0.dp,
        topEnd = if (strip.ends) round else 0.dp,
        bottomEnd = if (strip.ends) round else 0.dp,
    )
    val ground = if (written) Turevia.colors.surface.mix(color, TINT) else color
    Box(
        Modifier
            .clearAndSetSemantics {}
            .padding(start = start, end = end, bottom = 2.dp)
            .fillMaxSize()
            .clip(shape)
            .background(ground),
    ) {
        if (!written) return@Box
        if (strip.starts) Box(Modifier.fillMaxHeight().width(3.dp).background(color))
        Text(
            listOfNotNull(strip.time, strip.title).joinToString(" "),
            Modifier.align(Alignment.CenterStart).padding(horizontal = 6.dp),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            style = MaterialTheme.typography.labelSmall,
        )
    }
}

@Composable
private fun Events(events: List<AgendaEvent>, onOpen: ((String) -> Unit)?) {
    if (events.isEmpty()) return TureviaEmpty(Turevia.words.noEvents, icon = TureviaIcon.Calendar)
    Column(verticalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
        for (event in events) {
            val source = remember(event.id) { MutableInteractionSource() }
            val press = if (onOpen == null) {
                Modifier.semantics(mergeDescendants = true) {}
            } else {
                Modifier.clickable(source, null, role = Role.Button) { onOpen(event.id) }
            }
            Row(
                Modifier
                    .focusRing(keyboardFocus(source), TureviaSize.panelRadius)
                    .panel()
                    .then(press)
                    .height(IntrinsicSize.Min)
                    .heightIn(min = TureviaSize.touch)
                    .padding(TureviaSize.gap * 1.5f),
                Arrangement.spacedBy(TureviaSize.gap * 1.5f),
            ) {
                val bar = Modifier.fillMaxHeight().width(4.dp)
                Box(bar.background(Turevia.series[event.color], RoundedCornerShape(TureviaSize.smallRadius)))
                Column {
                    Text(event.title, fontWeight = FontWeight.SemiBold)
                    Text(event.`when`, color = Turevia.colors.muted, style = MaterialTheme.typography.bodySmall)
                }
            }
        }
    }
}
