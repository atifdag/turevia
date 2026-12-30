package io.github.atifdag.turevia.gallery

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaBadge
import io.github.atifdag.turevia.TureviaConfirmDelete
import io.github.atifdag.turevia.TureviaDialog
import io.github.atifdag.turevia.TureviaExport
import io.github.atifdag.turevia.TureviaField
import io.github.atifdag.turevia.TureviaFields
import io.github.atifdag.turevia.TureviaFilterBar
import io.github.atifdag.turevia.TureviaFormView
import io.github.atifdag.turevia.TureviaIcon
import io.github.atifdag.turevia.TureviaIconButton
import io.github.atifdag.turevia.TureviaRowAction
import io.github.atifdag.turevia.TureviaSubmit
import io.github.atifdag.turevia.TureviaTable
import io.github.atifdag.turevia.TureviaTableView
import io.github.atifdag.turevia.TureviaWidget
import io.github.atifdag.turevia.rememberTureviaForm
import io.github.atifdag.turevia.rememberTureviaTable

/**
 * Müşteriler: aranan, süzülen ve sıralanan liste ile kaydın düzenlendiği pencere.
 * Customers: the list that is searched, filtered and sorted, and the window where a record is
 * edited.
 */
@Composable
internal fun Customers(texts: GalleryTexts) {
    val words = Turevia.words
    val table = rememberTureviaTable(::customerTable)
    // Yeni müşterinin kısa adı boştur.
    // The short name of a new customer is empty.
    var editing by rememberSaveable { mutableStateOf<String?>(null) }
    var deleting by rememberSaveable { mutableStateOf<String?>(null) }
    Heading(texts.customers)
    TureviaFilterBar(table)
    TureviaTableView(
        texts.customers,
        table,
        actions = listOf(
            TureviaRowAction(words.edit, TureviaIcon.Edit) { editing = it },
            TureviaRowAction(words.delete, TureviaIcon.Delete, danger = true) { deleting = it },
        ),
        pickable = true,
        onOpen = { editing = it },
        draw = { value ->
            if (value.column != "state") null else ({ TureviaBadge(value.text, active = value.choice == "active") })
        },
    ) {
        TureviaExport { table.core.report(texts.customers) }
        TureviaIconButton(TureviaIcon.Add, texts.addCustomer) { editing = "" }
    }
    editing?.let { EditCustomer(texts, table, it.ifEmpty { null }) { editing = null } }
    table.state.records.firstOrNull { it.id == deleting }?.let { record ->
        TureviaConfirmDelete(
            record.title,
            onDelete = {
                deleting = null
                table.change { deleteCustomer(this, record.id) }
            },
            onClose = { deleting = null },
        )
    }
}

@Composable
private fun EditCustomer(texts: GalleryTexts, table: TureviaTable, id: String?, close: () -> Unit) {
    val form = rememberTureviaForm { customerForm(it, table.core, id) }
    TureviaDialog(if (id == null) texts.addCustomer else texts.editCustomer, close) {
        TureviaFormView(form, onSave = {
            table.change { saveCustomer(this, form.core, id) }
            form.finish(true)
            close()
        }) {
            TureviaFields {
                for (field in customerFields(Turevia.language)) {
                    TureviaField(
                        field.name,
                        field.label,
                        options = field.options.named(),
                        widget = if (field.name == "active") TureviaWidget.Switch else TureviaWidget.Auto,
                    )
                }
            }
            TureviaSubmit(Turevia.words.save)
        }
    }
}
