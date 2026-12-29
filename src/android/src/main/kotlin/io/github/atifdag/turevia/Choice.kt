package io.github.atifdag.turevia

import androidx.compose.foundation.focusable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.Checkbox
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription

/**
 * Onay kutusu veya açma kapama. Etikete dokununca da değişir.
 * Checkbox or switch. It changes when the label is touched too.
 *
 * @param switch onay kutusu yerine açma kapama görünsün mü?
 * Should a switch be shown instead of a checkbox?
 */
@Composable
fun TureviaCheckbox(
    naming: TureviaNaming,
    on: Boolean,
    modifier: Modifier = Modifier,
    switch: Boolean = false,
    onChange: (Boolean) -> Unit,
) = Column(modifier) {
    val title = naming.title
    Tick(on, !naming.locked, if (switch) Role.Switch else Role.Checkbox, onChange, Modifier.telling(naming)) {
        if (switch) Switch(on, null, enabled = !naming.locked) else Checkbox(on, null, enabled = !naming.locked)
        Text(title, Modifier.weight(1f, fill = false))
    }
    Note(naming)
}

/**
 * Seçeneklerinin hepsi görünen tek seçim. Klavye odağı grupta bir kez durur, ok tuşları seçer.
 * Single choice with all options visible. The keyboard focus stops once in the group and the arrow
 * keys select.
 *
 * @param options kısa adları ve yazıları.
 * Their short names and texts.
 */
@Composable
fun TureviaRadios(
    naming: TureviaNaming,
    options: List<Pair<String, String>>,
    selected: String?,
    modifier: Modifier = Modifier,
    onSelect: (String) -> Unit,
) = Headed(naming, modifier) {
    val title = naming.title
    val source = remember { MutableInteractionSource() }
    val now = options.indexOfFirst { it.first == selected }
    FlowRow(
        Modifier
            .focusRing(keyboardFocus(source), TureviaSize.controlRadius)
            .telling(naming)
            .semantics {
                contentDescription = title
                options.getOrNull(now)?.let { stateDescription = it.second }
            }
            .selectableGroup()
            .arrows(Turevia.language.rightToLeft) { step ->
                if (options.isNotEmpty() && !naming.locked) {
                    val next = if (now < 0) 0 else (now + step).mod(options.size)
                    onSelect(options[next].first)
                }
            }
            .focusable(interactionSource = source),
        Arrangement.spacedBy(TureviaSize.gap * 2),
    ) {
        for ((id, label) in options) {
            val chosen = id == selected
            Line(
                Modifier
                    .focusProperties { canFocus = false }
                    .selectable(chosen, !naming.locked, Role.RadioButton) { onSelect(id) },
            ) {
                RadioButton(chosen, null, enabled = !naming.locked)
                Text(label)
            }
        }
    }
}

/**
 * Onay kutularıyla çoklu seçim.
 * Multiple choice with checkboxes.
 */
@Composable
fun TureviaChecks(
    naming: TureviaNaming,
    options: List<Pair<String, String>>,
    selected: List<String>,
    modifier: Modifier = Modifier,
    onToggle: (String) -> Unit,
) = Headed(naming, modifier) {
    val title = naming.title
    FlowRow(
        Modifier.telling(naming).semantics { contentDescription = title },
        Arrangement.spacedBy(TureviaSize.gap * 2),
    ) {
        for ((id, label) in options) {
            val on = id in selected
            Tick(on, !naming.locked, Role.Checkbox, { onToggle(id) }) {
                Checkbox(on, null, enabled = !naming.locked)
                Text(label)
            }
        }
    }
}

/**
 * İşaretlenen satır. Bütün satır tek düğmedir.
 * A row that is ticked. The whole row is one button.
 */
@Composable
internal fun Tick(
    on: Boolean,
    enabled: Boolean,
    role: Role,
    onChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable RowScope.() -> Unit,
) {
    val source = remember { MutableInteractionSource() }
    Line(
        modifier
            .focusRing(keyboardFocus(source), TureviaSize.itemRadius)
            .toggleable(on, source, null, enabled, role, onChange),
        content,
    )
}

@Composable
private fun Line(modifier: Modifier, content: @Composable RowScope.() -> Unit) = Row(
    modifier.heightIn(min = TureviaSize.touch),
    Arrangement.spacedBy(TureviaSize.gap),
    Alignment.CenterVertically,
    content,
)
