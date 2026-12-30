package io.github.atifdag.turevia

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.collapse
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.expand
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/**
 * Sayfanın büyük başlığının yazı boyu.
 * The text size of the large heading of a page.
 */
internal val HEADING = 24.sp

/**
 * Sayfanın başlığı ve sonunda sayfanın düğmeleri.
 * The heading of the page, with the buttons of the page at its end.
 *
 * @param detail başlığın altındaki bir satır açıklama.
 * A line of explanation under the heading.
 * @param onBack verilirse geri oku çıkar; telefonun geri hareketi de bunu çalıştırır.
 * If given, a back arrow appears; the back gesture of the phone runs it too.
 */
@Composable
fun TureviaPageHeader(
    title: String,
    modifier: Modifier = Modifier,
    detail: String? = null,
    onBack: (() -> Unit)? = null,
    actions: (@Composable () -> Unit)? = null,
) {
    val colors = Turevia.colors
    BackHandler(onBack != null) { onBack?.invoke() }
    FlowRow(
        modifier.fillMaxWidth(),
        Arrangement.SpaceBetween,
        Arrangement.spacedBy(TureviaSize.gap),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            if (onBack != null) TureviaIconButton(TureviaIcon.ChevronStart, Turevia.words.back, onClick = onBack)
            Column {
                Text(
                    title,
                    Modifier.semantics { heading() },
                    color = colors.text.mix(colors.accent, 0.25f),
                    fontSize = HEADING,
                    style = MaterialTheme.typography.titleLarge,
                )
                if (detail != null) Text(detail, color = colors.muted)
            }
        }
        if (actions != null) {
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap),
                verticalArrangement = Arrangement.spacedBy(TureviaSize.gap),
            ) { actions() }
        }
    }
}

/**
 * Uzun sayfayı bölümlere ayıran sekmeler. Klavye odağı bir kez durur; sağ ve sol ok komşu sekmeyi
 * açar. Sığmayan sekmeler yana kaydırılır.
 * Tabs that divide a long page into sections. The keyboard focus stops once; the right and left
 * arrows open the neighboring tab. Tabs that do not fit are scrolled sideways.
 *
 * @param label ekran okuyucuda okunan adı.
 * The name read by the screen reader.
 * @param tabs değerler ve yazıları.
 * The values and their texts.
 * @param inner başka bir sekmenin içindeki sekmeler; hafif renkli bir şeritte durur.
 * Tabs inside another tab; they stand in a lightly colored strip.
 */
@Composable
fun <T> TureviaTabs(
    label: String,
    tabs: List<Pair<T, String>>,
    selected: T,
    onSelect: (T) -> Unit,
    modifier: Modifier = Modifier,
    inner: Boolean = false,
    content: @Composable ColumnScope.() -> Unit,
) = Column(modifier.fillMaxWidth()) {
    val colors = Turevia.colors
    val rtl = Turevia.language.rightToLeft
    val source = remember { MutableInteractionSource() }
    val now = tabs.indexOfFirst { it.first == selected }
    val strip = if (inner) {
        Modifier.background(colors.surface.mix(colors.accent, 0.09f)).padding(top = TureviaSize.gap)
    } else {
        Modifier
    }
    Row(
        Modifier
            .fillMaxWidth()
            .then(strip)
            .focusRing(keyboardFocus(source), TureviaSize.controlRadius, inside = true)
            .semantics {
                contentDescription = label
                tabs.getOrNull(now)?.let { stateDescription = it.second }
            }
            .selectableGroup()
            .onKeyEvent {
                // Yukarı ve aşağı ok sayfayı kaydırmak içindir.
                // The up and down arrows are for scrolling the page.
                val next = when (it.key) {
                    Key.DirectionRight -> now + if (rtl) -1 else 1
                    Key.DirectionLeft -> now + if (rtl) 1 else -1
                    Key.MoveHome -> 0
                    Key.MoveEnd -> tabs.lastIndex
                    else -> return@onKeyEvent false
                }
                if (it.type == KeyEventType.KeyDown && tabs.isNotEmpty()) onSelect(tabs[next.mod(tabs.size)].first)
                true
            }
            .focusable(interactionSource = source)
            .horizontalScroll(rememberScrollState())
            .padding(horizontal = if (inner) TureviaSize.gap else 0.dp),
        Arrangement.spacedBy(TureviaSize.gap / 2),
    ) {
        for ((value, text) in tabs) Tab(text, value == selected, inner) { onSelect(value) }
    }
    Spacer(Modifier.fillMaxWidth().height(if (inner) 1.dp else 2.dp).background(if (inner) colors.line else colors.accent))
    val shape = RoundedCornerShape(bottomStart = TureviaSize.panelRadius, bottomEnd = TureviaSize.panelRadius)
    val panel = if (inner) Modifier else Modifier.background(colors.surface, shape).border(1.dp, colors.line, shape)
    Column(
        panel.fillMaxWidth().padding(TureviaSize.gap * 2),
        Arrangement.spacedBy(TureviaSize.gap * 2),
        content = content,
    )
}

@Composable
private fun Tab(text: String, selected: Boolean, inner: Boolean, onSelect: () -> Unit) {
    val colors = Turevia.colors
    val round = if (inner) TureviaSize.controlRadius else TureviaSize.panelRadius
    val ground = when {
        !selected -> Brush.verticalGradient(listOf(Color.Transparent, Color.Transparent))
        inner -> Brush.verticalGradient(listOf(colors.surface, colors.surface))
        else -> Brush.verticalGradient(listOf(colors.accent.mix(colors.onAccent, 0.1f), colors.accent))
    }
    val place = remember { BringIntoViewRequester() }
    LaunchedEffect(selected) { if (selected) place.bringIntoView() }
    Box(
        Modifier
            .bringIntoViewRequester(place)
            .focusProperties { canFocus = false }
            .clip(RoundedCornerShape(topStart = round, topEnd = round))
            .background(ground)
            .selectable(selected, role = Role.Tab, onClick = onSelect)
            .heightIn(min = TureviaSize.touch)
            .padding(horizontal = TureviaSize.gap * 2),
        Alignment.Center,
    ) {
        Text(
            text,
            color = when {
                selected && inner -> colors.accent
                selected -> colors.onAccent
                else -> colors.muted.mix(colors.text, 0.3f)
            },
            fontWeight = if (selected || !inner) FontWeight.SemiBold else null,
        )
    }
}

/**
 * Başlığına basınca açılıp kapanan bölüm. Açık olduğunu kendi tutar.
 * A section that opens and closes when its heading is pressed. It keeps by itself whether it is open.
 *
 * @param start açık mı gelsin?
 * Should it come open?
 */
@Composable
fun TureviaCollapse(
    label: String,
    modifier: Modifier = Modifier,
    start: Boolean = false,
    content: @Composable ColumnScope.() -> Unit,
) {
    val colors = Turevia.colors
    val source = remember { MutableInteractionSource() }
    val shape = RoundedCornerShape(TureviaSize.controlRadius)
    var open by rememberSaveable { mutableStateOf(start) }
    Column(modifier.fillMaxWidth().background(colors.surface, shape).border(1.dp, colors.line, shape)) {
        Row(
            Modifier
                .fillMaxWidth()
                .focusRing(keyboardFocus(source), TureviaSize.controlRadius, inside = true)
                .clickable(source, null, role = Role.Button) { open = !open }
                .folding(open) { open = !open }
                .heightIn(min = TureviaSize.touch)
                .padding(horizontal = TureviaSize.gap * 1.5f),
            Arrangement.spacedBy(TureviaSize.gap),
            Alignment.CenterVertically,
        ) {
            Text(label, Modifier.weight(1f), fontWeight = FontWeight.SemiBold)
            TureviaIcon(if (open) TureviaIcon.ChevronUp else TureviaIcon.ChevronDown, color = colors.muted)
        }
        if (open) {
            Column(
                Modifier.fillMaxWidth().padding(TureviaSize.gap * 1.5f).padding(top = 0.dp),
                Arrangement.spacedBy(TureviaSize.gap),
                content = content,
            )
        }
    }
}

/**
 * Açılıp kapanan satırı ekran okuyucuya anlatır.
 * Tells the screen reader about a row that opens and closes.
 */
internal fun Modifier.folding(open: Boolean, turn: () -> Unit) = semantics {
    val act = { turn(); true }
    if (open) collapse(action = act) else expand(action = act)
}

/**
 * Kişi resmi; resim yoksa adın baş harfleri yazar. Ekran okuyucuda ad okunur.
 * The picture of a person; the initials of the name are written if there is no picture. The screen
 * reader reads the name.
 */
@Composable
fun TureviaAvatar(name: String, modifier: Modifier = Modifier, picture: (@Composable () -> Unit)? = null) = Box(
    modifier.clearAndSetSemantics {
        contentDescription = name
        role = Role.Image
    },
) { Face(name, picture) }

@Composable
internal fun Face(name: String, picture: (@Composable () -> Unit)?) {
    val colors = Turevia.colors
    Box(Modifier.size(32.dp).clip(CircleShape).background(colors.selected), Alignment.Center) {
        if (picture != null) return@Box picture()
        val letters = remember(name) { initials(name) }
        Text(
            letters,
            Modifier.clearAndSetSemantics {},
            color = colors.text,
            fontWeight = FontWeight.SemiBold,
            style = MaterialTheme.typography.labelSmall,
        )
    }
}

/**
 * Ayarların kartı; satırları çizgiyle ayrılır. Satırlar [TureviaSetting] ile yazılır.
 * The card of the settings; its rows are separated by a line. The rows are written with
 * [TureviaSetting].
 */
@Composable
fun TureviaSettingsCard(vararg rows: @Composable () -> Unit, modifier: Modifier = Modifier) =
    Column(modifier.widthIn(max = CARD).panel().padding(horizontal = TureviaSize.gap * 2)) {
        rows.forEachIndexed { at, row ->
            if (at > 0) TureviaSeparator()
            Box(Modifier.padding(vertical = TureviaSize.gap * 2)) { row() }
        }
    }

/**
 * Bir ayar: adı ve açıklaması başta, seçimi sondadır; dar ekranda seçim altta durur. Seçim hemen
 * uygulanmalıdır.
 * A setting: its name and explanation are at the start and its choice at the end; on a narrow screen
 * the choice stands below. The choice must be applied at once.
 */
@Composable
fun TureviaSetting(label: String, help: String? = null, choice: @Composable () -> Unit) = BoxWithConstraints {
    val colors = Turevia.colors
    val words = @Composable {
        Column {
            Text(label)
            if (help != null) Text(help, color = colors.muted, style = MaterialTheme.typography.bodySmall)
        }
    }
    if (maxWidth < 560.dp) {
        Column(Modifier.fillMaxWidth(), Arrangement.spacedBy(TureviaSize.gap)) {
            words()
            choice()
        }
    } else {
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(TureviaSize.gap * 3), Alignment.CenterVertically) {
            Box(Modifier.weight(1f)) { words() }
            Box(Modifier.widthIn(max = 320.dp)) { choice() }
        }
    }
}

/**
 * Uygulamanın adını, sürümünü ve kullandıklarının lisanslarını gösterir.
 * Shows the name and version of the app and the licenses of what it uses.
 *
 * @param version verilmezse uygulama dosyasındaki sürümdür.
 * If not given, it is the version in the app's file.
 * @param licenses adları ve metinleri; metin satıra basınca açılır.
 * Their names and texts; the text opens when the row is pressed.
 */
@Composable
fun TureviaAbout(
    name: String,
    modifier: Modifier = Modifier,
    version: String? = null,
    copyright: String? = null,
    logo: (@Composable () -> Unit)? = null,
    licenses: List<Pair<String, String>> = emptyList(),
) = TureviaCard(modifier.widthIn(max = CARD), TureviaSize.gap * 2) {
    val (words, colors) = Turevia.words to Turevia.colors
    val own = version ?: appVersion()
    Row(horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap * 2), verticalAlignment = Alignment.CenterVertically) {
        logo?.invoke()
        Column {
            Text(
                name,
                Modifier.semantics { heading() },
                color = colors.accent,
                style = MaterialTheme.typography.titleLarge,
            )
            Text(fillText(words.version, Turevia.language, mapOf("version" to TextValue.Text(own))), color = colors.muted)
            if (copyright != null) Text(copyright, color = colors.muted)
        }
    }
    if (licenses.isNotEmpty()) {
        Text(words.licenses, Modifier.semantics { heading() }, style = MaterialTheme.typography.titleSmall)
    }
    for ((title, text) in licenses) {
        TureviaCollapse(title) {
            // Lisanslar İngilizcedir; her dilde soldan sağa okunur.
            // Licenses are in English; they are read from left to right in every language.
            CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
                Text(text, Modifier.fillMaxWidth(), style = MaterialTheme.typography.bodySmall)
            }
        }
    }
}

@Composable
private fun appVersion(): String {
    val context = LocalContext.current
    return remember(context) { context.packageManager.getPackageInfo(context.packageName, 0).versionName.orEmpty() }
}

/**
 * Ayar ve hakkında kartının en geniş hâli; geniş ekranda ad ile seçim birbirinden uzaklaşmaz.
 * The widest the settings and about cards get; on a wide screen the name and the choice do not move
 * far apart.
 */
private val CARD = 768.dp
