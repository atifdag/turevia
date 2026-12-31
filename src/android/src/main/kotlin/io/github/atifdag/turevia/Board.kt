package io.github.atifdag.turevia

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsDraggedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerInputChange
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.round
import kotlin.math.min
import kotlin.math.roundToInt
import kotlinx.coroutines.launch

private const val EDGE = 56

/**
 * Taşınan kartın bırakılacağı yer.
 * The place where the carried card will be dropped.
 */
private data class Landing(val column: String, val at: Int)

/**
 * Taşınan kart ve ekrandaki yerler.
 * The carried card and the places on the screen.
 */
private class Carrying {
    var field: LayoutCoordinates? = null
    val lanes = mutableMapOf<String, LayoutCoordinates>()
    val cards = mutableMapOf<String, LayoutCoordinates>()
    var finger = Offset.Zero
    var grab = Offset.Zero
    var held by mutableStateOf<BoardCard?>(null)
    var width by mutableIntStateOf(0)
    var place by mutableStateOf(Offset.Zero)
    var landing by mutableStateOf<Landing?>(null)

    fun lift(card: BoardCard, own: LayoutCoordinates, at: Offset) {
        grab = at
        width = own.size.width
        finger = own.localToWindow(at)
        held = card
    }

    /**
     * Parmağın altındaki sütunu ve sırayı bulur; pano kayınca yeniden sorulur.
     * Finds the column and the place under the finger; asked again when the board scrolls.
     */
    fun aim(columns: List<BoardColumn>) {
        val field = field?.takeIf { it.isAttached } ?: return
        val own = held ?: return
        place = field.windowToLocal(finger)
        val bounds = { one: LayoutCoordinates? ->
            one?.takeIf { it.isAttached }?.let { field.localBoundingBoxOf(it, false) }
        }
        val near = columns.minByOrNull { column ->
            bounds(lanes[column.id])?.let { maxOf(it.left - place.x, place.x - it.right, 0f) } ?: Float.MAX_VALUE
        } ?: return
        val others = near.cards.filter { it.id != own.id }
        val at = others.count { card -> bounds(cards[card.id])?.let { it.center.y < place.y } == true }
        landing = Landing(near.id, at)
    }

    fun drop() {
        held = null
        landing = null
    }
}

/**
 * İş panosu. Kart basılı tutulup sürüklenir; menüsü ve ekran okuyucunun işleri aynı taşımayı
 * sürüklemeden yapar. Dar ekranda sütunlar yana kayar ve yarım durmaz.
 * Task board. A card is held and dragged; its menu and the actions of the screen reader do the same
 * move without dragging. On a narrow screen the columns scroll sideways and do not stop halfway.
 *
 * @param label ekran okuyucuda okunan adı.
 * Its name read by the screen reader.
 * @param onAdd sütunun kısa adını alır; verilirse sütun başlığında ekleme düğmesi durur.
 * Takes the short name of the column; if given, there is an add button in the title of the column.
 * @param onOpen basılan kartın kısa adını alır.
 * Takes the short name of the pressed card.
 * @param onMove yeri değişen kartın kısa adını alır.
 * Takes the short name of the card whose place has changed.
 */
@Composable
fun TureviaBoardView(
    label: String,
    board: TureviaScreen<PhoneBoard>,
    modifier: Modifier = Modifier,
    onAdd: ((String) -> Unit)? = null,
    onOpen: ((String) -> Unit)? = null,
    onMove: (String) -> Unit = {},
) = BoxWithConstraints(modifier.fillMaxWidth().semantics { group(label) }) {
    val columns = board.seen { columns(it) }
    val now by rememberUpdatedState(columns)
    val carrying = remember { Carrying() }
    val sliding = rememberScrollState()
    var said by remember { mutableStateOf("") }
    val move = { card: BoardCard, act: PhoneBoard.() -> Boolean ->
        if (board.change(act)) {
            said = "${card.title}: ${board.core.placeText(card.id)}"
            onMove(card.id)
        }
    }

    // Telefonda yandaki sütunun kenarı görünür; geniş ekranda sığan sütunlar yeri paylaşır.
    // On a phone the edge of the next column is seen; on a wide screen the columns that fit share the
    // room.
    val gap = TureviaSize.gap * 1.5f
    val count = columns.size.coerceAtLeast(1)
    val share = (maxWidth - gap * (count - 1)) / count
    val width = if (share >= 240.dp) share else minOf(maxWidth * 0.86f, 320.dp)
    val step = with(LocalDensity.current) { (width + gap).toPx() }
    Settle(sliding, step, carrying)

    val follow = remember { BringIntoViewRequester() }
    val edge = with(LocalDensity.current) { EDGE.dp.toPx() }
    val held = carrying.held
    LaunchedEffect(held != null) {
        if (held == null) return@LaunchedEffect
        // Parmak kenarda dururken pano ve sayfa kaymayı sürdürür.
        // While the finger rests at the edge, the board and the page keep scrolling.
        launch {
            while (true) {
                withFrameNanos {}
                follow.bringIntoView(Rect(carrying.place, edge))
            }
        }
        while (true) {
            withFrameNanos {}
            carrying.aim(now)
        }
    }

    Box(
        Modifier
            .horizontalScroll(sliding)
            .bringIntoViewRequester(follow)
            .onPlaced { carrying.field = it },
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(gap)) {
            for (column in columns) {
                key(column.id) {
                    Lane(column, carrying, Modifier.width(width), onAdd) { card, at ->
                        val actions = moves(columns, column, card, at) { act -> move(card, act) }
                        Holding(carrying, card, { now }, { landing ->
                            move(card) { moveTo(card.id, landing.column, landing.at) }
                        }) { TaskFace(card, actions, onOpen?.let { { it(card.id) } }) }
                    }
                }
            }
        }
        if (held != null) {
            val density = LocalDensity.current
            Box(
                Modifier
                    .align(AbsoluteAlignment.TopLeft)
                    .absoluteOffset { (carrying.place - carrying.grab).round() }
                    .width(with(density) { carrying.width.toDp() })
                    .shadow(8.dp, RoundedCornerShape(TureviaSize.controlRadius))
                    .clearAndSetSemantics {},
            ) { TaskFace(held, emptyList(), null) }
        }
    }
    Spoken(said)
}

/**
 * Bırakılan pano, en yakın sütunun başında durur.
 * A board that is let go stops at the start of the nearest column.
 */
@Composable
private fun Settle(sliding: ScrollState, step: Float, carrying: Carrying) {
    val dragged by sliding.interactionSource.collectIsDraggedAsState()
    LaunchedEffect(dragged, sliding.isScrollInProgress, step) {
        val rests = !dragged && !sliding.isScrollInProgress && carrying.held == null
        if (!rests || sliding.value == sliding.maxValue) return@LaunchedEffect
        val target = ((sliding.value / step).roundToInt() * step).roundToInt()
        if (target != sliding.value) sliding.animateScrollTo(target)
    }
}

@Composable
private fun moves(
    columns: List<BoardColumn>,
    own: BoardColumn,
    card: BoardCard,
    at: Int,
    move: (PhoneBoard.() -> Boolean) -> Unit,
): List<TureviaMenuItem> {
    val words = Turevia.words
    val steps = listOf(
        TureviaMenuItem(words.moveUp, TureviaIcon.ArrowUp, enabled = at > 0) {
            move { step(card.id, BoardStep.UP) }
        },
        TureviaMenuItem(words.moveDown, TureviaIcon.ArrowDown, enabled = at < own.cards.lastIndex) {
            move { step(card.id, BoardStep.DOWN) }
        },
    )
    return steps + columns.filter { it.id != own.id }.mapIndexed { place, column ->
        TureviaMenuItem(filled(words.moveTo, "name" to column.title), separated = place == 0) {
            move { moveTo(card.id, column.id, 0) }
        }
    }
}

@Composable
private fun Lane(
    column: BoardColumn,
    carrying: Carrying,
    modifier: Modifier,
    onAdd: ((String) -> Unit)?,
    card: @Composable (BoardCard, Int) -> Unit,
) {
    val colors = Turevia.colors
    DisposableEffect(column.id) { onDispose { carrying.lanes.remove(column.id) } }
    Column(
        modifier
            .onPlaced { carrying.lanes[column.id] = it }
            // Sütunun kartları yandaki sütuna geçmeden okunur.
            // The cards of the column are read before going to the column beside it.
            .semantics { isTraversalGroup = true }
            .background(colors.surface.mix(colors.text, 0.06f), RoundedCornerShape(TureviaSize.panelRadius))
            .padding(TureviaSize.gap),
        Arrangement.spacedBy(TureviaSize.gap),
    ) {
        Row(
            Modifier.fillMaxWidth().heightIn(min = TureviaSize.touch).padding(start = TureviaSize.gap),
            Arrangement.spacedBy(TureviaSize.gap),
            Alignment.CenterVertically,
        ) {
            Text(column.title, Modifier.semantics { heading() }, fontWeight = FontWeight.SemiBold)
            Text("${column.cards.size}", Modifier.weight(1f), color = colors.muted)
            if (onAdd != null) {
                val name = "${column.title}: ${Turevia.words.add}"
                TureviaIconButton(TureviaIcon.Add, name) { onAdd(column.id) }
            }
        }
        val landing = carrying.landing?.takeIf { it.column == column.id }
        var place = 0
        column.cards.forEachIndexed { at, one ->
            // Kaldırılan kart aynı yerde çizilir; yeniden kurulursa parmağı izleyemez.
            // The lifted card is drawn at the same place; built again it could not follow the finger.
            val lifted = one.id == carrying.held?.id
            if (!lifted && landing?.at == place) Mark()
            if (!lifted) place++
            key(one.id) { card(one, at) }
        }
        if (landing != null && landing.at >= place) Mark()
        // Boş sütun da kartı alacak kadar yer tutar.
        // An empty column takes enough room to receive a card too.
        if (column.cards.isEmpty()) Spacer(Modifier.height(TureviaSize.touch))
    }
}

@Composable
private fun Mark() = Box(
    Modifier.fillMaxWidth().height(3.dp).background(Turevia.colors.accent, RoundedCornerShape(TureviaSize.smallRadius)),
)

/**
 * Kartı basılı tutunca kaldırır ve parmakla taşır.
 * Lifts the card when it is held and carries it with the finger.
 */
@Composable
private fun Holding(
    carrying: Carrying,
    card: BoardCard,
    columns: () -> List<BoardColumn>,
    onDrop: (Landing) -> Unit,
    content: @Composable () -> Unit,
) {
    val haptic = LocalHapticFeedback.current
    val drop by rememberUpdatedState(onDrop)
    val now by rememberUpdatedState(card)
    DisposableEffect(card.id) { onDispose { carrying.cards.remove(card.id) } }
    Box(
        Modifier
            .onPlaced { carrying.cards[card.id] = it }
            .alpha(if (carrying.held?.id == card.id) 0.4f else 1f)
            .pointerInput(card.id) {
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
                    if (!rests(down)) return@awaitEachGesture
                    val own = carrying.cards[card.id]?.takeIf { it.isAttached } ?: return@awaitEachGesture
                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                    carrying.lift(now, own, down.position)
                    try {
                        // Olaylar buradan sonra karta ve sayfaya gitmez; parmak kalkınca kart açılmaz.
                        // After this the events do not go to the card or the page; the card does not
                        // open when the finger is lifted.
                        while (true) {
                            val event = awaitPointerEvent(PointerEventPass.Initial)
                            event.changes.forEach { it.consume() }
                            val finger = event.changes.firstOrNull { it.id == down.id } ?: break
                            carrying.finger = own.localToWindow(finger.position)
                            carrying.aim(columns())
                            if (!finger.pressed) {
                                carrying.landing?.let { drop(it) }
                                break
                            }
                        }
                    } finally {
                        carrying.drop()
                    }
                }
            },
    ) { content() }
}

/**
 * Parmak yerinden oynamadan basılı tutuluyor mu?
 * Is the finger held without moving from its place?
 */
private suspend fun AwaitPointerEventScope.rests(down: PointerInputChange): Boolean {
    val left = withTimeoutOrNull(viewConfiguration.longPressTimeoutMillis) {
        while (true) {
            val event = awaitPointerEvent(PointerEventPass.Initial)
            val own = event.changes.firstOrNull { it.id == down.id }
            val far = own != null && (own.position - down.position).getDistance() > viewConfiguration.touchSlop
            if (own == null || !own.pressed || far) break
        }
    }
    return left == null
}

@Composable
private fun TaskFace(card: BoardCard, actions: List<TureviaMenuItem>, onOpen: (() -> Unit)?) {
    val colors = Turevia.colors
    val source = remember { MutableInteractionSource() }
    val shape = RoundedCornerShape(TureviaSize.controlRadius)
    val tight = Arrangement.spacedBy(TureviaSize.gap)
    Box(
        Modifier
            .fillMaxWidth()
            .focusRing(keyboardFocus(source), TureviaSize.controlRadius)
            .background(colors.surface, shape)
            .border(1.dp, colors.line, shape),
    ) {
        Column(
            Modifier
                .fillMaxWidth()
                .clickable(source, null, enabled = onOpen != null, role = Role.Button) { onOpen?.invoke() }
                .clearAndSetSemantics {
                    contentDescription = card.told
                    if (onOpen != null) {
                        role = Role.Button
                        onClick { onOpen(); true }
                    }
                    customActions = actions.filter { it.enabled }.map { item ->
                        CustomAccessibilityAction(item.label) { item.onPress(); true }
                    }
                }
                .padding(TureviaSize.gap * 1.5f),
            tight,
        ) {
            // Sondaki boşluk menü düğmesinin yeridir.
            // The space at the end is the place of the menu button.
            Row(Modifier.padding(end = TureviaSize.touch), tight, Alignment.CenterVertically) {
                card.priority?.let { Box(Modifier.size(8.dp).background(markTone(it.tone).color(colors), CircleShape)) }
                card.code?.let { Text(it, color = colors.muted, style = MaterialTheme.typography.bodySmall) }
            }
            Text(card.title, Modifier.padding(end = TureviaSize.gap * 3), fontWeight = FontWeight.SemiBold)
            if (card.tags.isNotEmpty()) TureviaTags(card.tags)
            Row(Modifier.fillMaxWidth(), tight, Alignment.CenterVertically) {
                FlowRow(Modifier.weight(1f), Arrangement.spacedBy(TureviaSize.gap * 1.5f)) {
                    card.due?.let { Fact(TureviaIcon.Calendar, it) }
                    card.steps?.let { Fact(TureviaIcon.Check, it, if (card.complete) colors.success else colors.muted) }
                    card.comments?.let { Fact(TureviaIcon.Comment, it) }
                }
                if (card.people.isNotEmpty()) TureviaPeople(card.people)
            }
        }
        if (actions.isNotEmpty()) {
            val name = filled(Turevia.words.optionsOf, "name" to card.title)
            TureviaIconMenu(TureviaIcon.More, name, actions, Modifier.align(Alignment.TopEnd))
        }
    }
}

@Composable
private fun Fact(icon: TureviaIcon, text: String, color: Color = Turevia.colors.muted) = Row(
    horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap / 2),
    verticalAlignment = Alignment.CenterVertically,
) {
    TureviaIcon(icon, color = color, size = 16.dp)
    Text(text, color = color, style = MaterialTheme.typography.bodySmall)
}
