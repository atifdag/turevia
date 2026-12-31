package io.github.atifdag.turevia

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.windowInsetsTopHeight
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DrawerValue
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalNavigationDrawer
import androidx.compose.material3.Text
import androidx.compose.material3.rememberDrawerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.launch

/**
 * Menünün başta hep durduğu en dar ekran.
 * The narrowest screen on which the menu always stands at the start.
 */
private val WIDE = 840.dp

/**
 * Uygulamanın çerçevesi: üst çubuk, gezinme ve sayfa.
 * The frame of the app: the top bar, the navigation and the page.
 *
 * Bölümsüz iki ile beş yer ekranın altındaki çubukta durur; daha çoğu ve bölümler üst çubuktaki
 * düğmeyle açılan menüdedir. Geniş ekranda menü başta hep görünür. Geri hareketi önce menüyü kapatır,
 * sonra ilk yere döner. Yer değişince önceki sayfada yazılanlar ve kaydırılan yer korunur.
 * Between two and five places without sections stand in the bar at the bottom of the screen; more of
 * them, and sections, are in the menu opened with the button in the top bar. On a wide screen the menu
 * is always seen at the start. The back gesture closes the menu first, then returns to the first
 * place. When the place changes, what was written and the scroll position on the previous page are
 * kept.
 *
 * @param items yerler ve onları toplayan bölümler.
 * The places and the sections that gather them.
 * @param current bulunulan yerin kısa adı.
 * The short name of the current place.
 * @param icon kısa adı verilen yerin simgesi.
 * The icon of the place whose short name is given.
 * @param pinned Ayarlar gibi, menünün altında hep duran yerler.
 * Places such as Settings that always stand at the bottom of the menu.
 * @param logo adın yerine duran 32 birimlik çizim; ad ekran okuyucuda okunur.
 * The drawing of 32 units that stands in place of the name; the screen reader reads the name.
 * @param tools üst çubuğun sonundaki düğmeler ve menüler.
 * The buttons and menus at the end of the top bar.
 * @param fixed sayfa kendi içinde kayıyorsa doğrudur.
 * True if the page scrolls inside itself.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun TureviaApp(
    name: String,
    items: List<NavItem>,
    current: String,
    icon: (String) -> TureviaIcon,
    onGo: (String) -> Unit,
    modifier: Modifier = Modifier,
    pinned: List<NavItem> = emptyList(),
    logo: (@Composable () -> Unit)? = null,
    tools: @Composable RowScope.() -> Unit = {},
    fixed: Boolean = false,
    content: @Composable ColumnScope.() -> Unit,
) = BoxWithConstraints(modifier.fillMaxSize()) {
    val wide = maxWidth >= WIDE
    val inBar = !wide && fitsBar(items + pinned)
    val drawer = rememberDrawerState(DrawerValue.Closed)
    val scope = rememberCoroutineScope()
    val pages = rememberSaveableStateHolder()
    val first = firstPlace(items)
    BackHandler(first != null && current != first) { first?.let(onGo) }
    BackHandler(drawer.isOpen) { scope.launch { drawer.close() } }
    LaunchedEffect(wide) { if (wide) drawer.snapTo(DrawerValue.Closed) }
    val menu = @Composable {
        NavMenu(items, pinned, current, icon) { id ->
            scope.launch { drawer.close() }
            if (id != current) onGo(id)
        }
    }
    val page = @Composable {
        Column(Modifier.fillMaxSize().imePadding()) {
            TopBar(name, logo, tools) {
                if (!wide && !inBar) {
                    TureviaIconButton(TureviaIcon.Menu, Turevia.words.menu) { scope.launch { drawer.open() } }
                }
            }
            // Üst kenardaki boşluğu çubuk bırakmıştır; menü ve sayfa yeniden bırakmaz.
            // The bar has left the space at the top edge; the menu and the page do not leave it again.
            val above = WindowInsets.safeDrawing.only(WindowInsetsSides.Top)
            Row(Modifier.weight(1f).consumeWindowInsets(above)) {
                if (wide) {
                    Box(Modifier.width(MENU).fillMaxHeight().background(Turevia.colors.surface)) { menu() }
                }
                // Alt çubuk ve duran menü kendi kenarlarındaki boşluğu bırakır; sayfa yeniden bırakmaz.
                // The bottom bar and the standing menu leave the space at their own edges; the page does
                // not leave it again.
                val taken = when {
                    inBar -> Modifier.consumeWindowInsets(WindowInsets.navigationBars)
                    wide -> Modifier.consumeWindowInsets(WindowInsets.safeDrawing.only(WindowInsetsSides.Start))
                    else -> Modifier
                }
                Box(Modifier.weight(1f).then(taken)) {
                    pages.SaveableStateProvider(current) { Page(name, fixed, content) }
                }
            }
            // Yazı yazılırken çubuk klavyenin üstünde yer kaplamaz.
            // While typing, the bar does not take up room above the keyboard.
            if (inBar && !WindowInsets.isImeVisible) BottomBar(items + pinned, current, icon, onGo)
        }
    }
    if (wide || inBar) return@BoxWithConstraints page()
    ModalNavigationDrawer(
        {
            val title = Turevia.words.menu
            Box(
                Modifier
                    .width(MENU)
                    .fillMaxHeight()
                    .background(Turevia.colors.surface)
                    .semantics { paneTitle = title }
                    // Açılan menünün odağı kendisindedir; arama kutusunda olsaydı klavye açılırdı.
                    // The focus of the opened menu is on itself; on the search box it would open the
                    // keyboard.
                    .focusable(),
            ) {
                if (!drawer.isOpen && !drawer.isAnimationRunning) return@Box
                menu()
                // Telefonun saati menünün üstünde de çubuğun renginde okunur.
                // The clock of the phone can be read over the menu too, on the color of the bar.
                Spacer(Modifier.fillMaxWidth().windowInsetsTopHeight(WindowInsets.statusBars).background(barGround()))
            }
        },
        drawerState = drawer,
        gesturesEnabled = drawer.isOpen,
        content = page,
    )
}

/**
 * Sayfanın kenarlarındaki boşluk. Çubuktaki düğmeler de sayfadaki kartlarla aynı yerde biter.
 * The space at the edges of the page. The buttons in the bar end where the cards of the page do.
 */
private val PAGE_EDGE = TureviaSize.gap * 2

private fun firstPlace(items: List<NavItem>): String? =
    items.firstNotNullOfOrNull { if (it.items.isEmpty()) it.id else firstPlace(it.items) }

@Composable
private fun Page(name: String, fixed: Boolean, content: @Composable ColumnScope.() -> Unit) {
    val sides = Modifier.windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal))
    val (edge, gap) = PAGE_EDGE to Arrangement.spacedBy(TureviaSize.gap * 2)
    if (fixed) {
        return Column(sides.navigationBarsPadding().fillMaxSize().padding(edge), gap, content = content)
    }
    TureviaScroll(name, Modifier.fillMaxSize().then(sides), 0.dp) {
        Column(Modifier.fillMaxWidth().padding(edge).navigationBarsPadding(), gap, content = content)
    }
}

/**
 * Uygulamanın ve giriş ekranının üst çubuğu. Boyalı çubuğun zemini iki görünümde de koyudur;
 * telefonun saat ve pil simgeleri üstünde beyaz durur. Boyasız çubuk sayfanın zeminindedir.
 * The top bar of the app and of the sign-in screen. The ground of a painted bar is dark in both
 * looks; the clock and battery icons of the phone are white over it. A bar without paint stands on
 * the ground of the page.
 */
@Composable
internal fun TopBar(
    name: String,
    logo: (@Composable () -> Unit)?,
    tools: @Composable RowScope.() -> Unit,
    lead: @Composable () -> Unit = {},
) {
    val dress = LocalDress.current
    DisposableEffect(dress) {
        val dark = if (dress.theme.paintsBar) 1 else 0
        dress.bars += dark
        onDispose { dress.bars -= dark }
    }
    val ink = if (dress.theme.paintsBar) Color.White else Turevia.colors.text
    // Boyasız çubukta düğmelerin zemini daha açıktır.
    // On a bar without paint the ground of the buttons is lighter.
    val tint = if (dress.theme.paintsBar) BAR_TINT else BAR_TINT / 2
    val shape = RoundedCornerShape(TureviaSize.controlRadius + 2.dp)
    CompositionLocalProvider(LocalInk provides ink, LocalContentColor provides ink) {
        Row(
            Modifier
                .fillMaxWidth()
                .shadow(if (dress.theme.paintsBar) 4.dp else 0.dp)
                .background(barGround())
                .windowInsetsPadding(
                    WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal),
                )
                .heightIn(min = TureviaSize.touch + TureviaSize.gap)
                .padding(start = TureviaSize.gap, end = PAGE_EDGE),
            Arrangement.spacedBy(TureviaSize.gap),
            Alignment.CenterVertically,
        ) {
            lead()
            Box(Modifier.weight(1f).padding(horizontal = TureviaSize.gap / 2)) {
                if (logo != null) {
                    Box(Modifier.semantics(mergeDescendants = true) { contentDescription = name }) { logo() }
                } else {
                    Text(
                        name,
                        fontSize = 17.sp,
                        fontWeight = FontWeight.SemiBold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        style = MaterialTheme.typography.titleMedium,
                    )
                }
            }
            Row(
                Modifier
                    .background(ink.copy(alpha = tint), shape)
                    .border(1.dp, ink.copy(alpha = tint * 2), shape),
                content = tools,
            )
        }
    }
}

/**
 * Çubuğun renkleri, okuma yönünde.
 * The colors of the bar, in the reading direction.
 */
@Composable
private fun barGround(): Brush {
    val dress = LocalDress.current
    val stops = if (dress.dark) dress.theme.darkBar else dress.theme.lightBar
    val turned = if (Turevia.language.rightToLeft) stops.map { (at, color) -> 1f - at to color }.reversed() else stops
    return Brush.horizontalGradient(*turned.toTypedArray())
}
