package io.github.atifdag.turevia

import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import kotlin.math.max
import kotlin.math.min

private val NOTE = 280.dp

/**
 * Notlar. Sabitlenenler üstte ayrı durur; not kendi kartındaki düğmelerle düzenlenir, sabitlenir,
 * arşivlenir ve silinir. Silmeden önce sorulur.
 * Notes. The pinned ones stand apart on top; a note is edited, pinned, archived and deleted with the
 * buttons on its own card. It asks before deleting.
 *
 * @param onAct yapılanı alır; değişiklik notlara işlenmiştir.
 * Takes what was done; the change is already in the notes.
 */
@Composable
fun TureviaNotes(
    notes: TureviaScreen<PhoneNotes>,
    modifier: Modifier = Modifier,
    onAct: (NoteWork) -> Unit = {},
) = Column(modifier.fillMaxWidth(), Arrangement.spacedBy(TureviaSize.gap * 2)) {
    val words = Turevia.words
    val state = notes.seen { state(it) }
    var query by rememberSaveable(stateSaver = TextFieldValue.Saver) { mutableStateOf(TextFieldValue()) }
    var writes by rememberSaveable { mutableStateOf(false) }
    var edited by rememberSaveable { mutableStateOf<String?>(null) }
    var deleted by rememberSaveable { mutableStateOf<String?>(null) }
    val act = { work: NoteWork ->
        notes.change { apply(work) }
        onAct(work)
    }
    val edit = { id: String? ->
        edited = id
        writes = true
    }

    SearchBox(words.search, query) {
        if (it.text != query.text) notes.change { search(it.text) }
        query = it
    }
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap),
        verticalArrangement = Arrangement.spacedBy(TureviaSize.gap),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        val places = listOf(false to words.notes, true to words.archive)
        TureviaSegments(words.notes, places, state.archive) { notes.change { showArchive(it) } }
        val labels = listOf<Pair<String?, String>>(null to words.allLabels) + state.tags.map { it.id to it.label }
        val own = labels.first { it.first == state.label }.second
        TureviaMenuButton(own, labels.map { (id, name) ->
            TureviaMenuItem(name, checked = id == state.label) { notes.change { showLabel(id) } }
        })
        TureviaButton(words.addNote, kind = TureviaButtonKind.Primary, icon = TureviaIcon.Add) { edit(null) }
    }

    if (state.pinned.isEmpty() && state.others.isEmpty()) TureviaEmpty(words.noNotes, icon = TureviaIcon.Note)
    for ((title, group) in listOf(words.pinned to state.pinned, words.otherNotes to state.others)) {
        if (group.isEmpty()) continue
        // Sabitlenen yoksa tek bölüm vardır ve başlık gerekmez.
        // If nothing is pinned there is one section only and no title is needed.
        if (state.pinned.isNotEmpty()) {
            Text(title, Modifier.semantics { heading() }, style = MaterialTheme.typography.titleMedium)
        }
        Cards(group) { note -> NoteView(note, act, { edit(note.id) }) { deleted = note.id } }
    }

    if (writes) {
        NoteDialog(notes, edited, { writes = false }) {
            onAct(NoteWork.Save(it))
        }
    }
    val asked = (state.pinned + state.others).firstOrNull { it.id == deleted }
    if (asked != null) {
        TureviaConfirmDelete(asked.name, { act(NoteWork.Delete(asked.id)); deleted = null }, { deleted = null })
    }
}

/**
 * Notları, sığan sayıda sütunda alt alta dizer; her not en kısa sütuna girer.
 * Stacks the notes in as many columns as fit; each note goes into the shortest column.
 */
@Composable
private fun Cards(notes: List<NoteCard>, card: @Composable (NoteCard) -> Unit) = Layout({
    for (note in notes) key(note.id) { card(note) }
}) { parts, limits ->
    val gap = (TureviaSize.gap * 1.5f).roundToPx()
    val count = ((limits.maxWidth + gap) / (NOTE.roundToPx() + gap)).coerceAtLeast(1)
    val width = (limits.maxWidth - gap * (count - 1)) / count
    val heights = IntArray(count)
    val placed = parts.map { part ->
        val at = heights.indexOf(heights.min())
        val own = part.measure(limits.copy(minWidth = width, maxWidth = width, minHeight = 0))
        val spot = Triple(own, at * (width + gap), heights[at])
        heights[at] += own.height + gap
        spot
    }
    layout(limits.maxWidth, (heights.max() - gap).coerceAtLeast(0)) {
        for ((own, x, y) in placed) own.placeRelative(x, y)
    }
}

@Composable
private fun NoteView(note: NoteCard, act: (NoteWork) -> Unit, onEdit: () -> Unit, onDelete: () -> Unit) {
    val words = Turevia.words
    val source = remember { MutableInteractionSource() }
    TureviaCard {
        if (note.title.isNotEmpty() || note.text.isNotEmpty()) {
            Column(
                Modifier
                    .fillMaxWidth()
                    .focusRing(keyboardFocus(source), TureviaSize.itemRadius)
                    .clickable(source, null, onClickLabel = words.edit, role = Role.Button, onClick = onEdit),
                Arrangement.spacedBy(TureviaSize.gap / 2),
            ) {
                if (note.title.isNotEmpty()) Text(note.title, fontWeight = FontWeight.SemiBold)
                if (note.text.isNotEmpty()) Text(note.text)
            }
        }
        note.todos.forEachIndexed { at, todo ->
            Tick(todo.done, true, Role.Checkbox, { act(NoteWork.Tick(note.id, at)) }) {
                Checkbox(todo.done, null)
                Text(
                    todo.text,
                    color = if (todo.done) Turevia.colors.muted else Color.Unspecified,
                    textDecoration = if (todo.done) TextDecoration.LineThrough else null,
                )
            }
        }
        if (note.tags.isNotEmpty()) TureviaTags(note.tags)
        FlowRow {
            val tool = @Composable { icon: TureviaIcon, label: String, modifier: Modifier, press: () -> Unit ->
                TureviaIconButton(icon, "$label: ${note.name}", modifier, onClick = press)
            }
            tool(TureviaIcon.Edit, words.edit, Modifier, onEdit)
            if (!note.archived) {
                TureviaIconButton(
                    TureviaIcon.Pin,
                    "${words.pin}: ${note.name}",
                    Modifier.semantics { toggleableState = ToggleableState(note.pinned) },
                    kind = if (note.pinned) TureviaButtonKind.Secondary else TureviaButtonKind.Quiet,
                ) { act(NoteWork.Pin(note.id)) }
            }
            val (icon, label) = if (note.archived) {
                TureviaIcon.Restore to words.bringBack
            } else {
                TureviaIcon.Archive to words.toArchive
            }
            tool(icon, label, Modifier) { act(NoteWork.Archive(note.id)) }
            tool(TureviaIcon.Delete, words.delete, Modifier, onDelete)
        }
    }
}

@Composable
private fun NoteDialog(notes: TureviaScreen<PhoneNotes>, id: String?, onClose: () -> Unit, onSave: (String) -> Unit) {
    val words = Turevia.words
    val form = rememberTureviaForm { notes.core.form(id, it) }
    val tags = notes.seen { state(it).tags }
    TureviaDialog(words.note, onClose) {
        TureviaFormView(form, onSave = {
            val saved = notes.change { save(id, form.core) }
            form.finish(true)
            onClose()
            onSave(saved)
        }) {
            TureviaField("title", words.title, marked = false)
            TureviaField("text", words.note, marked = false)
            TureviaField("todos", words.todos, help = words.onePerLine, marked = false)
            if (tags.isNotEmpty()) {
                TureviaField("labels", words.labels, options = tags.map { it.id to it.label }, marked = false)
            }
            TureviaSubmit(words.save)
        }
    }
}
