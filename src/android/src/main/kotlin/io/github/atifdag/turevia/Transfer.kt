package io.github.atifdag.turevia

import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TriStateCheckbox
import androidx.compose.material3.Checkbox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp

private val WIDE = 480.dp

/**
 * Seçenekleri iki liste arasında taşıyan çoklu seçim; seçilenlerin sırası da değişir. Dar ekranda
 * listeler alt alta durur.
 * Multiple choice that moves options between two lists; the order of the chosen ones changes too.
 * On a narrow screen the lists stand one below the other.
 */
@Composable
fun TureviaTransfer(
    naming: TureviaNaming,
    options: List<Pair<String, String>>,
    selected: List<String>,
    modifier: Modifier = Modifier,
    onChange: (List<String>) -> Unit,
) = Headed(naming, modifier) {
    val words = Turevia.words
    var free by remember { mutableStateOf(emptyList<String>()) }
    var taken by remember { mutableStateOf(emptyList<String>()) }
    val left = options.filter { it.first !in selected }
    val right = selected.mapNotNull { id -> options.firstOrNull { it.first == id } }
    BoxWithConstraints(Modifier.fillMaxWidth().telling(naming)) {
        val wide = maxWidth >= WIDE
        val first = @Composable { side: Modifier ->
            Side(words.options, left, free, naming.locked, side) { free = it }
        }
        val second = @Composable { side: Modifier ->
            Side(words.chosen, right, taken, naming.locked, side, { up -> onChange(shiftChosen(selected, taken, up)) }) {
                taken = it
            }
        }
        val moves = @Composable {
            TureviaIconButton(
                if (wide) TureviaIcon.ChevronEnd else TureviaIcon.ArrowDown,
                words.add,
                kind = TureviaButtonKind.Secondary,
                enabled = !naming.locked && free.isNotEmpty(),
            ) {
                onChange(addChosen(selected, free))
                free = emptyList()
            }
            TureviaIconButton(
                if (wide) TureviaIcon.ChevronStart else TureviaIcon.ArrowUp,
                words.remove,
                kind = TureviaButtonKind.Secondary,
                enabled = !naming.locked && taken.isNotEmpty(),
            ) {
                onChange(selected - taken.toSet())
                taken = emptyList()
            }
        }
        val gap = Arrangement.spacedBy(TureviaSize.gap)
        if (wide) {
            Row(horizontalArrangement = gap, verticalAlignment = Alignment.CenterVertically) {
                first(Modifier.weight(1f))
                Column(verticalArrangement = gap) { moves() }
                second(Modifier.weight(1f))
            }
        } else {
            Column(verticalArrangement = gap, horizontalAlignment = Alignment.CenterHorizontally) {
                first(Modifier)
                Row(horizontalArrangement = gap) { moves() }
                second(Modifier)
            }
        }
    }
}

@Composable
private fun Side(
    title: String,
    rows: List<Pair<String, String>>,
    marked: List<String>,
    locked: Boolean,
    modifier: Modifier,
    onShift: ((up: Boolean) -> Unit)? = null,
    onMark: (List<String>) -> Unit,
) {
    val (words, colors) = Turevia.words to Turevia.colors
    var query by remember { mutableStateOf(TextFieldValue()) }
    val shown = remember(rows, query.text) { searched(rows, query.text) }
    val ids = shown.map { it.first }
    val count = ids.count { it in marked }
    val full = count > 0 && count == ids.size
    Column(
        modifier
            .fillMaxWidth()
            .border(1.dp, colors.line, RoundedCornerShape(TureviaSize.controlRadius))
            .padding(TureviaSize.gap),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            val every = "$title: ${words.selectAll}"
            TriStateCheckbox(
                when {
                    full -> ToggleableState.On
                    count > 0 -> ToggleableState.Indeterminate
                    else -> ToggleableState.Off
                },
                { onMark(if (full) marked - ids.toSet() else (marked + ids).distinct()) },
                Modifier.semantics { contentDescription = every },
                enabled = !locked && ids.isNotEmpty(),
            )
            Text(title, Modifier.weight(1f), style = MaterialTheme.typography.titleSmall)
            val told = if (count == 0) "${ids.size}" else "$count / ${ids.size}"
            Text(told, color = colors.muted, style = MaterialTheme.typography.bodySmall)
            if (onShift != null) {
                val enabled = !locked && marked.isNotEmpty()
                TureviaIconButton(TureviaIcon.ChevronUp, words.moveUp, enabled = enabled) { onShift(true) }
                TureviaIconButton(TureviaIcon.ChevronDown, words.moveDown, enabled = enabled) { onShift(false) }
            }
        }
        SearchBox("$title: ${words.search}", query) { query = it }
        Column(Modifier.height(216.dp).verticalScroll(rememberScrollState())) {
            for ((id, label) in shown) {
                val on = id in marked
                Tick(on, !locked, Role.Checkbox, { onMark(if (on) marked - id else marked + id) }, Modifier.fillMaxWidth()) {
                    Checkbox(on, null, enabled = !locked)
                    Text(label, Modifier.weight(1f))
                }
            }
            if (shown.isEmpty()) Text(words.noResults, Modifier.padding(TureviaSize.gap), color = colors.muted)
        }
    }
}
