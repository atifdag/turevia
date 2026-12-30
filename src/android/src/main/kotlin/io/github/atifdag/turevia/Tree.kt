package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.collapse
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.expand
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/**
 * Ekrandaki ağaç. Satırlarını ve kurallarını Rust'taki [core] taşır; [change] ile yapılan
 * değişikliği ekran görür.
 * The tree on the screen. Its rows and rules are in [core], in Rust; the screen sees a change made
 * with [change].
 */
@Stable
class TureviaTree(val core: PhoneTree) {
    private var version by mutableIntStateOf(0)

    /**
     * Görünen satırlar.
     * The rows that are seen.
     */
    val lines: List<TreeLine> by derivedStateOf {
        version
        core.lines()
    }

    /**
     * Ağacı veya satırlarını değiştirir ve ekranı yeniler.
     * Changes the tree or its rows and refreshes the screen.
     */
    fun <T> change(act: PhoneTree.() -> T): T = core.act().also { version++ }

    internal fun path(room: Double): List<PathStep> {
        version
        return core.path(room)
    }
}

/**
 * Ağacı bir kez kurar ve ekran döndürülünce de korur.
 * Builds the tree once and keeps it when the screen is rotated too.
 *
 * @param make uygulamanın Rust paketindeki, ağacı kuran işlev.
 * The function in the app's Rust package that builds the tree.
 */
@Composable
fun rememberTureviaTree(make: (Language) -> PhoneTree): TureviaTree {
    val language = Turevia.language
    return retain { TureviaTree(make(language)) }
}

/**
 * Dalları açılıp kapanan ağaç. Satıra basmak seçer, dalın okuna basmak açar ve kapatır.
 * A tree whose branches open and close. Pressing a row chooses it, pressing the arrow of a branch
 * opens and closes it.
 *
 * @param label ekran okuyucuda okunan adı.
 * Its name read by the screen reader.
 * @param icon satırın simgesi; verilmezse klasör veya dosyadır.
 * The icon of a row; if not given it is a folder or a file.
 * @param onLoad içeriği daha yüklenmemiş dal açılınca kısa adını alır.
 * Takes the short name of a branch when it is opened and its content is not loaded yet.
 */
@Composable
fun TureviaTreeView(
    label: String,
    tree: TureviaTree,
    modifier: Modifier = Modifier,
    icon: (TreeLine) -> TureviaIcon = { if (it.open == null) TureviaIcon.File else TureviaIcon.Folder },
    onLoad: (String) -> Unit = {},
) = Column(modifier.fillMaxWidth().semantics { contentDescription = label }) {
    for (line in tree.lines) {
        Branch(line, icon(line), { tree.change { choose(line.id) } }) {
            if (tree.change { toggle(line.id) }) onLoad(line.id)
        }
        if (line.waiting) TureviaLoading(Modifier.padding(start = indent(line.level + 1) + TureviaSize.touch))
    }
}

/**
 * Derin dalda yazıya yer kalması için girinti altıncı düzeyden sonra artmaz.
 * The indent does not grow after the sixth level, so that room is left for the text in a deep branch.
 */
private fun indent(level: Int) = TureviaSize.gap * 2 * (level.coerceAtMost(6) - 1)

@Composable
private fun Branch(line: TreeLine, icon: TureviaIcon, choose: () -> Unit, toggle: () -> Unit) {
    val colors = Turevia.colors
    val rtl = Turevia.language.rightToLeft
    val source = remember { MutableInteractionSource() }
    val shape = RoundedCornerShape(TureviaSize.itemRadius)
    Row(
        Modifier
            .fillMaxWidth()
            .focusRing(keyboardFocus(source), TureviaSize.itemRadius, inside = true)
            .background(if (line.chosen) colors.selected else Color.Transparent, shape)
            .onKeyEvent {
                // Okuma yönündeki ok açar, ters yöndeki kapatır.
                // The arrow in the reading direction opens, the one against it closes.
                val wanted = when (it.key) {
                    Key.DirectionRight -> !rtl
                    Key.DirectionLeft -> rtl
                    else -> null
                }
                val acts = it.type == KeyEventType.KeyDown && line.open != null && wanted == !line.open
                if (acts) toggle()
                acts
            }
            .selectable(line.chosen, source, null, role = Role.Button, onClick = choose)
            .semantics {
                val turn = { toggle(); true }
                if (line.open == true) collapse(action = turn)
                if (line.open == false) expand(action = turn)
            }
            .heightIn(min = TureviaSize.touch)
            .padding(start = indent(line.level), end = TureviaSize.gap),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(TureviaSize.touch), Alignment.Center) {
            if (line.open != null) {
                // Ekran okuyucu dalı satırın kendisinden açar; ok ayrıca okunmaz.
                // The screen reader opens the branch from the row itself; the arrow is not read apart.
                Box(
                    Modifier.size(TureviaSize.touch).clearAndSetSemantics {}.clickable(null, null, onClick = toggle),
                    Alignment.Center,
                ) { TureviaIcon(if (line.open) TureviaIcon.ChevronDown else TureviaIcon.ChevronEnd, color = colors.muted) }
            }
        }
        TureviaIcon(icon, color = if (line.chosen) colors.accent else colors.muted)
        Text(
            line.label,
            Modifier.padding(start = TureviaSize.gap),
            fontWeight = if (line.chosen) FontWeight.SemiBold else null,
        )
    }
}

/**
 * Ağaçta seçili satırın yeri: “Arşiv › 2026 › Aralık”. Sığmayınca ortadaki adımlar menüye girer.
 * The place of the row chosen in the tree: “Archive › 2026 › December”. When it does not fit, the
 * steps in the middle go into a menu.
 */
@Composable
fun TureviaPath(tree: TureviaTree, modifier: Modifier = Modifier) {
    val words = Turevia.words
    var menu by rememberSaveable { mutableStateOf(false) }
    BoxWithConstraints(modifier.fillMaxWidth().semantics { contentDescription = words.path }) {
        // Yazı büyütülünce satıra daha az harf sığar.
        // Fewer letters fit on a line when the text is enlarged.
        val letter = with(LocalDensity.current) { TureviaSize.textSize.value.sp.toDp() } * LETTER
        val steps = tree.path((maxWidth / letter).toDouble())
        val hidden = steps.filter { it.hidden }
        val go = { id: String -> tree.change { choose(id) } }
        Row(verticalAlignment = Alignment.CenterVertically) {
            steps.forEachIndexed { at, step ->
                if (step.hidden && step != hidden.first()) return@forEachIndexed
                when {
                    step.hidden -> TureviaIconButton(TureviaIcon.More, words.middleSteps) { menu = true }

                    at == steps.lastIndex -> Text(
                        step.label,
                        Modifier.padding(horizontal = TureviaSize.gap),
                        fontWeight = FontWeight.SemiBold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )

                    else -> Text(
                        step.label,
                        Modifier
                            .clickable(role = Role.Button) { go(step.id) }
                            .heightIn(min = TureviaSize.touch)
                            .padding(horizontal = TureviaSize.gap)
                            .padding(vertical = (TureviaSize.touch - 24.dp) / 2),
                        color = Turevia.colors.accent,
                        maxLines = 1,
                    )
                }
                if (at < steps.lastIndex) TureviaIcon(TureviaIcon.ChevronEnd, size = 16.dp, color = Turevia.colors.muted)
            }
        }
        if (!menu) return@BoxWithConstraints
        ListSheet(words.middleSteps, { menu = false }) { hide ->
            for (step in hidden) {
                Option(
                    Modifier.clickable(role = Role.Button) {
                        hide()
                        go(step.id)
                    },
                ) { Text(step.label) }
            }
        }
    }
}

/**
 * Bir harfin genişliğinin yazı boyutuna ortalama oranı.
 * The average ratio of the width of a letter to the text size.
 */
private const val LETTER = 0.55f
