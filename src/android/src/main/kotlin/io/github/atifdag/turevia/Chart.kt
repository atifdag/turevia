package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.atan2
import kotlin.math.ceil
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min

/**
 * Dokununca ve parmak yana kayınca değerleri okunan grafik. Düğmesi aynı değerleri tablo olarak
 * gösterir.
 * A chart whose values are read when touched and while the finger slides sideways. Its button shows
 * the same values as a table.
 *
 * @param label ekran okuyucuda okunan adı.
 * Its name read by the screen reader.
 * @param chart uygulamanın Rust bölümünün kurduğu grafik.
 * The chart built by the Rust part of the app.
 */
@Composable
fun TureviaChart(label: String, chart: PhoneChart, modifier: Modifier = Modifier) {
    val words = Turevia.words
    var table by rememberSaveable { mutableStateOf(false) }
    Column(modifier.fillMaxWidth(), Arrangement.spacedBy(TureviaSize.gap)) {
        if (chart.empty) return@Column TureviaEmpty(words.noRecords)
        Row(verticalAlignment = Alignment.CenterVertically) {
            FlowRow(
                Modifier.weight(1f),
                Arrangement.spacedBy(TureviaSize.gap * 2),
                Arrangement.spacedBy(TureviaSize.gap / 2),
            ) { for (entry in chart.legend) Entry(entry) }
            val icon = if (table) TureviaIcon.Chart else TureviaIcon.Table
            TureviaIconButton(icon, if (table) words.showChart else words.showTable) { table = !table }
        }
        if (table) Values(label, chart) else Limited { Plot(label, chart) }
    }
}

/**
 * Çok büyük yazı eksenlere sığmaz; aynı değerleri tablo kullanıcının seçtiği boyda gösterir.
 * Very large text does not fit on the axes; the table shows the same values in the size the user
 * has chosen.
 */
@Composable
private fun Limited(content: @Composable () -> Unit) {
    val now = LocalDensity.current
    val limited = remember(now) { Density(now.density, now.fontScale.coerceAtMost(1.35f)) }
    CompositionLocalProvider(LocalDensity provides limited, content = content)
}

/**
 * Serinin renkli karesi, adı ve varsa değeri.
 * The colored square of the series, its name and its value if there is one.
 */
@Composable
private fun Entry(entry: ChartEntry) = Row(
    Modifier.semantics(mergeDescendants = true) {},
    Arrangement.spacedBy(TureviaSize.gap * 0.75f),
    Alignment.CenterVertically,
) {
    val colors = Turevia.colors
    Spacer(Modifier.size(12.dp).background(Turevia.series[entry.color], RoundedCornerShape(3.dp)))
    Text(entry.name, Modifier.weight(1f, fill = false), colors.muted)
    if (entry.value.isNotEmpty()) Text(entry.value, fontWeight = FontWeight.SemiBold)
}

/**
 * Aynı değerlerin tablosu.
 * The table of the same values.
 */
@Composable
private fun Values(label: String, chart: PhoneChart) = Column(Modifier.semantics { group(label) }) {
    val end = if (Turevia.language.rightToLeft) TextAlign.Left else TextAlign.Right
    val ring = chart.kind == PhoneChartKind.RING
    val line = @Composable { said: String?, name: String, values: List<String>, weight: FontWeight? ->
        val spoken = Modifier.clearAndSetSemantics { said?.let { contentDescription = it } }
        Row(spoken.fillMaxWidth().padding(vertical = TureviaSize.gap), Arrangement.spacedBy(TureviaSize.gap)) {
            Text(name, Modifier.weight(1f))
            for (value in values) Text(value, Modifier.weight(1f), textAlign = end, fontWeight = weight)
        }
    }
    if (!ring) {
        line(null, "", chart.spots.first().entries.map { it.name }, FontWeight.SemiBold)
    }
    chart.spots.forEachIndexed { at, spot ->
        if (at > 0 || !ring) TureviaSeparator()
        line(spot.said, spot.label.ifEmpty { spot.entries.first().name }, spot.entries.map { it.value }, null)
    }
}

/**
 * Çizim alanı ve üstünde okunan değerler.
 * The drawing area and the values read on it.
 */
@Composable
private fun Plot(label: String, chart: PhoneChart) {
    val colors = Turevia.colors
    val paint = Paint(colors, Turevia.series)
    val rtl = Turevia.language.rightToLeft
    val density = LocalDensity.current
    val measurer = rememberTextMeasurer(0)
    val style = MaterialTheme.typography.bodySmall.copy(color = colors.muted)
    var size by remember { mutableStateOf(IntSize.Zero) }
    var active by remember(chart) { mutableStateOf<Int?>(null) }
    val plan = remember(chart, size, density, style, rtl) {
        if (size == IntSize.Zero) null else Plan(chart, size, density, rtl) { text, width, strong ->
            val own = if (strong) style.copy(color = colors.text, fontWeight = FontWeight.SemiBold) else style
            measurer.measure(text, own, TextOverflow.Ellipsis, maxLines = 1, constraints = Constraints(maxWidth = width))
        }
    }
    val now by rememberUpdatedState(plan)
    // Söz verilmezse TalkBack yerin sayısını okur.
    // If no word is given TalkBack reads the number of the place.
    val choose = Turevia.words.choose
    val source = remember { MutableInteractionSource() }
    val last = chart.spots.lastIndex
    val room = when (chart.kind) {
        PhoneChartKind.RING -> 224.dp
        PhoneChartKind.BARS -> 40.dp * chart.spots.size + 24.dp
        else -> 248.dp
    }
    Box(Modifier.fillMaxWidth().height(room * density.fontScale.coerceAtLeast(1f))) {
        Spacer(
            Modifier
                .matchParentSize()
                .onSizeChanged { size = it }
                .focusRing(keyboardFocus(source), TureviaSize.itemRadius)
                .semantics {
                    contentDescription = label
                    stateDescription = active?.let { chart.spots[it].said } ?: choose
                    // İlk yerin öncesi, daha hiçbir yerin okunmadığını söyler.
                    // The place before the first tells that no place has been read yet.
                    val place = active?.toFloat() ?: -1f
                    progressBarRangeInfo = ProgressBarRangeInfo(place, -1f..last.toFloat(), last)
                    setProgress { target ->
                        active = when {
                            target > place -> min((active ?: -1) + 1, last)
                            target < place -> max((active ?: 0) - 1, 0)
                            else -> active
                        }
                        true
                    }
                }
                .arrows(rtl) { step -> active = active?.let { (it + step).coerceIn(0, last) } ?: 0 }
                .focusable(interactionSource = source)
                .pointerInput(chart) {
                    // Okunan yere bir daha dokununca değerler kapanır.
                    // Touching the place being read once more closes the values.
                    detectTapGestures { point -> active = now?.at(point).takeIf { it != active } }
                }
                .pointerInput(chart) {
                    // Yukarı aşağı kaydırma sayfanındır.
                    // Sliding up and down belongs to the page.
                    detectHorizontalDragGestures { change, _ -> active = now?.at(change.position) ?: active }
                }
                .drawBehind { plan?.let { draw(it, active, paint) } },
        )
        val own = plan ?: return@Box
        if (chart.kind == PhoneChartKind.RING) {
            Middle(chart, active, Modifier.align(Alignment.Center))
        } else if (!own.told) {
            active?.let { Reading(chart.spots[it], Modifier.matchParentSize().beside(own, it)) }
        }
    }
}

/**
 * Halkanın ortası: toplam, okunurken dilimin değeri ve adı.
 * The middle of the ring: the total, and the value and name of the slice while reading.
 */
@Composable
private fun Middle(chart: PhoneChart, active: Int?, modifier: Modifier) = Column(
    // Aynı değerleri grafiğin kendisi okutur.
    // The chart itself has the same values read.
    modifier.clearAndSetSemantics {},
    horizontalAlignment = Alignment.CenterHorizontally,
) {
    val own = active?.let { chart.spots[it].entries.first() }
    Text(own?.value ?: chart.total, style = MaterialTheme.typography.titleLarge)
    own?.let { Text(it.name, color = Turevia.colors.muted, style = MaterialTheme.typography.bodySmall) }
}

/**
 * Okunan yerin başlığı ve bütün değerleri.
 * The label and all the values of the place being read.
 */
@Composable
private fun Reading(spot: ChartSpot, place: Modifier) = Box(place.clearAndSetSemantics {}) {
    val colors = Turevia.colors
    val shape = RoundedCornerShape(TureviaSize.controlRadius)
    Column(
        Modifier
            .shadow(6.dp, shape)
            .background(colors.surface, shape)
            .border(1.dp, colors.line, shape)
            .padding(TureviaSize.gap * 1.5f, TureviaSize.gap),
        Arrangement.spacedBy(TureviaSize.gap / 4),
    ) {
        Text(spot.label, fontWeight = FontWeight.SemiBold)
        for (entry in spot.entries) Entry(entry)
    }
}

/**
 * Kutuyu okunan yerin boş yanına koyar, çizim alanından taşırmaz.
 * Puts the box on the free side of the place being read, without going beyond the drawing area.
 */
private fun Modifier.beside(plan: Plan, at: Int) = layout { measurable, constraints ->
    val (width, height) = constraints.maxWidth to constraints.maxHeight
    val box = measurable.measure(Constraints(maxWidth = width, maxHeight = height))
    val gap = (TureviaSize.gap * 1.5f).roundToPx()
    val x = plan.x(plan.chart.spots[at].middle)
    val left = if (x > plan.area.center.x) x - gap - box.width else x + gap
    layout(width, height) {
        box.place(left.toInt().coerceIn(0, width - box.width), plan.area.top.toInt())
    }
}

/**
 * Yazıların ölçülerine göre çizim alanı ve yazıların yeri.
 * The drawing area by the sizes of the texts, and the places of the texts.
 */
private class Plan(
    val chart: PhoneChart,
    size: IntSize,
    density: Density,
    val rtl: Boolean,
    measure: (text: String, width: Int, strong: Boolean) -> TextLayoutResult,
) {
    val across = chart.kind == PhoneChartKind.BARS

    /**
     * Tek serili yatay çubuğun değeri ucunda yazar, eksene gerek kalmaz.
     * The value of a horizontal bar with one series is written at its end, no axis is needed.
     */
    val told = across && chart.slots == 1
    val area: Rect
    val texts: List<Pair<TextLayoutResult, Offset>>

    init {
        val gap = with(density) { TureviaSize.gap.toPx() }
        val (wide, high) = size.width.toFloat() to size.height.toFloat()
        if (chart.kind == PhoneChartKind.RING) {
            val side = min(wide, high)
            area = Rect(Offset((wide - side) / 2, 0f), Size(side, side))
            texts = emptyList()
        } else {
            val ticks = if (told) emptyList() else chart.ticks.map { it.place to measure(it.text, size.width, false) }
            val most = if (across) (wide * 0.4f).toInt() else size.width
            val labels = chart.spots.map { measure(it.label, most, false) }
            val ends = if (told) chart.spots.map { measure(it.entries.first().value, size.width, true) } else emptyList()
            val widest = { all: List<TextLayoutResult> -> all.maxOfOrNull { it.size.width }?.toFloat() ?: 0f }
            val tick = ticks.map { it.second }
            val row = labels.maxOfOrNull { it.size.height }?.toFloat() ?: 0f
            val start = gap + widest(if (across) labels else tick)
            val end = if (told) widest(ends) + gap else gap / 2
            val top = if (across) 0f else gap * 1.25f
            val bottom = high - if (told) 0f else row + gap / 2
            area = Rect(if (rtl) end else start, top, wide - if (rtl) start else end, max(bottom, top + 1))
            texts = buildList {
                val side = { text: TextLayoutResult -> if (rtl) area.right + gap else area.left - gap - text.size.width }
                for ((place, text) in ticks) {
                    val x = if (across) x(place) - text.size.width / 2f else side(text)
                    val y = if (across) area.bottom + gap / 2 else y(place) - text.size.height / 2f
                    add(text to Offset(x.coerceIn(0f, max(wide - text.size.width, 0f)), y))
                }
                // Yan yana sığmayan başlıklardan birkaçta biri yazılır.
                // Of labels that do not fit side by side, one in a few is written.
                val step = if (across) 1 else {
                    max(ceil((widest(labels) + gap * 1.5f) * labels.size / area.width).toInt(), 1)
                }
                labels.forEachIndexed { at, text ->
                    val middle = chart.spots[at].middle
                    if (across) {
                        add(text to Offset(side(text), area.top + area.height * middle - text.size.height / 2f))
                    } else if (at % step == 0 && (step == 1 || at + (step + 1) / 2 <= labels.size)) {
                        add(text to Offset(x(middle) - text.size.width / 2f, area.bottom + gap / 2))
                    }
                }
                ends.forEachIndexed { at, text ->
                    val bar = chart.bars.firstOrNull { it.label == at }
                    val tip = x(bar?.let { max(it.start, it.end) } ?: 0f)
                    val x = if (rtl) tip - gap - text.size.width else tip + gap
                    add(text to Offset(x, area.top + area.height * chart.spots[at].middle - text.size.height / 2f))
                }
            }
        }
    }

    /**
     * Baştan uzaklığın yatay yeri; sağdan sola dilde sağdan sayılır.
     * The horizontal place of a distance from the start; counted from the right in a right to left
     * language.
     */
    fun x(part: Float) = area.left + area.width * if (rtl) 1 - part else part

    fun y(part: Float) = area.bottom - area.height * part

    /**
     * Parmağın altındaki yer.
     * The place under the finger.
     */
    fun at(point: Offset): Int? {
        if (chart.kind == PhoneChartKind.RING) {
            val from = point - area.center
            if (hypot(from.x, from.y) / area.width !in 0.25f..0.55f) return null
            val turn = (atan2(from.x, -from.y) / (2 * PI).toFloat()).mod(1f)
            return chart.slices.firstOrNull { turn >= it.start && turn < it.end }?.spot
        }
        val part = when {
            across -> (point.y - area.top) / area.height
            rtl -> (area.right - point.x) / area.width
            else -> (point.x - area.left) / area.width
        }
        return (part * chart.spots.size).toInt().coerceIn(chart.spots.indices)
    }
}

/**
 * Çizimin renkleri.
 * The colors of the drawing.
 */
private class Paint(val colors: TureviaColors, val series: List<Color>)

private fun DrawScope.draw(plan: Plan, active: Int?, paint: Paint) {
    val chart = plan.chart
    when (chart.kind) {
        PhoneChartKind.RING -> drawRing(plan, active, paint)
        PhoneChartKind.LINES, PhoneChartKind.AREAS -> drawLines(plan, active, paint)
        else -> {
            active?.let {
                val band = (if (plan.across) plan.area.height else plan.area.width) / chart.spots.size
                val middle = chart.spots[it].middle
                val area = plan.area
                val shade = paint.colors.surface.mix(paint.colors.text, HOVER)
                if (plan.across) {
                    val top = area.top + area.height * middle - band / 2
                    drawRect(shade, Offset(area.left, top), Size(area.width, band))
                } else {
                    drawRect(shade, Offset(plan.x(middle) - band / 2, area.top), Size(band, area.height))
                }
            }
            drawGrid(plan, paint)
            drawBars(plan, paint)
        }
    }
    for ((text, place) in plan.texts) drawText(text, topLeft = place)
}

private fun DrawScope.drawGrid(plan: Plan, paint: Paint) {
    val area = plan.area
    for (tick in plan.chart.ticks) {
        if (plan.told && !tick.zero) continue
        val color = if (tick.zero) paint.colors.control else paint.colors.line
        val (x, y) = plan.x(tick.place) to plan.y(tick.place)
        if (plan.across) {
            drawLine(color, Offset(x, area.top), Offset(x, area.bottom), 1.dp.toPx())
        } else {
            drawLine(color, Offset(area.left, y), Offset(area.right, y), 1.dp.toPx())
        }
    }
}

private fun DrawScope.drawBars(plan: Plan, paint: Paint) {
    val (chart, area) = plan.chart to plan.area
    val between = 2.dp.toPx()
    val band = (if (plan.across) area.height else area.width) / chart.spots.size
    val inner = if (plan.across) band - TureviaSize.gap.toPx() else band * 0.72f
    val thick = ((inner - between * (chart.slots - 1)) / chart.slots).coerceIn(1f, 24.dp.toPx())
    val used = thick * chart.slots + between * (chart.slots - 1)
    for (bar in chart.bars) {
        val side = band * bar.label + (band - used) / 2 + bar.slot * (thick + between)
        val up = bar.end > bar.start
        // Üst üste duran parçaları ince bir aralık ayırır.
        // A thin gap parts the pieces on top of each other.
        val gap = if (bar.outer) 0f else between
        val round = CornerRadius(if (bar.outer) 4.dp.toPx() else 0f)
        val flat = CornerRadius.Zero
        val shape = if (plan.across) {
            val (from, to) = plan.x(bar.start) to plan.x(bar.end)
            val (left, right) = min(from, to) to max(from, to)
            val (before, after) = if (to > from) flat to round else round to flat
            val top = area.top + side
            RoundRect(Rect(left, top, max(right, left + 1), top + thick), before, after, after, before)
        } else {
            val (from, to) = plan.y(bar.start) to plan.y(bar.end)
            val left = if (plan.rtl) area.right - side - thick else area.left + side
            val top = min(from, to) + if (up && abs(from - to) > gap * 1.5f) gap else 0f
            val (above, below) = if (up) round to flat else flat to round
            RoundRect(Rect(left, top, left + thick, max(max(from, to), top + 1)), above, above, below, below)
        }
        drawPath(Path().apply { addRoundRect(shape) }, paint.series[bar.color])
    }
}

private fun DrawScope.drawLines(plan: Plan, active: Int?, paint: Paint) {
    val (chart, area) = plan.chart to plan.area
    val place = { point: ChartPoint -> Offset(plan.x(point.x), plan.y(point.y)) }
    val path = { run: ChartRun ->
        Path().apply {
            run.points.forEachIndexed { at, point ->
                val (x, y) = place(point)
                if (at == 0) moveTo(x, y) else lineTo(x, y)
            }
        }
    }
    if (chart.kind == PhoneChartKind.AREAS) {
        val zero = plan.y(chart.ticks.firstOrNull { it.zero }?.place ?: 0f)
        for (run in chart.runs) {
            val wash = path(run).apply {
                lineTo(plan.x(run.points.last().x), zero)
                lineTo(plan.x(run.points.first().x), zero)
                close()
            }
            drawPath(wash, paint.series[run.color], alpha = 0.1f)
        }
    }
    drawGrid(plan, paint)
    val line = Stroke(2.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round)
    for (run in chart.runs) drawPath(path(run), paint.series[run.color], style = line)
    val dot = { color: Int, point: ChartPoint ->
        // Kart rengindeki halka noktayı altındaki çizgiden ayırır.
        // The ring in the color of the card parts the dot from the line under it.
        drawCircle(paint.colors.surface, 6.dp.toPx(), place(point))
        drawCircle(paint.series[color], 4.dp.toPx(), place(point))
    }
    for (run in chart.runs) if (run.points.size == 1) dot(run.color, run.points.first())
    if (active == null) {
        // Okunmuyorken her serinin son noktası görünür.
        // While not reading, the last point of each series is seen.
        for (run in chart.runs.associateBy { it.color }.values) dot(run.color, run.points.last())
    } else {
        val x = plan.x(chart.spots[active].middle)
        drawLine(paint.colors.control, Offset(x, area.top), Offset(x, area.bottom), 1.dp.toPx())
        for (own in chart.spots[active].dots) dot(own.color, own.points.first())
    }
}

private fun DrawScope.drawRing(plan: Plan, active: Int?, paint: Paint) {
    val (outer, inner) = plan.area.width * 0.49f to plan.area.width * 0.33f
    val box = { radius: Float -> Rect(plan.area.center, radius) }
    for (slice in plan.chart.slices) {
        val (start, sweep) = slice.start * 360 - 90 to (slice.end - slice.start) * 360
        // Tam tur tek yayla çizilemez, iki yarıya bölünür.
        // A full turn cannot be drawn with one arc, it is split into two halves.
        val path = Path().apply {
            arcTo(box(outer), start, sweep / 2, false)
            arcTo(box(outer), start + sweep / 2, sweep / 2, false)
            arcTo(box(inner), start + sweep, -sweep / 2, false)
            arcTo(box(inner), start + sweep / 2, -sweep / 2, false)
            close()
        }
        val color = paint.series[slice.color]
        drawPath(path, if (active == null || active == slice.spot) color else paint.colors.surface.mix(color, 0.4f))
        drawPath(path, paint.colors.surface, style = Stroke(2.dp.toPx()))
    }
}

/**
 * Özet kartı: değerin adı, kendisi, öncekine göre değişimi ve eğilimi. Değişimin yönünü ok, iyi veya
 * kötü olduğunu renk anlatır.
 * Summary card: the name of the value, the value itself, its change compared with the one before and
 * its trend. The arrow tells the direction of the change and the color whether it is good or bad.
 *
 * @param values eğilim çizgisinin değerleri, eskiden yeniye.
 * The values of the trend line, from old to new.
 */
@Composable
fun TureviaSummary(
    label: String,
    value: String,
    modifier: Modifier = Modifier,
    change: PhoneChange? = null,
    values: List<Long> = emptyList(),
) {
    val colors = Turevia.colors
    val words = Turevia.words
    val written = change?.let {
        fillText(words.percent, Turevia.language, mapOf("value" to TextValue.Number(abs(it.percent))))
    }
    val way = when {
        change == null || change.percent == 0L -> null
        change.percent > 0 -> TureviaIcon.ArrowUp to words.increase
        else -> TureviaIcon.ArrowDown to words.decrease
    }
    val by = change?.let { listOfNotNull(way?.second, written, it.about).joinToString(" ") }
    val said = listOfNotNull("$label: $value", by).joinToString()
    TureviaCard(modifier.clearAndSetSemantics { contentDescription = said }) {
        Text(label, color = colors.accent, style = MaterialTheme.typography.titleMedium)
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(TureviaSize.gap * 3), Alignment.CenterVertically) {
            Column(Modifier.weight(1f, fill = false)) {
                Text(value, style = MaterialTheme.typography.titleLarge)
                if (change != null && written != null) {
                    val ink = when {
                        way == null -> colors.muted
                        change.good -> colors.success
                        else -> colors.danger
                    }
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap / 2),
                        itemVerticalAlignment = Alignment.CenterVertically,
                    ) {
                        way?.let { TureviaIcon(it.first, color = ink, size = 16.dp) }
                        Text(written, color = ink, fontWeight = FontWeight.SemiBold)
                        Text(change.about, color = colors.muted)
                    }
                }
            }
            if (values.size > 1) Trend(values, Modifier.weight(1f).height(40.dp))
        }
    }
}

@Composable
private fun Trend(values: List<Long>, modifier: Modifier) {
    val color = Turevia.colors.accent
    val rtl = Turevia.language.rightToLeft
    val points = remember(values) { trendPoints(values) }
    Spacer(
        modifier.drawBehind {
            val path = Path()
            points.forEachIndexed { at, point ->
                val x = size.width * if (rtl) 1 - point.x else point.x
                val y = size.height * (1 - point.y)
                if (at == 0) path.moveTo(x, y) else path.lineTo(x, y)
            }
            drawPath(path, color, style = Stroke(2.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round))
        },
    )
}
