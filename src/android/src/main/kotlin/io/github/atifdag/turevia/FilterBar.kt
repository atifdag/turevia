package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.clickable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Checkbox
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue

/**
 * Tablonun üstündeki arama kutusu ve filtreler. Yazılan ve işaretlenen listeyi hemen süzer.
 * The search box and the filters above a table. What is typed and ticked narrows the list at once.
 *
 * @param search yazıyla aranamayan listede yanlış verilir ve arama kutusu görünmez.
 * Given as false for a list that cannot be searched by text, and the search box is not seen.
 */
@Composable
fun TureviaFilterBar(table: TureviaTable, modifier: Modifier = Modifier, search: Boolean = true) {
    val state = table.state
    val words = Turevia.words
    var typed by rememberSaveable(stateSaver = TextFieldValue.Saver) {
        mutableStateOf(TextFieldValue(state.search, TextRange(state.search.length)))
    }
    // Arama başka yerden temizlendiyse kutu da boşalır.
    // If the search was cleared elsewhere the box is emptied too.
    if (typed.text != state.search) typed = TextFieldValue(state.search, TextRange(state.search.length))
    var adding by rememberSaveable { mutableStateOf(false) }
    var editing by rememberSaveable { mutableStateOf<String?>(null) }
    TureviaCard(modifier) {
        if (search) {
            SearchBox(words.search, typed, Modifier.fillMaxWidth()) {
                typed = it
                if (it.text != table.state.search) table.change { search(it.text) }
            }
        }
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap),
            verticalArrangement = Arrangement.spacedBy(TureviaSize.gap),
            itemVerticalAlignment = Alignment.CenterVertically,
        ) {
            for (filter in state.filters) FilterTag(filter, table) { editing = filter.id }
            if (state.moreFilters.isNotEmpty()) {
                TureviaButton(words.addFilter, icon = TureviaIcon.Filter) { adding = true }
            }
            if (state.narrowed || state.filters.isNotEmpty()) {
                TureviaButton(words.clear, kind = TureviaButtonKind.Quiet) { table.change { clearFilters() } }
            }
        }
    }
    if (adding) {
        ListSheet(words.addFilter, { adding = false }) {
            for (one in state.moreFilters) {
                Option(
                    Modifier.clickable(role = Role.Button) {
                        // Yeni seçilen filtrenin penceresi açık gelir.
                        // The window of a filter just chosen comes open.
                        table.change { addFilter(one.id) }
                        adding = false
                        editing = one.id
                    },
                ) { Text(one.label) }
            }
        }
    }
    state.filters.firstOrNull { it.id == editing }?.let { FilterSheet(it, table) { editing = null } }
}

/**
 * “Şehir: Konya” gibi bir etiket; basınca değerleri açılır, çarpısı filtreyi kaldırır.
 * A tag such as “City: Konya”; pressing it opens the values and its cross removes the filter.
 */
@Composable
private fun FilterTag(filter: TableFilter, table: TureviaTable, open: () -> Unit) = Row(
    Modifier.background(Turevia.colors.selected, RoundedCornerShape(TureviaSize.controlRadius)),
    verticalAlignment = Alignment.CenterVertically,
) {
    TureviaButton(filter.label, Modifier.weight(1f, fill = false), TureviaButtonKind.Quiet, onClick = open)
    TureviaIconButton(TureviaIcon.Close, "${Turevia.words.remove}: ${filter.heading}") {
        table.change { removeFilter(filter.id) }
    }
}

@Composable
private fun FilterSheet(filter: TableFilter, table: TureviaTable, onClose: () -> Unit) {
    if (filter.first.isEmpty()) {
        ListSheet(filter.heading, onClose) {
            for ((id, label) in filter.options) {
                val on = id in filter.chosen
                val side = Modifier.fillMaxWidth().padding(horizontal = TureviaSize.gap * 2)
                Tick(on, true, Role.Checkbox, { table.change { toggleChoice(filter.id, id) } }, side) {
                    Checkbox(on, null)
                    Text(label, Modifier.weight(1f))
                }
            }
        }
        return
    }
    val form = remember(filter.id) { TureviaForm(table.core.limits(filter.id)) }
    val typed = form.read { values() }
    LaunchedEffect(typed) { table.change { setLimits(filter.id, form.core) } }
    Sheet(filter.heading, onClose) { hide ->
        Column(
            Modifier
                .verticalScroll(rememberScrollState())
                .navigationBarsPadding()
                .imePadding()
                .padding(horizontal = TureviaSize.gap * 2)
                .padding(bottom = TureviaSize.gap * 2),
            Arrangement.spacedBy(TureviaSize.gap),
        ) {
            SheetTitle(filter.heading)
            // Kaydedilecek bir şey yoktur; yazılan listeyi hemen süzer.
            // There is nothing to save; what is typed narrows the list at once.
            TureviaFormView(form, onSave = {
                form.finish(true)
                hide()
            }) {
                TureviaField("first", filter.first)
                TureviaField("last", filter.last)
                TureviaSubmit(Turevia.words.ok)
            }
        }
    }
}
