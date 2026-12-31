package io.github.atifdag.turevia

import android.view.accessibility.AccessibilityManager
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.PlainTooltip
import androidx.compose.material3.Text
import androidx.compose.material3.TooltipAnchorPosition
import androidx.compose.material3.TooltipBox
import androidx.compose.material3.TooltipDefaults
import androidx.compose.material3.rememberTooltipState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventTimeoutCancellationException
import androidx.compose.ui.input.pointer.PointerType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.SemanticsPropertyReceiver
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.unit.Dp
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/**
 * Odak bu parçada mı ve klavyeyle mi geldi?
 * Is the focus on this part, and did it arrive by keyboard?
 */
@Composable
internal fun keyboardFocus(source: InteractionSource): Boolean {
    val focused by source.collectIsFocusedAsState()
    return focused && LocalInputModeManager.current.inputMode == InputMode.Keyboard
}

/**
 * TalkBack gibi, dokunulanı okuyan bir ekran okuyucu açık mı?
 * Is a screen reader that reads what is touched, such as TalkBack, on?
 */
@Composable
internal fun screenReader(): Boolean {
    val context = LocalContext.current
    val manager = remember(context) { context.getSystemService(AccessibilityManager::class.java) }
    var on by remember(manager) { mutableStateOf(manager.isTouchExplorationEnabled) }
    DisposableEffect(manager) {
        val told = AccessibilityManager.TouchExplorationStateChangeListener { on = it }
        manager.addTouchExplorationStateChangeListener(told)
        onDispose { manager.removeTouchExplorationStateChangeListener(told) }
    }
    return on
}

/**
 * Birlikte okunan parçaların adı. Ad içindekilerden önce okunur; yeri söylenmezse TalkBack onu
 * sayfanın sonunda okur ve içindekileri yandakilerle karıştırır.
 * The name of parts that are read together. The name is read before what is inside; if its place is
 * not told, TalkBack reads it at the end of the page and mixes what is inside with what is beside.
 */
internal fun SemanticsPropertyReceiver.group(name: String) {
    contentDescription = name
    isTraversalGroup = true
}

/**
 * Odak çerçevesi. Kendi alanını kırpan parçada çerçeve içeri çizilir.
 * The focus ring. In a part that clips its own area the ring is drawn inside.
 */
@Composable
internal fun Modifier.focusRing(
    visible: Boolean,
    radius: Dp,
    inside: Boolean = false,
    color: Color = Turevia.colors.accent,
): Modifier {
    if (!visible) return this
    return drawWithContent {
        drawContent()
        val line = TureviaSize.focus.toPx()
        val out = if (inside) -line / 2 else line * 1.5f
        drawRoundRect(
            color,
            topLeft = Offset(-out, -out),
            size = Size(size.width + out * 2, size.height + out * 2),
            cornerRadius = CornerRadius((radius.toPx() + out).coerceAtLeast(0f)),
            style = Stroke(line),
        )
    }
}

/**
 * İpucu: fareyle bekleyince, basılı tutunca ve klavyeyle odaklanınca açılır.
 * Tooltip: opens when the mouse rests, on a long press and when focused by keyboard.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun Tip(text: String?, source: InteractionSource, content: @Composable () -> Unit) {
    if (text == null) return content()
    val state = rememberTooltipState(isPersistent = true)
    val focused = keyboardFocus(source)
    val hovered by source.collectIsHoveredAsState()
    val scope = rememberCoroutineScope()
    LaunchedEffect(focused, hovered) {
        if (hovered && !focused) delay(500)
        if (hovered || focused) state.show() else state.dismiss()
    }
    LaunchedEffect(source) {
        source.interactions.collect { if (it is PressInteraction.Release) state.dismiss() }
    }
    TooltipBox(
        positionProvider = TooltipDefaults.rememberTooltipPositionProvider(TooltipAnchorPosition.Above),
        tooltip = { PlainTooltip { Text(text) } },
        state = state,
        modifier = Modifier
            .onPreviewKeyEvent {
                val close = it.key == Key.Escape && it.type == KeyEventType.KeyDown && state.isVisible
                if (close) state.dismiss()
                close
            }
            .onHold { _ -> scope.launch { state.show() } },
        focusable = false,
        // Material fareyle beklemeden açar.
        // Material opens it for the mouse without waiting.
        enableUserInput = false,
        content = content,
    )
}

/**
 * Parmak basılı tutulunca çalışır; parmak kalkınca düğmeye basılmış sayılmaz.
 * Runs when a finger is held down; lifting the finger does not count as pressing the button.
 */
internal fun Modifier.onHold(act: (Offset) -> Unit) = pointerInput(Unit) {
    awaitEachGesture {
        val first = PointerEventPass.Initial
        val down = awaitFirstDown(requireUnconsumed = false, pass = first)
        if (down.type == PointerType.Mouse) return@awaitEachGesture
        try {
            withTimeout(viewConfiguration.longPressTimeoutMillis) { waitForUpOrCancellation(first) }
        } catch (_: PointerEventTimeoutCancellationException) {
            act(down.position)
            do {
                val event = awaitPointerEvent(first)
                event.changes.forEach { it.consume() }
            } while (event.changes.any { it.pressed })
        }
    }
}
