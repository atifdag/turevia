package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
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
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import kotlin.math.max

private const val INFORM = "inform"

/**
 * Bu sayıdan çok kişi varsa seçim aranarak yapılır.
 * With more people than this, they are chosen by searching.
 */
private const val FEW = 8

/**
 * Onay akışı düzenleyicisi. Noktalar yukarıdan aşağıya bağlı durur; basılan noktanın ayarları
 * pencerede açılır, aradaki düğme oraya yeni nokta ekler. Geçilen nokta yalnız okunur.
 * Approval flow editor. The steps stand tied from top to bottom; the settings of the pressed step open
 * in a window, and the button between adds a new step there. A passed step is only read.
 *
 * @param label ekran okuyucuda okunan adı.
 * Its name read by the screen reader.
 * @param start başlangıçta yazan söz; verilmezse “Başlangıç”.
 * The words written at the start; “Start” if not given.
 * @param locked akış yalnız okunur mu?
 * Is the flow only read?
 * @param onChange akış değişince çalışır.
 * Runs when the flow changes.
 */
@Composable
fun TureviaFlowEditor(
    label: String,
    flow: TureviaScreen<PhoneFlow>,
    modifier: Modifier = Modifier,
    start: String? = null,
    locked: Boolean = false,
    onChange: () -> Unit = {},
) = Column(
    modifier.fillMaxWidth().semantics { contentDescription = label },
    horizontalAlignment = Alignment.CenterHorizontally,
) {
    val words = Turevia.words
    val lines = flow.seen { lines(it) }
    var open by rememberSaveable { mutableStateOf<String?>(null) }
    var said by remember { mutableStateOf("") }
    val change = { act: PhoneFlow.() -> Boolean ->
        flow.change(act).also { if (it) onChange() }
    }
    End(start ?: words.flowStart)
    lines.forEachIndexed { at, line ->
        Between(!locked && flow.seen(at) { canAdd(at) }) {
            flow.change { add(at) }?.let {
                open = it
                onChange()
            }
        }
        Step(line) { open = line.id }
    }
    Between(!locked && flow.seen(lines.size) { canAdd(lines.size) }) {
        flow.change { add(lines.size) }?.let {
            open = it
            onChange()
        }
    }
    End(words.flowEnd)
    Spoken(said)

    val line = lines.firstOrNull { it.id == open } ?: return@Column
    val at = lines.indexOf(line)
    val close = { open = null }
    if (locked || !line.open) {
        TureviaDialog(line.name, close) {
            Details(line)
            if (!locked) Text(words.flowLocked, color = Turevia.colors.muted)
        }
        return@Column
    }
    key(line.id) {
        StepDialog(flow, line, close, { change { save(line.id, it) } }) {
            val move = { by: Int ->
                if (change { moveTo(line.id, at + by) }) said = "${line.name}, ${at + by + 1} / ${lines.size}"
            }
            TureviaIconButton(TureviaIcon.ArrowUp, words.moveUp, enabled = line.rises) { move(-1) }
            TureviaIconButton(TureviaIcon.ArrowDown, words.moveDown, enabled = line.sinks) { move(1) }
            TureviaButton(words.delete, icon = TureviaIcon.Delete, enabled = line.removable) {
                close()
                change { remove(line.id) }
            }
        }
    }
}

@Composable
private fun End(text: String) = Text(
    text,
    Modifier
        .background(Turevia.colors.selected, RoundedCornerShape(TureviaSize.panelRadius))
        .padding(TureviaSize.gap * 2, TureviaSize.gap),
    fontWeight = FontWeight.SemiBold,
    style = MaterialTheme.typography.bodySmall,
)

/**
 * Noktaların arasındaki çizgi ve üstündeki ekleme düğmesi.
 * The line between the steps and the add button over it.
 */
@Composable
private fun Between(adds: Boolean, onAdd: () -> Unit) {
    val colors = Turevia.colors
    val line = Modifier.drawBehind {
        drawLine(colors.control, Offset(size.width / 2, 0f), Offset(size.width / 2, size.height), 2.dp.toPx())
    }
    if (!adds) return Spacer(line.width(2.dp).height(TureviaSize.gap * 3))
    val shape = CircleShape
    Box(line.padding(vertical = TureviaSize.gap / 2).size(TureviaSize.touch), Alignment.Center) {
        val source = remember { MutableInteractionSource() }
        val name = Turevia.words.flowAdd
        Box(
            Modifier
                .size(TureviaSize.touch)
                .clickable(source, null, role = Role.Button, onClick = onAdd)
                .semantics { contentDescription = name },
            Alignment.Center,
        ) {
            Box(
                Modifier
                    .size(28.dp)
                    .focusRing(keyboardFocus(source), 14.dp)
                    .background(colors.surface, shape)
                    .border(1.dp, colors.control, shape),
                Alignment.Center,
            ) { TureviaIcon(TureviaIcon.Add, color = colors.accent, size = 16.dp) }
        }
    }
}

@Composable
private fun Step(line: FlowLine, onOpen: () -> Unit) {
    val colors = Turevia.colors
    val source = remember { MutableInteractionSource() }
    val shape = RoundedCornerShape(TureviaSize.panelRadius)
    val current = line.state?.tone == TureviaTone.Info.id
    Row(
        Modifier
            .widthIn(max = 480.dp)
            .fillMaxWidth()
            .focusRing(keyboardFocus(source), TureviaSize.panelRadius)
            .background(colors.surface, shape)
            .border(if (current) 2.dp else 1.dp, if (current) colors.accent else colors.line, shape)
            .clickable(source, null, role = Role.Button, onClick = onOpen)
            .clearAndSetSemantics {
                contentDescription = line.told
                role = Role.Button
                onClick { onOpen(); true }
            }
            .padding(TureviaSize.gap * 1.5f),
        Arrangement.spacedBy(TureviaSize.gap * 1.5f),
    ) {
        Box(
            Modifier.size(40.dp).background(if (line.passed) colors.success else colors.selected, CircleShape),
            Alignment.Center,
        ) { TureviaIcon(iconOf(line.icon), color = if (line.passed) colors.surface else colors.accent) }
        Column(Modifier.weight(1f), Arrangement.spacedBy(TureviaSize.gap / 2)) {
            Text(line.name, fontWeight = FontWeight.SemiBold)
            Details(line)
            line.state?.let { TureviaBadge(it.name, tone = markTone(it.tone)) }
        }
        if (line.people.isNotEmpty()) TureviaPeople(line.people)
    }
}

@Composable
private fun Details(line: FlowLine) {
    val small = MaterialTheme.typography.bodySmall
    for (detail in line.details) Text(detail, color = Turevia.colors.muted, style = small)
    line.warning?.let { Text(it, color = Turevia.colors.danger, style = small) }
}

@Composable
private fun StepDialog(
    flow: TureviaScreen<PhoneFlow>,
    line: FlowLine,
    onClose: () -> Unit,
    onSave: (PhoneForm) -> Unit,
    tools: @Composable () -> Unit,
) {
    val words = Turevia.words
    val form = rememberTureviaForm { flow.core.form(line.id, it) }
    val options = flow.seen(line.id) { options(line.id, it) }
    val pairs = { all: List<TableOption> -> all.map { it.id to it.label } }
    TureviaDialog(words.flowEdit, onClose) {
        TureviaFormView(form, onSave = {
            onSave(form.core)
            form.finish(true)
            onClose()
        }) {
            TureviaField("title", words.flowName, marked = false)
            TureviaField("kind", words.flowKind, options = pairs(options.kinds))
            val many = if (options.people.size > FEW) TureviaWidget.Search else TureviaWidget.Auto
            TureviaField("people", words.flowPeople, options = pairs(options.people), widget = many, marked = false)
            // Bilgilendirme yanıt beklemez; yanıtla ilgili ayarları da yoktur.
            // Informing waits for no answer, so it has no settings about the answer either.
            if (form.read { field("kind") }.chosen.firstOrNull() != INFORM) {
                TureviaField("answer", words.flowAnswer, options = pairs(options.answers), widget = TureviaWidget.Radios)
                TureviaField("days", words.flowDays, unit = words.dayUnit, marked = false)
                TureviaField("back", words.flowBack, options = pairs(options.backs))
            }
            FlowRow(horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
                tools()
                TureviaSubmit(words.save)
            }
        }
    }
}
