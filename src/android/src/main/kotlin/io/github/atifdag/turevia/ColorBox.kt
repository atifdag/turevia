package io.github.atifdag.turevia

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.drag
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/**
 * Renk kutusu. Rengin kodu yazılır veya düğmeyle açılan pencereden seçilir.
 * Color box. The code of the color is typed or chosen in the window opened by the button.
 *
 * @param color okunabilen renk, `#1F6F5C` biçiminde; yoksa örneği görünmez.
 * The color, if it can be read, in the form `#1F6F5C`; without it the sample is not shown.
 */
@Composable
fun TureviaColorBox(
    naming: TureviaNaming,
    value: TextFieldValue,
    color: String?,
    onEdit: (TextFieldValue) -> Unit,
    modifier: Modifier = Modifier,
    onSubmit: (() -> Unit)? = null,
) {
    val words = Turevia.words
    var open by rememberSaveable { mutableStateOf(false) }
    EntryBox(
        naming,
        value,
        onEdit,
        modifier,
        plain(KeyboardType.Ascii),
        style = boxText(leftToRight = true),
        leading = color?.let { { Sample(it, TureviaSize.icon + 4.dp) } },
        trailing = {
            val label = "${words.chooseColor}: ${naming.label}"
            TureviaIconButton(TureviaIcon.Palette, label, enabled = !naming.locked) { open = true }
        },
        onSubmit = onSubmit,
    )
    if (open) {
        Sheet(naming.label, { open = false }) { hide ->
            ColorWindow(naming.label, color, hide) { onEdit(TextFieldValue(it)) }
        }
    }
}

/**
 * Rengin tonu, canlılığı ve parlaklığı.
 * The hue, saturation and brightness of a color.
 */
private data class Tone(val hue: Float, val vivid: Float, val light: Float) {
    val color get() = Color.hsv(hue, vivid, light)
    val code get() = "#%06X".format(null, color.toArgb() and 0xFFFFFF)
}

private fun toneOf(code: String): Tone {
    val parts = FloatArray(3)
    android.graphics.Color.colorToHSV(android.graphics.Color.parseColor(code), parts)
    return Tone(parts[0], parts[1], parts[2])
}

@Composable
private fun ColorWindow(label: String, color: String?, hide: () -> Unit, onPick: (String) -> Unit) {
    val words = Turevia.words
    // Siyah ve gri rengin tonu yoktur; seçilen ton burada tutulur.
    // Black and gray have no hue; the chosen one is kept here.
    var tone by remember { mutableStateOf(toneOf(color ?: "#FFFFFF")) }
    val pick = { now: Tone ->
        tone = now
        onPick(now.code)
    }
    Column(
        Modifier
            .navigationBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = TureviaSize.gap * 2)
            .padding(bottom = TureviaSize.gap * 2),
        Arrangement.spacedBy(TureviaSize.gap * 2),
    ) {
        SheetTitle(label)
        Shades(tone, pick)
        Hues(tone.hue) { pick(tone.copy(hue = it)) }
        FlowRow(Modifier.selectableGroup().semantics { contentDescription = words.readyColors }) {
            for (code in remember { readyColors() }) {
                Swatch(code, code == color) { pick(toneOf(code)) }
            }
        }
        TureviaButton(words.ok, Modifier.align(Alignment.End), TureviaButtonKind.Primary, onClick = hide)
    }
}

/**
 * Canlılık ve parlaklık alanı: sağa gidince renk canlanır, yukarı çıkınca açılır; her dilde aynıdır.
 * Yalnız parmak içindir; klavye ve ekran okuyucu hazır renkleri ve kod kutusunu kullanır.
 * The area of saturation and brightness: the color gets livelier to the right and lighter upwards,
 * the same in every language. It is only for the finger; the keyboard and the screen reader use the
 * ready colors and the code box.
 */
@Composable
private fun Shades(tone: Tone, pick: (Tone) -> Unit) {
    val now by rememberUpdatedState(tone)
    val change by rememberUpdatedState(pick)
    Canvas(
        Modifier
            .fillMaxWidth()
            .height(200.dp)
            .clip(RoundedCornerShape(TureviaSize.controlRadius))
            .pointerInput(Unit) {
                val choose = { at: Offset ->
                    val across = (at.x / size.width).coerceIn(0f, 1f)
                    val down = (at.y / size.height).coerceIn(0f, 1f)
                    change(now.copy(vivid = across, light = 1 - down))
                }
                // Parmağı alan tutar; altındaki pencere kaymaz ve kapanmaz.
                // The area holds the finger; the window below neither scrolls nor closes.
                awaitEachGesture {
                    val down = awaitFirstDown()
                    down.consume()
                    choose(down.position)
                    drag(down.id) {
                        it.consume()
                        choose(it.position)
                    }
                }
            },
    ) {
        drawRect(Brush.horizontalGradient(listOf(Color.White, Color.hsv(tone.hue, 1f, 1f))))
        drawRect(Brush.verticalGradient(listOf(Color.Transparent, Color.Black)))
        val at = Offset(size.width * tone.vivid, size.height * (1 - tone.light))
        drawCircle(Color.Black, 13.dp.toPx(), at, style = Stroke(1.dp.toPx()))
        drawCircle(Color.White, 11.dp.toPx(), at, style = Stroke(3.dp.toPx()))
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun Hues(hue: Float, onChange: (Float) -> Unit) {
    val label = Turevia.words.colorTone
    val mirrored = Turevia.language.rightToLeft
    val rainbow = remember(mirrored) {
        val all = (0..6).map { Color.hsv(it * 60f, 1f, 1f) }
        if (mirrored) all.reversed() else all
    }
    val state = remember { SliderState(hue, trackRange = 0f..359.9f) }
    state.value = hue
    Slider(
        state,
        onChange,
        Modifier.semantics { contentDescription = label },
        track = { Box(Modifier.fillMaxWidth().height(16.dp).background(Brush.horizontalGradient(rainbow), CircleShape)) },
    )
}

@Composable
private fun Swatch(code: String, chosen: Boolean, onPick: () -> Unit) = Box(
    Modifier
        .size(TureviaSize.touch)
        .clip(CircleShape)
        .selectable(chosen, role = Role.RadioButton, onClick = onPick)
        .semantics { contentDescription = code },
    Alignment.Center,
) {
    // Seçili olanın çevresinde halka durur.
    // There is a ring around the chosen one.
    if (chosen) Box(Modifier.size(42.dp).border(TureviaSize.focus, Turevia.colors.text, CircleShape))
    Sample(code, 32.dp)
}

/**
 * Rengin yuvarlağı; zemine yakın renk ince kenarıyla belli olur.
 * The circle of the color; a color close to the ground is told apart by its thin edge.
 */
@Composable
private fun Sample(code: String, size: Dp) = Box(
    Modifier
        .size(size)
        .background(Color(android.graphics.Color.parseColor(code)), CircleShape)
        .border(1.dp, Turevia.colors.control, CircleShape),
)
