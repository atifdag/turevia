package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration

/**
 * Ekrandaki hesap tablosu. Kayıtları ve kuralları Rust'taki [core] taşır; [change] ile yapılan
 * değişikliği ekran görür.
 * The sheet on the screen. Its records and rules are in [core], in Rust; the screen sees a change
 * made with [change].
 */
@Stable
class TureviaSheet(val core: PhoneSheet) {
    private var version by mutableIntStateOf(0)

    /**
     * Tablonun ekranda görünen hâli.
     * The sheet as it is seen on the screen.
     */
    val state: SheetState by derivedStateOf {
        version
        core.state()
    }

    /**
     * Tabloyu değiştirir ve ekranı yeniler.
     * Changes the sheet and refreshes the screen.
     */
    fun <T> change(act: PhoneSheet.() -> T): T = core.act().also { version++ }
}

/**
 * Hesap tablosunu bir kez kurar ve ekran döndürülünce de korur. Dil değişince yazıları da değişir.
 * Builds the sheet once and keeps it when the screen is rotated too. When the language changes, its
 * texts change too.
 *
 * @param make uygulamanın Rust paketindeki, tabloyu kuran işlev.
 * The function in the app's Rust package that builds the sheet.
 */
@Composable
fun rememberTureviaSheet(make: (Language) -> PhoneSheet): TureviaSheet {
    val language = Turevia.language
    val sheet = retain { TureviaSheet(make(language)) }
    remember(sheet, language) { sheet.change { changeLanguage(language) } }
    return sheet
}

/**
 * Düzenlenen hesap tablosu. Değere basınca altta tek hücrenin kutusu açılır; değişen ve hatalı hücre
 * listede belli olur.
 * The sheet that is edited. Pressing a value opens the box of that one cell below; a cell that is
 * changed or has an error can be told apart in the list.
 *
 * @param label ekran okuyucuda okunan adı.
 * Its name read by the screen reader.
 * @param busy kayıt sürerken doğru verilir; tablo değişmez.
 * Given as true while saving; the sheet does not change.
 * @param tools tablonun üstündeki düğmeler.
 * The buttons above the sheet.
 * @param onSave kaydedilecek değişiklik varsa ve bütün hücreler doğruysa çalışır.
 * Runs if there are changes to save and all the cells are right.
 */
@Composable
fun TureviaSheetView(
    label: String,
    sheet: TureviaSheet,
    modifier: Modifier = Modifier,
    busy: Boolean = false,
    tools: @Composable RowScope.() -> Unit = {},
    onSave: () -> Unit,
) {
    val state = sheet.state
    val words = Turevia.words
    // Açık hücre: kaydın ve sütunun sırası; hücre açık değilse kayıt eksidir.
    // The open cell: the place of the record and of the column; the record is negative if no cell is
    // open.
    var row by rememberSaveable { mutableIntStateOf(-1) }
    var column by rememberSaveable { mutableIntStateOf(0) }
    val open = { spot: SheetSpot ->
        row = spot.row
        column = spot.column
    }
    Column(modifier.panel().semantics { contentDescription = label }) {
        Row(
            Modifier.fillMaxWidth().padding(horizontal = TureviaSize.gap),
            Arrangement.End,
            Alignment.CenterVertically,
        ) {
            state.fresh?.let { fresh ->
                TureviaButton(words.newRecord, kind = TureviaButtonKind.Quiet, icon = TureviaIcon.Add, enabled = !busy) {
                    open(fresh)
                }
            }
            tools()
        }
        for (record in state.records) {
            TureviaSeparator()
            Record(record, sheet, busy) { open(SheetSpot(record.row, it)) }
        }
        if (state.records.isEmpty()) {
            TureviaEmpty(words.noRecords, Modifier.padding(TureviaSize.gap * 2), icon = TureviaIcon.File)
        }
        TureviaSeparator()
        Bottom(sheet, busy) {
            when (val pressed = sheet.core.pressSave()) {
                is SheetPressed.Wrong -> open(pressed.spot)
                SheetPressed.Ready -> onSave()
                SheetPressed.Nothing -> Unit
            }
        }
    }
    if (row >= 0) CellSheet(sheet, row, column) { row = -1 }
}

@Composable
private fun Record(record: SheetRecord, sheet: TureviaSheet, busy: Boolean, open: (Int) -> Unit) {
    val words = Turevia.words
    val title = record.cells.first()
    Column(Modifier.fillMaxWidth().padding(horizontal = TureviaSize.gap).padding(bottom = TureviaSize.gap)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Cell(title, record.removed, busy, Modifier.weight(1f), { open(title.column) }) { ink ->
                Text(
                    title.text,
                    Modifier.weight(1f),
                    color = ink,
                    fontWeight = FontWeight.SemiBold,
                    textDecoration = line(record.removed),
                )
            }
            val remove = if (record.removed) words.keepRow else words.removeRow
            val icon = if (record.removed) TureviaIcon.Undo else TureviaIcon.Delete
            TureviaIconButton(icon, "$remove: ${title.text}", enabled = !busy) { sheet.change { remove(record.row) } }
        }
        for (cell in record.cells.drop(1)) {
            val on = cell.on
            if (on == null) {
                Cell(cell, record.removed, busy, Modifier, { open(cell.column) }) { ink ->
                    Text(cell.heading, Modifier.weight(1f), color = Turevia.colors.muted)
                    Text(
                        cell.text,
                        Modifier.weight(1f),
                        color = ink,
                        textAlign = TextAlign.End,
                        textDecoration = line(record.removed),
                    )
                }
            } else {
                val able = cell.editable && !busy
                Row(
                    Modifier
                        .toggleable(on, able, Role.Switch) { sheet.change { turn(record.row, cell.column) } }
                        .fillMaxWidth()
                        .heightIn(min = TureviaSize.touch)
                        .padding(horizontal = TureviaSize.gap),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(cell.heading, Modifier.weight(1f), color = Turevia.colors.muted)
                    Switch(on, null, enabled = able)
                }
            }
        }
    }
}

private fun line(removed: Boolean) = if (removed) TextDecoration.LineThrough else null

/**
 * Basınca açılan değer; altında önceki değeri veya hatası yazar.
 * A value that opens when pressed; its value before or its error is written below it.
 */
@Composable
private fun Cell(
    cell: SheetCell,
    removed: Boolean,
    busy: Boolean,
    modifier: Modifier,
    open: () -> Unit,
    content: @Composable RowScope.(Color) -> Unit,
) {
    val colors = Turevia.colors
    val shape = RoundedCornerShape(TureviaSize.itemRadius)
    val ground = if (cell.before != null && !removed) colors.selected else Color.Transparent
    val note = cell.error ?: cell.before?.let {
        fillText(Turevia.words.oldValue, Turevia.language, mapOf("value" to TextValue.Text(it.ifEmpty { "-" })))
    }
    Column(
        modifier
            .fillMaxWidth()
            .background(ground, shape)
            .clickable(cell.editable && !busy, Turevia.words.edit, Role.Button, onClick = open)
            .semantics { cell.error?.let { error(it) } }
            .heightIn(min = TureviaSize.touch)
            .padding(horizontal = TureviaSize.gap),
        Arrangement.Center,
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap * 2),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            content(if (cell.error != null) colors.danger else if (removed) colors.muted else colors.text)
        }
        if (note != null && !removed) {
            Text(
                note,
                Modifier.fillMaxWidth(),
                color = if (cell.error != null) colors.danger else colors.muted,
                style = MaterialTheme.typography.bodySmall,
            )
        }
    }
}

@Composable
private fun Bottom(sheet: TureviaSheet, busy: Boolean, save: () -> Unit) {
    val state = sheet.state
    val words = Turevia.words
    FlowRow(
        Modifier.fillMaxWidth().padding(TureviaSize.gap),
        Arrangement.spacedBy(TureviaSize.gap, Alignment.End),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        if (state.changed > 0) {
            val count = mapOf("count" to TextValue.Number(state.changed.toLong()))
            Text(
                fillText(words.changedRows, Turevia.language, count),
                Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                color = Turevia.colors.muted,
            )
        }
        TureviaIconButton(TureviaIcon.Undo, words.undo, enabled = state.canUndo && !busy) { sheet.change { undo() } }
        TureviaButton(words.dropChanges, kind = TureviaButtonKind.Quiet, enabled = state.changed > 0 && !busy) {
            sheet.change { discard() }
        }
        TureviaButton(
            words.save,
            kind = TureviaButtonKind.Primary,
            icon = TureviaIcon.Save,
            enabled = state.changed > 0,
            busy = busy,
            onClick = save,
        )
    }
}

/**
 * Tek hücrenin kutusu. Değer kuralına uyunca hücreye yazılır.
 * The box of one cell. The value is written into the cell when it fits its rule.
 */
@Composable
private fun CellSheet(sheet: TureviaSheet, row: Int, column: Int, onClose: () -> Unit) {
    val heading = sheet.state.headings[column]
    // Kutu açılınca imleç içindedir; kullanıcı hemen yazar.
    // The cursor is in the box when it opens; the user types at once.
    val form = remember(row, column) { TureviaForm(sheet.core.form(row, column)).apply { wanted = "value" } }
    val options = remember(column) { sheet.core.options(column).map { it.id to it.label } }
    Sheet(heading, onClose) { hide ->
        Column(
            Modifier
                .verticalScroll(rememberScrollState())
                .navigationBarsPadding()
                .imePadding()
                .padding(horizontal = TureviaSize.gap * 2)
                .padding(bottom = TureviaSize.gap * 2),
            Arrangement.spacedBy(TureviaSize.gap),
        ) {
            SheetTitle(heading)
            TureviaFormView(form, onSave = {
                sheet.change { put(row, column, form.core) }
                form.finish(true)
                hide()
            }) {
                Box { TureviaField("value", heading, options = options) }
                TureviaSubmit(Turevia.words.ok)
            }
        }
    }
}
