package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay

/**
 * Türün adıyla başlayan yazı; ekran okuyucu türü renkten değil buradan öğrenir.
 * The text that starts with the name of the kind; the screen reader learns the kind from here, not
 * from the color.
 */
@Composable
private fun told(tone: TureviaTone, text: String): String {
    val words = Turevia.words
    val kind = when (tone) {
        TureviaTone.Plain -> return text
        TureviaTone.Info -> words.info
        TureviaTone.Success -> words.success
        TureviaTone.Warning -> words.warning
        TureviaTone.Danger -> words.error
    }
    return "$kind: $text"
}

/**
 * Türün simgesi ve yazısı; ekran okuyucu kendiliğinden okur.
 * The icon and the text of the kind; the screen reader reads it by itself.
 */
@Composable
internal fun Told(tone: TureviaTone, text: String, icon: Color, modifier: Modifier = Modifier) {
    val spoken = told(tone, text)
    Row(
        modifier.clearAndSetSemantics {
            contentDescription = spoken
            liveRegion = if (tone == TureviaTone.Danger) LiveRegionMode.Assertive else LiveRegionMode.Polite
        },
        Arrangement.spacedBy(TureviaSize.gap),
        Alignment.CenterVertically,
    ) {
        tone.icon?.let { TureviaIcon(it, color = icon) }
        Text(text, Modifier.weight(1f, fill = false))
    }
}

/**
 * Sorun bitene kadar kalan uyarı şeridi.
 * An alert strip that stays until the problem is over.
 *
 * @param action çözüm düğmesi.
 * The button that solves the problem.
 */
@Composable
fun TureviaAlert(
    text: String,
    modifier: Modifier = Modifier,
    tone: TureviaTone = TureviaTone.Warning,
    action: (@Composable () -> Unit)? = null,
) {
    val colors = Turevia.colors
    val ink = tone.color(colors)
    val shape = RoundedCornerShape(TureviaSize.controlRadius)
    Row(
        modifier
            .fillMaxWidth()
            .background(colors.surface.mix(ink, 0.08f), shape)
            .border(1.dp, ink, shape)
            .padding(TureviaSize.gap * 1.5f, TureviaSize.gap),
        Arrangement.spacedBy(TureviaSize.gap),
        Alignment.CenterVertically,
    ) {
        Told(tone, text, ink, Modifier.weight(1f))
        action?.invoke()
    }
}

/**
 * İlerleme çizgisi: işin adı ve yüzdesi.
 * Progress line: the name of the work and its percentage.
 *
 * @param percent biten bölüm, 0 ile 100 arasında. Verilmezse çizgi hareket eder.
 * The finished part, between 0 and 100. Without it the line moves.
 */
@Composable
fun TureviaProgress(label: String, modifier: Modifier = Modifier, percent: Int? = null) {
    val done = percent?.coerceIn(0, 100)
    val written = done?.let {
        fillText(Turevia.words.percent, Turevia.language, mapOf("value" to TextValue.Number(it.toLong())))
    }
    Column(
        modifier.fillMaxWidth().clearAndSetSemantics {
            contentDescription = label
            progressBarRangeInfo =
                if (done == null) ProgressBarRangeInfo.Indeterminate else ProgressBarRangeInfo(done.toFloat(), 0f..100f)
            written?.let { stateDescription = it }
        },
        Arrangement.spacedBy(TureviaSize.gap / 2),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
            Text(label, Modifier.weight(1f))
            written?.let { Text(it) }
        }
        ProgressLine(done)
    }
}

/**
 * Dönen simge ve yapılan işin adı. 0,3 saniyeden kısa işte görünmez; yeri baştan durur.
 * A spinning icon and the name of the work being done. It is not seen for work shorter than 0.3
 * seconds; its place is kept from the start.
 *
 * @param label verilmezse “Yükleniyor” yazar.
 * It says “Loading” if this is not given.
 */
@Composable
fun TureviaLoading(modifier: Modifier = Modifier, label: String = Turevia.words.loading) {
    var seen by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        delay(300)
        seen = true
    }
    val colors = Turevia.colors
    Row(
        modifier.alpha(if (seen) 1f else 0f).clearAndSetSemantics {
            if (seen) {
                contentDescription = label
                liveRegion = LiveRegionMode.Polite
            }
        },
        Arrangement.spacedBy(TureviaSize.gap),
        Alignment.CenterVertically,
    ) {
        Spinner(colors.accent)
        Text(label, color = colors.muted)
    }
}

/**
 * Liste ilk kez yüklenirken satırların yerini tutan taslak.
 * A placeholder that keeps the place of the rows while a list loads for the first time.
 */
@Composable
fun TureviaSkeleton(rows: Int, modifier: Modifier = Modifier) {
    val loading = Turevia.words.loading
    val color = Turevia.colors.line
    val fade by swing(1000)
    // Ekran okuyucu satırları gezmez, yüklendiğini bir kez söyler.
    // The screen reader does not go through the rows, it says once that they are loading.
    Column(
        modifier.fillMaxWidth().clearAndSetSemantics {
            contentDescription = loading
            liveRegion = LiveRegionMode.Polite
        },
    ) {
        repeat(rows) { row ->
            Box(Modifier.height(TureviaSize.row), Alignment.Center) {
                Box(
                    Modifier
                        .fillMaxWidth(if (row % 2 == 0) 0.45f else 0.7f)
                        .height(12.dp)
                        .graphicsLayer { alpha = 1f - 0.6f * fade }
                        .background(color, CircleShape),
                )
            }
        }
    }
}

/**
 * Durumu bir iki sözcükle yazan rozet.
 * A badge that tells a state in a word or two.
 *
 * @param active etkin durum; rozet temanın ana rengiyle dolar.
 * An active state; the badge is filled with the accent color of the theme.
 */
@Composable
fun TureviaBadge(
    label: String,
    modifier: Modifier = Modifier,
    tone: TureviaTone = TureviaTone.Plain,
    active: Boolean = false,
) {
    val colors = Turevia.colors
    val (ink, ground) = when {
        active -> colors.onAccent to colors.accent
        tone == TureviaTone.Plain -> colors.accent to colors.selected
        else -> colors.surface to tone.color(colors)
    }
    Pill(label, ink, ground, modifier.padding(vertical = 2.dp))
}

/**
 * Küçük yazılı, dolu ve yuvarlak zemin.
 * A filled round ground with a small text.
 */
@Composable
private fun Pill(text: String, ink: Color, ground: Color, modifier: Modifier = Modifier) = Text(
    text,
    modifier.background(ground, RoundedCornerShape(TureviaSize.panelRadius)).padding(TureviaSize.gap, 2.dp),
    color = ink,
    fontWeight = FontWeight.SemiBold,
    style = MaterialTheme.typography.bodySmall,
)

/**
 * Öğenin köşesindeki sayı veya nokta; sayı sıfırken görünmez.
 * The number or dot at the corner of an item; it is not seen while the number is zero.
 *
 * @param label ekran okuyucuda okunan tam adı: “3 okunmamış ileti”.
 * Its full name read by the screen reader: “3 unread messages”.
 * @param dot sayı yerine nokta görünür.
 * A dot is seen instead of the number.
 */
@Composable
fun TureviaCountBadge(
    count: Int,
    label: String,
    modifier: Modifier = Modifier,
    dot: Boolean = false,
    content: @Composable () -> Unit,
) = Box(modifier) {
    content()
    if (count > 0) {
        val colors = Turevia.colors
        val out = if (LocalLayoutDirection.current == LayoutDirection.Rtl) -0.25f else 0.25f
        Box(
            Modifier
                .align(Alignment.TopEnd)
                .graphicsLayer {
                    translationX = size.width * out
                    translationY = size.height * -0.25f
                }
                .clearAndSetSemantics { contentDescription = label },
        ) {
            if (dot) {
                Box(Modifier.size(10.dp).background(colors.danger, CircleShape))
            } else {
                Pill(badgeText(count.toUInt(), Turevia.language), colors.onDanger, colors.danger)
            }
        }
    }
}

/**
 * Gösterilecek kayıt olmayınca görünen açıklama: ne olmadığı, ne yapılabileceği ve düğmesi.
 * The explanation shown when there is nothing to show: what is missing, what can be done and its
 * button.
 */
@Composable
fun TureviaEmpty(
    title: String,
    modifier: Modifier = Modifier,
    text: String? = null,
    icon: TureviaIcon? = null,
    action: (@Composable () -> Unit)? = null,
) {
    val muted = Turevia.colors.muted
    Column(
        modifier.fillMaxWidth().padding(TureviaSize.gap * 2, TureviaSize.gap * 4),
        Arrangement.spacedBy(TureviaSize.gap),
        Alignment.CenterHorizontally,
    ) {
        icon?.let { TureviaIcon(it, color = muted, size = 32.dp) }
        Text(
            title,
            Modifier.semantics { heading() },
            textAlign = TextAlign.Center,
            style = MaterialTheme.typography.titleMedium,
        )
        text?.let { Text(it, Modifier.widthIn(max = 480.dp), color = muted, textAlign = TextAlign.Center) }
        action?.invoke()
    }
}
