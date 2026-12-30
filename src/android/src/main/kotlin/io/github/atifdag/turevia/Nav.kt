package io.github.atifdag.turevia

import android.graphics.BitmapFactory
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

/**
 * Menünün eni.
 * The width of the menu.
 */
internal val MENU = 272.dp

/**
 * Bulunulan yerin zeminine katılan ana rengin payı.
 * The share of the accent color mixed into the ground of the current place.
 */
private const val LIT = 0.16f

/**
 * Gezinme menüsü: üstte arama, ortada yerler, altta sabit yerler.
 * The navigation menu: the search on top, the places in the middle, the pinned places at the bottom.
 */
@Composable
internal fun NavMenu(
    items: List<NavItem>,
    pinned: List<NavItem>,
    current: String,
    icon: (String) -> TureviaIcon,
    onGo: (String) -> Unit,
) {
    val core = retain { PhoneNavigation() }
    var version by remember { mutableIntStateOf(0) }
    var query by remember { mutableStateOf(TextFieldValue()) }
    remember(items) { core.fill(items) }
    val here = remember { BringIntoViewRequester() }
    LaunchedEffect(current) {
        core.show(current)
        version++
        // Menü her açılışta baştan kurulur, üstteki bölüm kapanınca da satır görünmez olabilir;
        // satırlar yerleşince bulunulan yere kayılır.
        // The menu is built again each time it opens, and the row may also go out of view when a
        // section above closes; the menu scrolls to the current place once the rows are in place.
        repeat(2) { withFrameNanos {} }
        here.bringIntoView()
    }
    val lines = remember(items, current, version, query.text) {
        core.search(query.text)
        core.lines(current)
    }
    val edges = WindowInsets.safeDrawing.only(WindowInsetsSides.Vertical + WindowInsetsSides.Start)
    Column(Modifier.fillMaxHeight().windowInsetsPadding(edges)) {
        val words = Turevia.words
        val side = Modifier.padding(horizontal = TureviaSize.gap * 1.5f)
        SearchBox(words.searchMenu, query, side.padding(top = TureviaSize.gap)) { query = it }
        Box(Modifier.weight(1f)) {
            val place = rememberScrollState()
            Scene(Modifier.align(Alignment.BottomCenter), faint = place.maxValue > 0)
            Column(
                Modifier.fillMaxWidth().verticalScroll(place).padding(TureviaSize.gap),
                Arrangement.spacedBy(TureviaSize.gap / 2),
            ) {
                for (line in lines) {
                    val place = if (line.here) Modifier.bringIntoViewRequester(here) else Modifier
                    PlaceRow(line, icon(line.id), place) {
                        if (line.open == null) {
                            onGo(line.id)
                        } else {
                            core.toggle(line.id)
                            version++
                        }
                    }
                }
                if (lines.isEmpty()) {
                    val spoken = Modifier.semantics { liveRegion = LiveRegionMode.Polite }
                    Text(words.noResults, side.then(spoken), color = Turevia.colors.muted)
                }
            }
        }
        if (pinned.isNotEmpty()) {
            Column(Modifier.padding(TureviaSize.gap), Arrangement.spacedBy(TureviaSize.gap / 2)) {
                for (one in pinned) {
                    val line = NavLine(one.id, one.label, 1, null, one.id == current)
                    PlaceRow(line, icon(one.id)) { onGo(one.id) }
                }
            }
        }
    }
}

@Composable
private fun PlaceRow(line: NavLine, icon: TureviaIcon, modifier: Modifier = Modifier, onPress: () -> Unit) {
    val colors = Turevia.colors
    val source = remember { MutableInteractionSource() }
    val shape = RoundedCornerShape(TureviaSize.controlRadius)
    val top = line.level == 1
    val ink = colors.text.mix(colors.accent, if (line.here) 0.68f else if (top) 0.28f else 0f)
    val press = if (line.open == null) {
        Modifier.selectable(line.here, source, null, role = Role.Tab, onClick = onPress)
    } else {
        Modifier
            .clickable(source, null, role = Role.Button, onClick = onPress)
            .folding(line.open, onPress)
            .semantics { if (line.here) selected = true }
    }
    Row(
        modifier
            .fillMaxWidth()
            .focusRing(keyboardFocus(source), TureviaSize.controlRadius, inside = true)
            .background(if (line.here) colors.surface.mix(colors.accent, LIT) else Color.Transparent, shape)
            .then(press)
            .heightIn(min = TureviaSize.touch)
            .padding(end = TureviaSize.gap * 1.5f),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        val mark = if (line.here) colors.accent else Color.Transparent
        Spacer(Modifier.width(4.dp).height(24.dp).background(mark, RoundedCornerShape(TureviaSize.smallRadius)))
        Spacer(Modifier.width(TureviaSize.gap + TureviaSize.gap * 4 * (line.level - 1).coerceAtMost(4)))
        if (top) {
            TureviaIcon(icon, color = colors.text.mix(colors.accent, 0.72f))
            Spacer(Modifier.width(TureviaSize.gap * 1.5f))
        }
        Text(
            line.label,
            Modifier.weight(1f),
            color = ink,
            fontWeight = if (line.here || top) FontWeight.SemiBold else null,
        )
        if (line.open != null) {
            val turn = if (line.open) TureviaIcon.ChevronUp else TureviaIcon.ChevronDown
            TureviaIcon(turn, color = colors.muted, size = 16.dp)
        }
    }
}

/**
 * Temanın menünün dibinde duran manzarası. Satırlar üstüne taşınca soluklaşır.
 * The scene of the theme at the bottom of the menu. It fades when the rows reach over it.
 */
@Composable
private fun Scene(modifier: Modifier, faint: Boolean) {
    val dress = LocalDress.current
    if (!dress.theme.hasScene) return
    val assets = LocalContext.current.assets
    val picture: ImageBitmap = remember(dress.theme) {
        assets.open("scenes/${dress.theme.id}.png").use { BitmapFactory.decodeStream(it) }.asImageBitmap()
    }
    val cover = if (dress.dark) SCENE_DARK else SCENE_LIGHT
    Image(
        picture,
        null,
        modifier.fillMaxWidth(),
        contentScale = ContentScale.FillWidth,
        alpha = cover * if (faint) 0.6f else 1f,
    )
}

/**
 * Yerlerin, ekranın altındaki çubuğu.
 * The bar of the places at the bottom of the screen.
 */
@Composable
internal fun BottomBar(items: List<NavItem>, current: String, icon: (String) -> TureviaIcon, onGo: (String) -> Unit) {
    val colors = Turevia.colors
    Column(Modifier.fillMaxWidth().background(colors.surface)) {
        TureviaSeparator()
        Row(
            Modifier
                .windowInsetsPadding(
                    WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom + WindowInsetsSides.Horizontal),
                )
                .fillMaxWidth()
                .selectableGroup(),
        ) {
            for (item in items) {
                val here = item.id == current
                val source = remember { MutableInteractionSource() }
                val ink = if (here) colors.text.mix(colors.accent, 0.68f) else colors.muted
                Column(
                    Modifier
                        .weight(1f)
                        .focusRing(keyboardFocus(source), TureviaSize.controlRadius, inside = true)
                        .selectable(here, source, null, role = Role.Tab) { if (!here) onGo(item.id) }
                        .heightIn(min = 56.dp)
                        .padding(vertical = TureviaSize.gap / 2),
                    Arrangement.Center,
                    Alignment.CenterHorizontally,
                ) {
                    val ground = if (here) colors.surface.mix(colors.accent, LIT) else Color.Transparent
                    Box(
                        Modifier.size(56.dp, 28.dp).background(ground, RoundedCornerShape(14.dp)),
                        Alignment.Center,
                    ) { TureviaIcon(icon(item.id), color = ink) }
                    Text(
                        item.label,
                        color = ink,
                        fontWeight = if (here) FontWeight.SemiBold else null,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        style = MaterialTheme.typography.labelSmall.copy(textAlign = TextAlign.Center),
                    )
                }
            }
        }
    }
}
