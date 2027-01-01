package io.github.atifdag.turevia

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExposedDropdownMenu
import androidx.compose.material3.ExposedDropdownMenuAnchorType
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.InputChip
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.TextFieldValue

/**
 * Açılan listeden tek seçim.
 * Single choice from a list that opens.
 *
 * @param emptyRow seçim varken listenin başında onu kaldıran boş satır bulunsun mu? Verilmezse yalnız
 * zorunlu olmayan kutuda bulunur.
 * While there is a choice, should the list start with an empty row that removes it? If not given, only
 * a box that is not required has it.
 * @param emptyText seçim yokken görünen metin ve boş satırın yazısı. Verilmezse “Seçin” yazar.
 * The text shown while nothing is chosen, also written on the empty row. “Choose” if not given.
 * @param onSelect boş satıra basılınca `null` alır.
 * Takes `null` when the empty row is pressed.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TureviaSelect(
    naming: TureviaNaming,
    options: List<Pair<String, String>>,
    selected: String?,
    modifier: Modifier = Modifier,
    emptyRow: Boolean? = null,
    emptyText: String? = null,
    onSelect: (String?) -> Unit,
) {
    val empty = emptyText ?: Turevia.words.choose
    val muted = Turevia.colors.muted
    val now = options.firstOrNull { it.first == selected }?.second
    var open by remember { mutableStateOf(false) }
    val set = { now: Boolean -> open = now && !naming.locked }
    ExposedDropdownMenuBox(open, set, modifier) {
        EntryBox(
            naming,
            // Verilen boş metin odak beklemeden görünür; yer tutucu yazı yalnız odaklanınca çıkar.
            // A given empty text is seen without waiting for the focus; a placeholder only appears
            // with the focus.
            TextFieldValue(now ?: emptyText.orEmpty()),
            {},
            Modifier.menuAnchor(ExposedDropdownMenuAnchorType.PrimaryNotEditable, !naming.locked),
            plain(KeyboardType.Text),
            if (now == null) LocalTextStyle.current.copy(color = muted) else LocalTextStyle.current,
            placeholder = { Text(empty, color = muted) },
            trailing = {
                TureviaIcon(if (open) TureviaIcon.ChevronUp else TureviaIcon.ChevronDown, color = Turevia.colors.muted)
            },
            readOnly = true,
        )
        ExposedDropdownMenu(open, { open = false }) {
            val pick = { id: String? ->
                open = false
                onSelect(id)
            }
            if ((emptyRow ?: !naming.required) && selected != null) {
                DropdownMenuItem({ Text(empty, color = muted) }, { pick(null) })
            }
            for ((id, label) in options) {
                val chosen = id == selected
                DropdownMenuItem(
                    { Text(label) },
                    { pick(id) },
                    Modifier.semantics { this.selected = chosen },
                    trailingIcon = if (chosen) {
                        { TureviaIcon(TureviaIcon.Check, color = Turevia.colors.accent) }
                    } else {
                        null
                    },
                )
            }
        }
    }
}

/**
 * Aranan listeden tek seçim; seçenek çoksa kullanılır.
 * Single choice from a list that is searched; used when there are many options.
 */
@Composable
fun TureviaSearchSelect(
    naming: TureviaNaming,
    options: List<Pair<String, String>>,
    selected: String?,
    modifier: Modifier = Modifier,
    onSelect: (String?) -> Unit,
) {
    var open by rememberSaveable { mutableStateOf(false) }
    val now = options.firstOrNull { it.first == selected }?.second.orEmpty()
    PickBox(naming, now, TureviaIcon.Search, modifier) { open = true }
    if (!open) return
    SearchSheet(naming.label, options, { open = false }) { hide, id, label ->
        val chosen = id == selected
        Option(
            Modifier.selectable(chosen, role = Role.RadioButton) {
                // Seçili satıra yeniden basmak zorunlu olmayan seçimi kaldırır.
                // Pressing the chosen row again removes a choice that is not required.
                onSelect(if (chosen && !naming.required) null else id)
                hide()
            },
        ) {
            Text(label, Modifier.weight(1f))
            if (chosen) TureviaIcon(TureviaIcon.Check, color = Turevia.colors.accent)
        }
    }
}

/**
 * Aranan listeden çoklu seçim. Seçilenler kutunun altında durur ve oradan kaldırılır.
 * Multiple choice from a list that is searched. The chosen ones stand below the box and are removed
 * from there.
 */
@Composable
fun TureviaSearchChecks(
    naming: TureviaNaming,
    options: List<Pair<String, String>>,
    selected: List<String>,
    modifier: Modifier = Modifier,
    onChange: (List<String>) -> Unit,
) = Column(modifier) {
    val words = Turevia.words
    var open by rememberSaveable { mutableStateOf(false) }
    val named = selected.mapNotNull { id -> options.firstOrNull { it.first == id } }
    PickBox(naming, named.joinToString { it.second }, TureviaIcon.Search) { open = true }
    if (named.isNotEmpty()) {
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap),
            itemVerticalAlignment = Alignment.CenterVertically,
        ) {
            for ((id, label) in named) {
                InputChip(
                    false,
                    { onChange(selected - id) },
                    { Text(label) },
                    Modifier.semantics { contentDescription = "${words.remove}: $label" },
                    !naming.locked,
                    trailingIcon = { TureviaIcon(TureviaIcon.Close) },
                )
            }
            TureviaButton(words.clear, kind = TureviaButtonKind.Quiet, enabled = !naming.locked) {
                onChange(emptyList())
            }
        }
    }
    if (open) {
        SearchSheet(
            naming.label,
            options,
            { open = false },
            below = { shown, hide ->
                TureviaButton(words.selectAll) { onChange(addChosen(selected, shown.filter { it !in selected })) }
                TureviaButton(words.ok, kind = TureviaButtonKind.Primary, onClick = hide)
            },
        ) { _, id, label ->
            val on = id in selected
            Tick(
                on,
                true,
                Role.Checkbox,
                { onChange(if (on) selected - id else selected + id) },
                Modifier.fillMaxWidth().padding(horizontal = TureviaSize.gap * 2),
            ) {
                Checkbox(on, null)
                Text(label, Modifier.weight(1f))
            }
        }
    }
}

/**
 * Yazınca daralan seçenekler.
 * Options that narrow while typing.
 *
 * @param below listenin altındaki düğmeler; görünen seçenekleri alır.
 * The buttons below the list; they take the options shown.
 */
@Composable
private fun SearchSheet(
    title: String,
    options: List<Pair<String, String>>,
    onClose: () -> Unit,
    below: (@Composable (shown: List<String>, hide: () -> Unit) -> Unit)? = null,
    row: @Composable (hide: () -> Unit, id: String, label: String) -> Unit,
) = Sheet(title, onClose) { hide ->
    val words = Turevia.words
    var query by remember { mutableStateOf(TextFieldValue()) }
    val shown = remember(options, query.text) { searched(options, query.text) }
    val side = Modifier.padding(horizontal = TureviaSize.gap * 2)
    // Arama daraldıkça pencerenin boyu değişmez.
    // The height of the window does not change while the search narrows.
    Column(Modifier.fillMaxSize().imePadding()) {
        SheetTitle(title, side.padding(bottom = TureviaSize.gap))
        SearchBox(words.search, query, side) { query = it }
        LazyColumn(Modifier.weight(1f)) {
            items(shown, key = { it.first }) { (id, label) -> row(hide, id, label) }
            if (shown.isEmpty()) {
                item {
                    val spoken = Modifier.semantics { liveRegion = LiveRegionMode.Polite }
                    Text(words.noResults, side.then(spoken), color = Turevia.colors.muted)
                }
            }
        }
        if (below != null) {
            Row(
                side.fillMaxWidth().padding(vertical = TureviaSize.gap),
                Arrangement.spacedBy(TureviaSize.gap, Alignment.End),
            ) { below(shown.map { it.first }, hide) }
        }
    }
}

internal fun searched(options: List<Pair<String, String>>, query: String) =
    if (query.isBlank()) options else searchOptions(query, options.map { it.second }).map { options[it] }

@Composable
internal fun SearchBox(
    label: String,
    query: TextFieldValue,
    modifier: Modifier = Modifier,
    onEdit: (TextFieldValue) -> Unit,
) = EntryBox(
    TureviaNaming(label),
    query,
    onEdit,
    modifier,
    plain(KeyboardType.Text)
        .copy(imeAction = ImeAction.Search),
    leading = { TureviaIcon(TureviaIcon.Search, color = Turevia.colors.muted) },
    noted = false,
)

@Composable
internal fun Option(modifier: Modifier, content: @Composable RowScope.() -> Unit) = Row(
    modifier.fillMaxWidth().heightIn(min = TureviaSize.touch).padding(horizontal = TureviaSize.gap * 2),
    Arrangement.spacedBy(TureviaSize.gap),
    Alignment.CenterVertically,
    content,
)
