package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Checkbox
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

private val LocalPictures = staticCompositionLocalOf<(@Composable (String) -> Unit)?> { null }

/**
 * Kişilerin resimlerini çizer. Resmi indirmek uygulamanındır; verilmezse adın baş harfleri yazar.
 * Draws the pictures of people. Loading a picture belongs to the app; the initials of the name are
 * written if this is not given.
 *
 * @param draw adresi verilen resmi çizer.
 * Draws the picture whose address is given.
 */
@Composable
fun TureviaPictures(draw: @Composable (address: String) -> Unit, content: @Composable () -> Unit) =
    CompositionLocalProvider(LocalPictures provides draw, content = content)

@Composable
internal fun picture(address: String?): (@Composable () -> Unit)? {
    val draw = LocalPictures.current
    return if (address == null || draw == null) null else ({ draw(address) })
}

/**
 * Yan yana kişi resimleri. Sığmayanlar “+1” gibi sayılır; ekran okuyucu hepsinin adını okur.
 * Pictures of people side by side. The ones that do not fit are counted like “+1”; the screen reader
 * reads all the names.
 */
@Composable
fun TureviaPeople(people: List<PhonePerson>, modifier: Modifier = Modifier, most: Int = 3) {
    val colors = Turevia.colors
    Row(
        modifier.clearAndSetSemantics { contentDescription = people.joinToString { it.name } },
        Arrangement.spacedBy(-TureviaSize.gap),
        Alignment.CenterVertically,
    ) {
        for (person in people.take(most)) {
            Box(Modifier.border(2.dp, colors.surface, CircleShape).padding(2.dp)) {
                Face(person.name, picture(person.picture))
            }
        }
        if (people.size > most) {
            Text(
                "+${people.size - most}",
                Modifier.padding(start = TureviaSize.gap * 1.5f),
                color = colors.muted,
                style = MaterialTheme.typography.bodySmall,
            )
        }
    }
}

/**
 * Listeyi kişilere göre süzen resimler. Basılan seçilir, yeniden basılınca bırakılır; hiçbiri seçili
 * değilse liste süzülmez.
 * Pictures that filter a list by people. The pressed one is chosen and let go when pressed again; the
 * list is not filtered if none is chosen.
 *
 * @param label ekran okuyucuda okunan adı.
 * Its name read by the screen reader.
 * @param chosen seçili kişilerin adları.
 * The names of the chosen people.
 */
@Composable
fun TureviaPeopleFilter(
    label: String,
    people: List<PhonePerson>,
    chosen: List<String>,
    modifier: Modifier = Modifier,
    onChange: (List<String>) -> Unit,
) = FlowRow(modifier.semantics { contentDescription = label }) {
    for (person in people) {
        val on = person.name in chosen
        val source = remember { MutableInteractionSource() }
        Box(
            Modifier
                .size(TureviaSize.touch)
                .focusRing(keyboardFocus(source), TureviaSize.controlRadius)
                .toggleable(on, source, null, role = Role.Checkbox) {
                    onChange(if (on) chosen - person.name else chosen + person.name)
                }
                .semantics { contentDescription = person.name },
            Alignment.Center,
        ) {
            // Seçili olan yalnız solmamasıyla değil, çevresindeki halkayla da belli olur.
            // The chosen one is told apart not only by not fading but also by the ring around it.
            val ring = if (on) Turevia.colors.accent else Color.Transparent
            Box(
                Modifier
                    .alpha(if (on || chosen.isEmpty()) 1f else 0.5f)
                    .border(2.dp, ring, CircleShape)
                    .padding(4.dp),
            ) { Face(person.name, picture(person.picture)) }
        }
    }
}

/**
 * Kişi kartı: resmi, adı, kısa bilgisi ve düğmeleri.
 * A card of a person: the picture, the name, a short note and buttons.
 */
@Composable
fun TureviaPersonCard(
    person: PhonePerson,
    modifier: Modifier = Modifier,
    text: String? = null,
    actions: (@Composable () -> Unit)? = null,
) = TureviaCard(modifier) {
    Row(horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap * 1.5f), verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.clearAndSetSemantics {}) { Face(person.name, picture(person.picture)) }
        Column(Modifier.weight(1f)) {
            Text(person.name, fontWeight = FontWeight.SemiBold)
            text?.let { Text(it, color = Turevia.colors.muted) }
        }
    }
    if (actions != null) FlowRow(horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap)) { actions() }
}

/**
 * Renkli kısa etiketler.
 * Short colored labels.
 */
@Composable
fun TureviaTags(tags: List<PhoneTag>, modifier: Modifier = Modifier) = FlowRow(
    modifier,
    Arrangement.spacedBy(TureviaSize.gap / 2),
    Arrangement.spacedBy(TureviaSize.gap / 2),
) {
    val colors = Turevia.colors
    for (tag in tags) {
        Text(
            tag.label,
            Modifier
                .background(colors.surface.mix(Turevia.series[tag.color], TINT), RoundedCornerShape(TureviaSize.smallRadius))
                .padding(TureviaSize.gap * 0.75f, 2.dp),
            style = MaterialTheme.typography.bodySmall,
        )
    }
}

/**
 * Etiketin ve olayın zeminine giren rengin payı.
 * The share of the color that goes into the ground of a label and an event.
 */
internal const val TINT = 0.22f
