package io.github.atifdag.turevia

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MenuDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.isSecondaryPressed
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.round

/**
 * Menünün bir satırı.
 * A row of a menu.
 *
 * @param checked biri seçili olan satırlarda, seçili olanda doğrudur; sonunda işaret durur.
 * In rows of which one is chosen, true for the chosen one; it has a mark at its end.
 * @param danger silen iş; kırmızı yazılır.
 * An action that deletes; it is written in red.
 * @param separated öncekilerden çizgiyle ayrılsın mı?
 * Should it be separated from the previous ones with a line?
 * @param enabled basılamayan satır yine görünür.
 * A row that cannot be pressed is still seen.
 * @param detail yazının altındaki küçük satır.
 * The small line below the text.
 */
class TureviaMenuItem(
    val label: String,
    val icon: TureviaIcon? = null,
    val checked: Boolean? = null,
    val danger: Boolean = false,
    val separated: Boolean = false,
    val enabled: Boolean = true,
    val detail: String? = null,
    val onPress: () -> Unit,
) {
    /**
     * Basılamayan başlık mı?
     * Is it a heading that cannot be pressed?
     */
    internal var heading = false
        private set

    /**
     * Baştaki dairenin rengi; tema seçilen satır içindir.
     * The color of the disc at the start; it is for a row that chooses a theme.
     */
    internal var swatch: Color? = null

    companion object {
        /**
         * Basılamayan başlık; hesap menüsünün üstündeki ad için kullanılır.
         * A heading that cannot be pressed; it is used for the name at the top of an account menu.
         */
        fun heading(label: String, detail: String? = null, separated: Boolean = false) =
            TureviaMenuItem(label, separated = separated, enabled = false, detail = detail) {}
                .apply { heading = true }
    }
}

/**
 * Satırın yazısı ve altındaki küçük satır.
 * The text of a row and the small line below it.
 */
@Composable
private fun MenuText(item: TureviaMenuItem) = Column {
    val weight = if (item.heading) FontWeight.SemiBold else null
    Text(item.label, fontWeight = weight, style = MaterialTheme.typography.bodyMedium)
    item.detail?.let { Text(it, color = Turevia.colors.muted, style = MaterialTheme.typography.bodySmall) }
}

/**
 * Açılan menü. İçinde durduğu öğenin yanında açılır.
 * The menu that opens. It opens next to the item it stands in.
 */
@Composable
internal fun MenuList(label: String, items: List<TureviaMenuItem>, open: Boolean, onClose: () -> Unit) {
    val colors = Turevia.colors
    // Menü çubuktan açılsa da kendi zeminindedir.
    // The menu is on its own ground even if it opens from the bar.
    CompositionLocalProvider(LocalInk provides null) {
        DropdownMenu(
            open,
            onClose,
            Modifier.semantics { paneTitle = label },
            shape = RoundedCornerShape(TureviaSize.controlRadius),
            containerColor = colors.surface,
            border = BorderStroke(1.dp, colors.line),
        ) {
            for (item in items) {
                if (item.separated) TureviaSeparator(Modifier.padding(vertical = TureviaSize.gap / 2))
                if (item.heading) {
                    val room = Modifier.padding(MenuDefaults.DropdownMenuItemContentPadding)
                    Box(room.padding(vertical = TureviaSize.gap).semantics(mergeDescendants = true) { heading() }) {
                        MenuText(item)
                    }
                    continue
                }
                val swatch = item.swatch
                val leading: (@Composable () -> Unit)? = when {
                    swatch != null -> {
                        { Box(Modifier.padding(2.dp).size(16.dp).background(swatch, CircleShape)) }
                    }
                    item.icon != null -> {
                        { TureviaIcon(item.icon) }
                    }
                    else -> null
                }
                val mark: (@Composable () -> Unit)? = if (item.checked == true) {
                    { TureviaIcon(TureviaIcon.Check, color = colors.accent) }
                } else {
                    null
                }
                val ink = if (item.danger) colors.danger else colors.text
                DropdownMenuItem(
                    { MenuText(item) },
                    {
                        onClose()
                        item.onPress()
                    },
                    Modifier.semantics {
                        item.checked?.let {
                            role = Role.RadioButton
                            selected = it
                        }
                    },
                    leadingIcon = leading,
                    trailingIcon = mark,
                    enabled = item.enabled,
                    colors = MenuDefaults.itemColors(
                        textColor = ink,
                        leadingIconColor = ink,
                        disabledTextColor = ink.copy(alpha = 0.5f),
                        disabledLeadingIconColor = ink.copy(alpha = 0.5f),
                    ),
                )
            }
        }
    }
}

/**
 * Basınca menü açan yazılı düğme.
 * A button with a text that opens a menu when pressed.
 */
@Composable
fun TureviaMenuButton(
    label: String,
    items: List<TureviaMenuItem>,
    modifier: Modifier = Modifier,
    kind: TureviaButtonKind = TureviaButtonKind.Secondary,
    icon: TureviaIcon? = null,
) = Opener(label, items, modifier) { own, open ->
    Press(null, null, own, kind, false, true, TureviaSize.gap * 2, open) {
        if (icon != null) {
            TureviaIcon(icon)
            Spacer(Modifier.width(TureviaSize.gap))
        }
        Text(label)
        Spacer(Modifier.width(TureviaSize.gap))
        TureviaIcon(TureviaIcon.ChevronDown, size = 16.dp)
    }
}

/**
 * Basınca menü açan, yalnız simge taşıyan düğme.
 * A button that opens a menu when pressed and carries only an icon.
 */
@Composable
fun TureviaIconMenu(
    icon: TureviaIcon,
    label: String,
    items: List<TureviaMenuItem>,
    modifier: Modifier = Modifier,
    kind: TureviaButtonKind = TureviaButtonKind.Quiet,
) = Opener(label, items, modifier) { own, open -> TureviaIconButton(icon, label, own, kind, onClick = open) }

/**
 * Kişinin resminden açılan menü; ayarlar ve çıkış gibi işler içindir.
 * A menu that opens from the picture of a person; it is for work such as settings and signing out.
 *
 * @param picture kişinin resmi; verilmezse adın baş harfleri yazar.
 * The picture of the person; the initials of the name are written if it is not given.
 */
@Composable
fun TureviaPersonMenu(
    name: String,
    items: List<TureviaMenuItem>,
    modifier: Modifier = Modifier,
    picture: (@Composable () -> Unit)? = null,
) = Opener(name, items, modifier) { own, open ->
    Press(name, name, own, TureviaButtonKind.Quiet, false, true, 0.dp, open) { Face(name, picture) }
}

@Composable
private fun Opener(
    label: String,
    items: List<TureviaMenuItem>,
    modifier: Modifier,
    button: @Composable (Modifier, () -> Unit) -> Unit,
) {
    var open by remember { mutableStateOf(false) }
    Box(modifier) {
        button(Modifier.semantics { role = Role.DropdownList }) { open = true }
        MenuList(label, items, open) { open = false }
    }
}

/**
 * İkili düğme: başı asıl işi yapar, sonundaki ok öteki seçenekleri açar.
 * Split button: its start does the main work, the arrow at its end opens the other options.
 *
 * @param items okun açtığı işler.
 * The actions the arrow opens.
 */
@Composable
fun TureviaSplitButton(
    label: String,
    items: List<TureviaMenuItem>,
    modifier: Modifier = Modifier,
    kind: TureviaButtonKind = TureviaButtonKind.Primary,
    icon: TureviaIcon? = null,
    busy: Boolean = false,
    enabled: Boolean = true,
    onClick: () -> Unit,
) = Row(modifier, Arrangement.spacedBy(1.dp)) {
    val (round, options) = TureviaSize.controlRadius to Turevia.words.options
    val start = RoundedCornerShape(topStart = round, bottomStart = round)
    Press(null, null, Modifier, kind, busy, enabled, TureviaSize.gap * 2, onClick, start) {
        if (busy || icon != null) {
            if (busy) Spinner() else TureviaIcon(icon!!)
            Spacer(Modifier.width(TureviaSize.gap))
        }
        Text(label)
    }
    Opener(options, items, Modifier) { own, open ->
        val end = RoundedCornerShape(topEnd = round, bottomEnd = round)
        Press("$label, $options", options, own, kind, false, enabled && !busy, 0.dp, open, end) {
            TureviaIcon(TureviaIcon.ChevronDown)
        }
    }
}

/**
 * Sağ tık menüsü. Telefonda basılı tutunca, fareyle sağ tıklayınca parmağın yerinde; klavyenin menü
 * tuşuyla öğenin üstünde açılır. Ekran okuyucu işleri öğenin kendi işleri olarak sunar.
 * Right-click menu. It opens where the finger is on a long press and on a right click, and over the
 * item with the menu key of the keyboard. The screen reader offers the actions as the item's own
 * actions.
 *
 * Yalnız bu menüde duran iş olmaz; aynı işe görünen bir düğmeyle de ulaşılmalıdır.
 * No action stands only in this menu; it must be reached with a visible button too.
 */
@Composable
fun TureviaContextMenu(
    items: List<TureviaMenuItem>,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    var place by remember { mutableStateOf<Offset?>(null) }
    Box(
        modifier
            .onHold { place = it }
            .pointerInput(Unit) {
                awaitPointerEventScope {
                    while (true) {
                        val event = awaitPointerEvent()
                        if (event.type != PointerEventType.Press || !event.buttons.isSecondaryPressed) continue
                        place = event.changes.first().position
                        event.changes.forEach { it.consume() }
                    }
                }
            }
            .onKeyEvent {
                val asked = it.key == Key.Menu || it.key == Key.F10 && it.isShiftPressed
                if (asked && it.type == KeyEventType.KeyDown) place = Offset.Zero
                asked
            }
            .semantics {
                customActions = items.filter { it.enabled }.map { item ->
                    CustomAccessibilityAction(item.label) {
                        item.onPress()
                        true
                    }
                }
            },
    ) {
        content()
        // Menü parmağın bastığı yerdeki bu boş noktanın yanında açılır.
        // The menu opens next to this empty point where the finger has pressed.
        val at = place?.round() ?: IntOffset.Zero
        Box(Modifier.align(AbsoluteAlignment.TopLeft).absoluteOffset { at }) {
            MenuList(Turevia.words.options, items, place != null) { place = null }
        }
    }
}

/**
 * Dil seçimi; düğmesinde seçili dilin adı yazar.
 * The choice of language; the name of the chosen language is written on its button.
 *
 * @param languages dillerin kısa adları ve kendi dillerindeki adları.
 * The short names of the languages and their names in their own language.
 * @param short yalnız simge görünsün mü? Dar ekranın üst çubuğu içindir.
 * Should only the icon be seen? It is for the top bar of a narrow screen.
 */
@Composable
fun TureviaLanguageMenu(
    languages: List<Pair<String, String>>,
    modifier: Modifier = Modifier,
    short: Boolean = true,
    onLanguage: (String) -> Unit,
) {
    val now = Turevia.language.id
    val items = languages.map { (id, name) -> TureviaMenuItem(name, checked = id == now) { onLanguage(id) } }
    val name = languages.firstOrNull { it.first == now }?.second.orEmpty()
    if (short) {
        TureviaIconMenu(TureviaIcon.Language, "${Turevia.words.language}: $name", items, modifier)
    } else {
        TureviaMenuButton(name, items, modifier, TureviaButtonKind.Quiet, TureviaIcon.Language)
    }
}

/**
 * Görünüm ve tema seçimi: üstte Sistem, Açık ve Koyu, çizginin altında temalar durur.
 * The choice of look and theme: System, Light and Dark are at the top, the themes below the line.
 *
 * @param themes temalar ve adları; boşsa yalnız görünüm seçilir.
 * The themes and their names; if it is empty only the look is chosen.
 */
@Composable
fun TureviaLookMenu(
    look: TureviaLook,
    onLook: (TureviaLook) -> Unit,
    themes: List<Pair<TureviaTheme, String>> = emptyList(),
    onTheme: (TureviaTheme) -> Unit = {},
    modifier: Modifier = Modifier,
) {
    val (words, dress) = Turevia.words to LocalDress.current
    val looks = TureviaLook.entries.map { one ->
        val name = when (one) {
            TureviaLook.System -> words.system
            TureviaLook.Light -> words.light
            TureviaLook.Dark -> words.dark
        }
        TureviaMenuItem(name, one.icon, checked = one == look) { onLook(one) }
    }
    val rest = themes.mapIndexed { at, (one, name) ->
        TureviaMenuItem(name, checked = one == dress.theme, separated = at == 0) { onTheme(one) }
            .apply { swatch = (if (dress.dark) one.dark else one.light).accent }
    }
    TureviaIconMenu(look.icon, words.theme, looks + rest, modifier)
}

private val TureviaLook.icon: TureviaIcon
    get() = when (this) {
        TureviaLook.System -> TureviaIcon.Computer
        TureviaLook.Light -> TureviaIcon.Sun
        TureviaLook.Dark -> TureviaIcon.Moon
    }
