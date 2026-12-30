package io.github.atifdag.turevia

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

private val BESIDE = 640.dp

/**
 * Liste ile açık olanı yerleştirir: geniş ekranda yan yana, dar ekranda açılan listenin yerine geçer
 * ve geri hareketi listeye döner.
 * Places the list and the open one: side by side on a wide screen; on a narrow one the open one takes
 * the place of the list and the back gesture returns to the list.
 *
 * @param page `beside` doğruysa geri düğmesi gerekmez.
 * No back button is needed if `beside` is true.
 */
@Composable
internal fun InboxFrame(
    open: Boolean,
    modifier: Modifier,
    onBack: () -> Unit,
    list: @Composable () -> Unit,
    page: @Composable (beside: Boolean) -> Unit,
) = BoxWithConstraints(modifier.fillMaxSize().imePadding()) {
    if (maxWidth >= BESIDE) {
        Row(horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap * 2)) {
            Box(Modifier.width(320.dp)) { list() }
            Box(Modifier.weight(1f).fillMaxHeight().panel().padding(TureviaSize.gap * 2)) { page(true) }
        }
    } else {
        // Liste, açılan kapanınca kaldığı yerde durur.
        // The list stays where it was when the open one is closed.
        val states = rememberSaveableStateHolder()
        BackHandler(open, onBack)
        if (open) page(false) else states.SaveableStateProvider("list", list)
    }
}

/**
 * Arama kutusu, süzgeç ve satırlar.
 * The search box, the filter and the rows.
 */
@Composable
internal fun InboxList(
    lines: List<InboxLine>,
    empty: Pair<TureviaIcon, String>,
    onSearch: (String) -> Unit,
    onOpen: (String) -> Unit,
    lead: @Composable () -> Unit = {},
    tools: @Composable () -> Unit,
) = Column(verticalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
    var query by rememberSaveable(stateSaver = TextFieldValue.Saver) { mutableStateOf(TextFieldValue()) }
    Row(
        horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        SearchBox(Turevia.words.search, query, Modifier.weight(1f)) {
            if (it.text != query.text) onSearch(it.text)
            query = it
        }
        // Kutunun üstünde adının yeri vardır; düğme kutunun kendisiyle ortalanır.
        // There is a place for its name above the box; the button is centered with the box itself.
        Box(Modifier.padding(top = TureviaSize.gap)) { lead() }
    }
    tools()
    if (lines.isEmpty()) return@Column TureviaEmpty(empty.second, icon = empty.first)
    LazyColumn(Modifier.weight(1f, fill = false).panel().clip(RoundedCornerShape(TureviaSize.panelRadius))) {
        itemsIndexed(lines, { _, line -> line.id }) { at, line ->
            if (at > 0) TureviaSeparator()
            InboxRow(line) { onOpen(line.id) }
        }
    }
}

@Composable
private fun InboxRow(line: InboxLine, onOpen: () -> Unit) {
    val colors = Turevia.colors
    val source = remember { MutableInteractionSource() }
    val weight = if (line.unread > 0) FontWeight.SemiBold else FontWeight.Normal
    val small = MaterialTheme.typography.bodySmall
    Row(
        Modifier
            .fillMaxWidth()
            .focusRing(keyboardFocus(source), 0.dp, inside = true)
            .background(if (line.open) colors.selected else Color.Transparent)
            .selectable(line.open, source, null, role = Role.Button, onClick = onOpen)
            .clearAndSetSemantics {
                contentDescription = line.told
                selected = line.open
                role = Role.Button
                onClick { onOpen(); true }
            }
            .padding(TureviaSize.gap * 1.5f),
        Arrangement.spacedBy(TureviaSize.gap * 1.5f),
    ) {
        Face(line.name, null)
        Column(Modifier.weight(1f)) {
            Row(horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
                Short(line.name, Modifier.weight(1f).alignByBaseline(), fontWeight = weight)
                Text(line.time, Modifier.alignByBaseline(), color = colors.muted, style = small)
            }
            line.subject?.let { Short(it, fontWeight = weight) }
            Row(
                horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap / 2),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Short(line.text, Modifier.weight(1f), color = colors.muted)
                if (line.hasFiles) TureviaIcon(TureviaIcon.Attach, color = colors.muted, size = 16.dp)
                if (line.starred) TureviaIcon(TureviaIcon.Star, color = colors.warning, size = 16.dp)
                // E-posta tek iletidir; okunmamışı sayı değil nokta gösterir.
                // An email is one message; a dot, not a number, shows that it is unread.
                if (line.unread > 0 && line.subject != null) {
                    Box(Modifier.size(10.dp).background(colors.accent, CircleShape))
                } else if (line.unread > 0) {
                    TureviaBadge(badgeText(line.unread.toUInt(), Turevia.language), active = true)
                }
            }
        }
    }
}

/**
 * Tek satırlık yazı; sığmazsa sonu kısalır.
 * Text on one line; its end is cut if it does not fit.
 */
@Composable
private fun Short(
    text: String,
    modifier: Modifier = Modifier,
    color: Color = Color.Unspecified,
    fontWeight: FontWeight? = null,
) = Text(text, modifier, color, fontWeight = fontWeight, maxLines = 1, overflow = TextOverflow.Ellipsis)

/**
 * Açık olanın başı: dar ekranda geri düğmesi, kişi, ad ve düğmeler.
 * The head of the open one: a back button on a narrow screen, the person, the name and buttons.
 */
@Composable
internal fun InboxHead(name: String, onBack: (() -> Unit)?, note: String? = null, tools: @Composable () -> Unit = {}) = Row(
    Modifier.fillMaxWidth(),
    Arrangement.spacedBy(TureviaSize.gap),
    Alignment.CenterVertically,
) {
    if (onBack != null) TureviaIconButton(TureviaIcon.ChevronStart, Turevia.words.back, onClick = onBack)
    Box(Modifier.clearAndSetSemantics {}) { Face(name, null) }
    Column(Modifier.weight(1f)) {
        Text(name, Modifier.semantics { heading() }, fontWeight = FontWeight.SemiBold)
        note?.let { Text(it, color = Turevia.colors.muted, style = MaterialTheme.typography.bodySmall) }
    }
    tools()
}

/**
 * Bir şey açık değilken sayfanın yerinde duran söz.
 * The words that stand in place of the page while nothing is open.
 */
@Composable
internal fun InboxNone(text: String) = Box(Modifier.fillMaxSize(), Alignment.Center) {
    Text(text, color = Turevia.colors.muted, textAlign = TextAlign.Center)
}
