package io.github.atifdag.turevia

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Checkbox
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.Text
import androidx.compose.material3.TriStateCheckbox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * Ekrandaki tablo. Kayıtları ve kuralları Rust'taki [core] taşır; [change] ile yapılan değişikliği
 * ekran görür.
 * The table on the screen. Its records and rules are in [core], in Rust; the screen sees a change
 * made with [change].
 *
 * @param name sütunların ve sayfa boyunun [store] içinde saklanacağı ad; verilmezse saklanmaz.
 * The name under which the columns and the page size are kept in [store]; they are not kept if it
 * is not given.
 */
@Stable
class TureviaTable(val core: PhoneTable, private val name: String? = null, private val store: TureviaStore? = null) {
    private var version by mutableIntStateOf(0)

    init {
        name?.let { store?.read(it) }?.let(core::setLayout)
    }

    /**
     * Tablonun ekranda görünen hâli.
     * The table as it is seen on the screen.
     */
    val state: TableState by derivedStateOf {
        version
        core.state()
    }

    /**
     * Tabloyu veya kayıtlarını değiştirir ve ekranı yeniler.
     * Changes the table or its records and refreshes the screen.
     */
    fun <T> change(act: PhoneTable.() -> T): T {
        val before = core.layout()
        return core.act().also {
            version++
            val now = core.layout()
            if (name != null && now != before) store?.write(name, now)
        }
    }

    /**
     * Sunucudaki kayıtları yeniden ister; kayıt eklenince, değişince veya silinince çağrılır.
     * Asks the server for the records again; called when a record is added, changed or deleted.
     */
    fun reload() = change { reload() }

    /**
     * Bekleyen soruyu arka planda sunucuya gönderir ve yanıtı ekrana getirir.
     * Sends the waiting query to the server in the background and brings the answer to the screen.
     */
    internal suspend fun load() {
        if (!core.state().waiting) return
        try {
            withContext(Dispatchers.IO) { core.load() }
        } finally {
            version++
        }
    }
}

/**
 * Tabloyu bir kez kurar ve ekran döndürülünce de korur. Dil değişince yazıları da değişir.
 * Builds the table once and keeps it when the screen is rotated too. When the language changes, its
 * texts change too.
 *
 * @param make uygulamanın Rust paketindeki, tabloyu kuran işlev.
 * The function in the app's Rust package that builds the table.
 */
@Composable
fun rememberTureviaTable(make: (Language) -> PhoneTable): TureviaTable = tableOf(null, make)

/**
 * [name] adıyla saklanan tablo: kullanıcının seçtiği sütunlar ve sayfa boyu sonraki açılışta da
 * gelir. Ad, uygulamada tek olmalıdır.
 * A table kept under [name]: the columns and the page size the user chose come back at the next
 * start too. The name must be unique in the app.
 */
@Composable
fun rememberTureviaTable(name: String, make: (Language) -> PhoneTable): TureviaTable = tableOf(name, make)

@Composable
private fun tableOf(name: String?, make: (Language) -> PhoneTable): TureviaTable {
    val (language, store) = Turevia.language to Turevia.store
    val table = retain(name) { TureviaTable(make(language), name, store) }
    remember(table, language) { table.change { changeLanguage(language) } }
    return table
}

/**
 * Kaydın üstünde yapılan bir iş.
 * Something done on a record.
 *
 * @param onClick kaydın kısa adını alır.
 * Takes the short name of the record.
 */
class TureviaRowAction(
    val label: String,
    val icon: TureviaIcon,
    val danger: Boolean = false,
    val onClick: (String) -> Unit,
)

/**
 * Kayıtların listesi: ilk sütun kaydın başlığıdır, öteki sütunlar adlarıyla altında durur.
 * The list of the records: the first column is the title of the record and the other columns stand
 * below it with their names.
 *
 * @param label ekran okuyucuda okunan adı.
 * Its name read by the screen reader.
 * @param actions kayıt başına işler; ikiden çoksa tek düğmenin menüsünde durur.
 * The work done on each record; if there are more than two they are in the menu of one button.
 * @param pickable kayıtlar seçilebilir mi?
 * Can the records be chosen?
 * @param busy kayıtlar yüklenirken doğru verilir; kayıtlarını sunucudan kendisi isteyen tabloda gerekmez.
 * Given as true while the records are loading; not needed for a table that asks the server itself.
 * @param empty hiç kayıt yokken yazan yazı.
 * The text written when there are no records at all.
 * @param onOpen başlığa basılınca kaydın kısa adını alır.
 * Takes the short name of the record when its title is pressed.
 * @param draw verilen değeri başka parçayla çizmek isteyen uygulama onu döndürür; `null` ise yazısı
 * görünür.
 * An app that wants to draw the given value with another part returns it; with `null` its text is
 * seen.
 * @param tools listenin üstündeki düğmeler.
 * The buttons above the list.
 */
@Composable
fun TureviaTableView(
    label: String,
    table: TureviaTable,
    modifier: Modifier = Modifier,
    actions: List<TureviaRowAction> = emptyList(),
    pickable: Boolean = false,
    busy: Boolean = false,
    empty: String? = null,
    onOpen: ((String) -> Unit)? = null,
    draw: (TableValue) -> (@Composable () -> Unit)? = { null },
    tools: @Composable RowScope.() -> Unit = {},
) {
    val state = table.state
    val words = Turevia.words
    val top = remember { BringIntoViewRequester() }
    val loading = busy || state.waiting
    LaunchedEffect(table, state.asked) { table.load() }
    Column(modifier.panel()) {
        Named(label) { TopBar(table, pickable, Modifier.bringIntoViewRequester(top), tools) }
        Box(Modifier.fillMaxWidth().height(2.dp)) {
            if (loading) LinearProgressIndicator(Modifier.fillMaxWidth().semantics { contentDescription = words.loading })
        }
        for (record in state.records) {
            TureviaSeparator()
            Record(record, table, actions, pickable, onOpen, draw)
        }
        val fault = if (state.failed) remember(state) { table.core.fault() } else null
        if (fault != null) {
            TureviaFault(fault, Modifier.padding(TureviaSize.gap * 2), onRetry = { table.change { retry() } })
        } else if (state.records.isEmpty()) {
            val inside = Modifier.padding(TureviaSize.gap * 2)
            if (loading) {
                TureviaSkeleton(5, inside)
            } else {
                val title = if (state.narrowed) words.noResults else empty ?: words.noRecords
                TureviaEmpty(
                    title,
                    inside,
                    icon = TureviaIcon.Search,
                    action = if (state.narrowed) {
                        { TureviaButton(words.clear) { table.change { clearFilters() } } }
                    } else {
                        null
                    },
                )
            }
        }
        TureviaSeparator()
        Pages(table, loading, top)
    }
}

/**
 * Tablonun adını üstündeki düğme sırasına başlık olarak verir. Ad tablonun tamamına verilirse
 * TalkBack ekrandan uzun bir alanda durur ve adın neye ait olduğu anlaşılmaz.
 * Gives the name of the table to the row of buttons above it as a heading. If the name were given to
 * the whole table, TalkBack would stop on an area taller than the screen and it would not be clear
 * what the name belongs to.
 */
@Composable
internal fun Named(label: String, bar: @Composable () -> Unit) = Box(Modifier.fillMaxWidth().heightIn(min = 1.dp)) {
    Box(
        Modifier.matchParentSize().semantics {
            contentDescription = label
            heading()
        },
    )
    bar()
}

/**
 * Sayfayı seçme, seçim sayısı, sıralama ve sütun pencereleri, uygulamanın düğmeleri.
 * Choosing the page, the number of chosen records, the sorting and column windows and the buttons of
 * the app.
 */
@Composable
private fun TopBar(table: TureviaTable, pickable: Boolean, modifier: Modifier, tools: @Composable RowScope.() -> Unit) {
    val state = table.state
    val words = Turevia.words
    var sorting by rememberSaveable { mutableStateOf(false) }
    var choosing by rememberSaveable { mutableStateOf(false) }
    Row(
        modifier.fillMaxWidth().padding(horizontal = TureviaSize.gap),
        Arrangement.spacedBy(TureviaSize.gap / 2),
        Alignment.CenterVertically,
    ) {
        if (pickable) {
            val page = when (state.pagePicked) {
                true -> ToggleableState.On
                false -> ToggleableState.Off
                null -> ToggleableState.Indeterminate
            }
            TriStateCheckbox(
                page,
                { table.change { pickPage() } },
                Modifier.semantics { contentDescription = words.selectAll },
                enabled = state.records.isNotEmpty(),
            )
        }
        Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically) {
            if (state.picked > 0) {
                val count = mapOf("count" to TextValue.Number(state.picked.toLong()))
                Text(
                    fillText(words.picked, Turevia.language, count),
                    Modifier.weight(1f, fill = false).semantics { liveRegion = LiveRegionMode.Polite },
                    fontWeight = FontWeight.SemiBold,
                )
                TureviaIconButton(TureviaIcon.Close, words.clear) { table.change { clearPicked() } }
            }
        }
        if (state.columns.any { it.sortable }) TureviaIconButton(TureviaIcon.Sort, words.sort) { sorting = true }
        if (state.columns.size > 1) TureviaIconButton(TureviaIcon.Columns, words.columns) { choosing = true }
        tools()
    }
    if (sorting) SortSheet(table) { sorting = false }
    if (choosing) ColumnSheet(table) { choosing = false }
}

@Composable
private fun Record(
    record: TableRecord,
    table: TureviaTable,
    actions: List<TureviaRowAction>,
    pickable: Boolean,
    onOpen: ((String) -> Unit)?,
    draw: (TableValue) -> (@Composable () -> Unit)?,
) {
    val accent = Turevia.colors.accent
    val rtl = Turevia.language.rightToLeft
    val mark = Modifier.drawBehind {
        if (record.picked) {
            val line = Size(3.dp.toPx(), size.height)
            drawRect(accent, Offset(if (rtl) size.width - line.width else 0f, 0f), line)
        }
    }
    Column(mark.fillMaxWidth().padding(horizontal = TureviaSize.gap).padding(bottom = TureviaSize.gap)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            if (pickable) {
                Checkbox(
                    record.picked,
                    { table.change { pick(record.id) } },
                    Modifier.semantics { contentDescription = record.title },
                )
            }
            val open = onOpen?.let { Modifier.clickable(role = Role.Button) { it(record.id) } } ?: Modifier
            Box(
                open.weight(1f).heightIn(min = TureviaSize.touch).padding(horizontal = TureviaSize.gap),
                Alignment.CenterStart,
            ) { Text(record.title, color = if (onOpen == null) LocalContentColor.current else accent, fontWeight = FontWeight.SemiBold) }
            RowActions(record, actions)
        }
        for (value in record.values) {
            Row(
                Modifier
                    .semantics(mergeDescendants = true) {}
                    .fillMaxWidth()
                    .heightIn(min = 28.dp)
                    .padding(horizontal = TureviaSize.gap),
                Arrangement.spacedBy(TureviaSize.gap * 2),
                Alignment.CenterVertically,
            ) {
                Text(value.heading, Modifier.weight(1f), color = Turevia.colors.muted)
                draw(value)?.invoke() ?: Text(value.text, Modifier.weight(1f), textAlign = TextAlign.End)
            }
        }
    }
}

@Composable
private fun RowActions(record: TableRecord, actions: List<TureviaRowAction>) {
    if (actions.size <= 2) {
        for (one in actions) TureviaIconButton(one.icon, "${one.label}: ${record.title}") { one.onClick(record.id) }
        return
    }
    var open by rememberSaveable { mutableStateOf(false) }
    val named = mapOf("name" to TextValue.Text(record.title))
    TureviaIconButton(TureviaIcon.More, fillText(Turevia.words.optionsOf, Turevia.language, named)) { open = true }
    if (!open) return
    ListSheet(record.title, { open = false }) { hide ->
        for (one in actions) {
            val ink = if (one.danger) Turevia.colors.danger else LocalContentColor.current
            Option(
                Modifier.clickable(role = Role.Button) {
                    hide()
                    one.onClick(record.id)
                },
            ) {
                TureviaIcon(one.icon, color = ink)
                Text(one.label, Modifier.weight(1f), color = ink)
            }
        }
    }
}

/**
 * Başlığı ve kayan satırları olan pencere.
 * A window with a title and rows that scroll.
 */
@Composable
internal fun ListSheet(title: String, onClose: () -> Unit, rows: @Composable (hide: () -> Unit) -> Unit) =
    Sheet(title, onClose) { hide ->
        Column(Modifier.verticalScroll(rememberScrollState()).navigationBarsPadding().padding(bottom = TureviaSize.gap)) {
            SheetTitle(title, Modifier.padding(horizontal = TureviaSize.gap * 2).padding(bottom = TureviaSize.gap))
            rows(hide)
        }
    }

/**
 * Birden çok sütuna göre sıralama; her basışta artan, azalan ve sırasız arasında geçer.
 * Sorting by more than one column; each press moves between ascending, descending and unsorted.
 */
@Composable
private fun SortSheet(table: TureviaTable, onClose: () -> Unit) {
    val words = Turevia.words
    val accent = Turevia.colors.accent
    ListSheet(words.sort, onClose) {
        for (column in table.state.columns.filter { it.sortable }) {
            val told = when (column.up) {
                true -> words.ascending
                false -> words.descending
                null -> ""
            }
            Option(
                Modifier
                    .clickable(role = Role.Button) { table.change { sort(column.id) } }
                    .semantics {
                        selected = column.up != null
                        stateDescription = told
                    },
            ) {
                Text(column.heading, Modifier.weight(1f))
                column.up?.let {
                    column.rank?.let { rank -> Text("$rank", color = accent) }
                    TureviaIcon(if (it) TureviaIcon.ArrowUp else TureviaIcon.ArrowDown, color = accent)
                }
            }
        }
    }
}

/**
 * Sütunları gizleme ve sıralarını değiştirme.
 * Hiding the columns and changing their order.
 */
@Composable
private fun ColumnSheet(table: TureviaTable, onClose: () -> Unit) {
    val words = Turevia.words
    val columns = table.state.columns
    ListSheet(words.columns, onClose) {
        val first = mapOf("name" to TextValue.Text(columns.first().heading))
        Text(
            fillText(words.alwaysShown, Turevia.language, first),
            Modifier.padding(horizontal = TureviaSize.gap * 2),
            color = Turevia.colors.muted,
        )
        columns.forEachIndexed { at, column ->
            if (at == 0) return@forEachIndexed
            val move = { by: Int -> table.change { moveColumn(column.id, by) } }
            Option(Modifier) {
                val show = { on: Boolean -> table.change { showColumn(column.id, on) } }
                Tick(column.visible, true, Role.Checkbox, show, Modifier.weight(1f)) {
                    Checkbox(column.visible, null)
                    Text(column.heading, Modifier.weight(1f))
                }
                TureviaIconButton(TureviaIcon.ChevronUp, "${column.heading}: ${words.moveUp}", enabled = at > 1) { move(-1) }
                TureviaIconButton(
                    TureviaIcon.ChevronDown,
                    "${column.heading}: ${words.moveDown}",
                    enabled = at < columns.lastIndex,
                ) { move(1) }
            }
        }
    }
}

/**
 * Sayfanın yeri, sayfa düğmeleri ve sayfadaki kayıt sayısı.
 * The place of the page, the page buttons and the number of records on a page.
 */
@Composable
private fun Pages(table: TureviaTable, busy: Boolean, top: BringIntoViewRequester) {
    val state = table.state
    val words = Turevia.words
    val scope = rememberCoroutineScope()
    var sizing by rememberSaveable { mutableStateOf(false) }
    val open = { page: Int ->
        table.change { openPage(page) }
        // Yeni sayfa baştan okunur.
        // The new page is read from its start.
        scope.launch { top.bringIntoView() }
        Unit
    }
    val button = @Composable { icon: TureviaIcon, label: String, page: Int ->
        TureviaIconButton(icon, label, enabled = !busy && page != state.page && page in 0..<state.pages) { open(page) }
    }
    val last = state.pages - 1
    FlowRow(
        Modifier.fillMaxWidth().padding(horizontal = TureviaSize.gap),
        Arrangement.SpaceBetween,
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            state.place,
            Modifier.padding(horizontal = TureviaSize.gap).semantics { liveRegion = LiveRegionMode.Polite },
            color = Turevia.colors.muted,
            style = LocalTextStyle.current.copy(textDirection = TextDirection.Ltr),
        )
        if (state.grows) {
            if (state.more) TureviaButton(words.showMore, busy = busy) { table.change { loadMore() } }
            return@FlowRow
        }
        Row {
            button(TureviaIcon.First, words.firstPage, 0)
            button(TureviaIcon.ChevronStart, words.previousPage, state.page - 1)
            button(TureviaIcon.ChevronEnd, words.nextPage, state.page + 1)
            button(TureviaIcon.Last, words.lastPage, if (state.lastKnown) last else state.page)
        }
        if (state.sizes.size > 1) {
            TureviaButton("${words.rowsPerPage}: ${state.size}", kind = TureviaButtonKind.Quiet) { sizing = true }
        }
    }
    if (!sizing) return
    ListSheet(words.rowsPerPage, { sizing = false }) { hide ->
        for (size in state.sizes) {
            val chosen = size == state.size
            Option(
                Modifier
                    .clickable(role = Role.RadioButton) {
                        table.change { setSize(size) }
                        hide()
                    }
                    .semantics { selected = chosen },
            ) {
                Text("$size", Modifier.weight(1f))
                if (chosen) TureviaIcon(TureviaIcon.Check, color = Turevia.colors.accent)
            }
        }
    }
}
