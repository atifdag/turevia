package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.LocalRippleConfiguration
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.LocalAccessibilityManager
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay

internal class Notice(val id: Long, val text: String, val tone: TureviaTone, val action: String?, val onAction: () -> Unit)

/**
 * Ekrandaki bildirimler. Süresini, sırasını ve yerini kendisi ayarlar; ekran dönünce kalırlar.
 * The notices on the screen. It sets their time, order and place by itself; they stay when the
 * screen turns.
 */
@Stable
class TureviaNotices internal constructor() {
    private val order = NoticeOrder()
    private val known = mutableMapOf<Long, Notice>()

    internal var shown by mutableStateOf(emptyList<Notice>())
        private set

    /**
     * Bildirimi gösterir. Hata, kullanıcı kapatana kadar kalır.
     * Shows the notice. An error stays until the user closes it.
     *
     * @param action bildirimin tek düğmesi, örneğin “Geri al”.
     * The only button of the notice, for example “Undo”.
     * @param onAction düğmenin işi. Ekrandan çıkılmışken de çalışır; bu yüzden ekranın değerine değil,
     * uygulamanın kaydına dokunmalıdır.
     * The work of the button. It runs after the screen was left too; so it should change the app's
     * record, not a value of the screen.
     */
    fun show(
        text: String,
        tone: TureviaTone = TureviaTone.Success,
        action: String? = null,
        onAction: () -> Unit = {},
    ) {
        val id = order.push(tone == TureviaTone.Danger)
        known[id] = Notice(id, text, tone, action, onAction)
        refresh()
    }

    internal fun close(id: Long) {
        order.close(id)
        refresh()
    }

    private fun refresh() {
        val now = order.shown().mapNotNull(known::get)
        for (gone in shown - now.toSet()) known.remove(gone.id)
        shown = now
    }
}

/**
 * Bildirimlerin köşesi: geniş ekranda sağ alt, dar ekranda alt orta.
 * The corner of the notices: bottom right on a wide screen, bottom middle on a narrow one.
 */
@Composable
internal fun BoxScope.NoticeCorner(notices: TureviaNotices) {
    if (notices.shown.isEmpty()) return
    val wide = LocalWindowInfo.current.containerDpSize.width >= 640.dp
    Column(
        Modifier
            .align(if (wide) AbsoluteAlignment.BottomRight else Alignment.BottomCenter)
            .safeDrawingPadding()
            // Ekrana sığmayınca en yenisi görünür, eskilere kaydırılır.
            // If they do not fit on the screen the newest one is seen and the older ones are scrolled to.
            .verticalScroll(rememberScrollState(), reverseScrolling = true)
            .padding(TureviaSize.gap * 2),
        Arrangement.spacedBy(TureviaSize.gap),
        if (wide) AbsoluteAlignment.Right else Alignment.CenterHorizontally,
    ) {
        for (notice in notices.shown) key(notice.id) { Bar(notice) { notices.close(notice.id) } }
    }
}

@Composable
private fun Bar(notice: Notice, close: () -> Unit) {
    val colors = Turevia.colors
    val source = remember { MutableInteractionSource() }
    val hovered by source.collectIsHoveredAsState()
    var focused by remember { mutableStateOf(false) }
    val usual = noticeSeconds(notice.action != null) * 1000
    // Telefonda yazıları okumak için daha uzun süre istenmişse o kadar kalır.
    // It stays longer if the user asked for more time to read on the phone.
    val time = LocalAccessibilityManager.current
        ?.calculateRecommendedTimeoutMillis(usual, containsIcons = true, containsText = true, containsControls = true)
        ?: usual
    if (notice.tone != TureviaTone.Danger && !hovered && !focused) {
        LaunchedEffect(Unit) {
            delay(time)
            close()
        }
    }
    val shape = RoundedCornerShape(TureviaSize.controlRadius)
    CompositionLocalProvider(LocalContentColor provides colors.surface) {
        Row(
            Modifier
                .widthIn(max = 416.dp)
                .shadow(6.dp, shape)
                .background(notice.tone.color(colors), shape)
                .hoverable(source)
                .onFocusChanged { focused = it.hasFocus }
                .padding(start = TureviaSize.gap * 1.5f),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Told(
                notice.tone,
                notice.text,
                colors.surface,
                Modifier.weight(1f, fill = false).padding(vertical = TureviaSize.gap),
            )
            notice.action?.let { action ->
                Flat({
                    close()
                    notice.onAction()
                }) { Text(action) }
            }
            Flat(close, Turevia.words.close) { TureviaIcon(TureviaIcon.Close) }
        }
    }
}

/**
 * Dolu zeminin üstündeki, zeminin yazısıyla aynı renkte düğme.
 * A button on a filled ground, in the same color as the text of the ground.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun Flat(onClick: () -> Unit, label: String? = null, content: @Composable () -> Unit) {
    val ink = LocalContentColor.current
    val source = remember { MutableInteractionSource() }
    val hovered by source.collectIsHoveredAsState()
    val pressed by source.collectIsPressedAsState()
    val share = if (pressed) PRESS else if (hovered) HOVER else 0f
    CompositionLocalProvider(LocalRippleConfiguration provides null) {
        TextButton(
            onClick,
            Modifier
                .sizeIn(minWidth = TureviaSize.touch, minHeight = TureviaSize.touch)
                .focusRing(keyboardFocus(source), TureviaSize.controlRadius, inside = true, color = ink)
                .semantics { label?.let { contentDescription = it } },
            shape = RoundedCornerShape(TureviaSize.controlRadius),
            colors = ButtonDefaults.textButtonColors(ink.copy(alpha = share), ink),
            contentPadding = PaddingValues(TureviaSize.gap),
            interactionSource = source,
        ) { Box { content() } }
    }
}
