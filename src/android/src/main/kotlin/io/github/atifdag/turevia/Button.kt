package io.github.atifdag.turevia

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.LocalRippleConfiguration
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/**
 * Yazılı düğme.
 * Button with a text.
 *
 * @param busy iş sürüyor mu? Bekleyen düğme basılmaz ama odağı kaybetmez.
 * Is work in progress? A waiting button cannot be pressed but keeps the focus.
 * @param tip ipucunda görünen ve ekran okuyucuda okunan ek açıklama.
 * Extra explanation shown in the tooltip and read by the screen reader.
 */
@Composable
fun TureviaButton(
    label: String,
    modifier: Modifier = Modifier,
    kind: TureviaButtonKind = TureviaButtonKind.Secondary,
    icon: TureviaIcon? = null,
    busy: Boolean = false,
    enabled: Boolean = true,
    tip: String? = null,
    onClick: () -> Unit,
) {
    val description = tip?.let { "$label, $it" }
    Press(description, tip, modifier, kind, busy, enabled, TureviaSize.gap * 2, onClick) {
        if (busy || icon != null) {
            if (busy) Spinner() else TureviaIcon(icon!!)
            Spacer(Modifier.width(TureviaSize.gap))
        }
        Text(label, textAlign = TextAlign.Center)
    }
}

/**
 * Yalnız simge taşıyan düğme. [label] ekran okuyucuda okunur ve ipucunda görünür.
 * Button that carries only an icon. [label] is read by the screen reader and shown in the tooltip.
 */
@Composable
fun TureviaIconButton(
    icon: TureviaIcon,
    label: String,
    modifier: Modifier = Modifier,
    kind: TureviaButtonKind = TureviaButtonKind.Quiet,
    busy: Boolean = false,
    enabled: Boolean = true,
    onClick: () -> Unit,
) = Press(label, label, modifier, kind, busy, enabled, 0.dp, onClick) {
    if (busy) Spinner() else TureviaIcon(icon)
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun Press(
    description: String?,
    tip: String?,
    modifier: Modifier,
    kind: TureviaButtonKind,
    busy: Boolean,
    enabled: Boolean,
    side: Dp,
    onClick: () -> Unit,
    shape: Shape = RoundedCornerShape(TureviaSize.controlRadius),
    content: @Composable () -> Unit,
) {
    val colors = Turevia.colors
    val loading = Turevia.words.loading
    val source = remember { MutableInteractionSource() }
    val hovered by source.collectIsHoveredAsState()
    val pressed by source.collectIsPressedAsState()
    val share = when {
        !enabled || busy -> 0f
        pressed -> PRESS
        hovered -> HOVER
        else -> 0f
    }
    val bare = if (kind == TureviaButtonKind.Quiet) LocalInk.current else null
    val ground = kind.ground?.invoke(colors)?.mix(colors.text, share) ?: (bare ?: colors.text).copy(alpha = share)
    val text = bare ?: kind.text(colors)
    val border = kind.border?.invoke(colors)
    val fade = if (enabled) 1f else 0.5f

    Tip(tip, source) {
        // Basılınca zemini yukarıdaki renk değiştirir; Material'in dalgası yazının okunurluğunu düşürür.
        // The color above changes the ground when pressed; Material's ripple would make the text
        // harder to read.
        CompositionLocalProvider(LocalRippleConfiguration provides null) {
            Button(
                onClick = { if (!busy) onClick() },
                modifier = modifier
                    .sizeIn(minWidth = TureviaSize.touch, minHeight = TureviaSize.touch)
                    .focusRing(keyboardFocus(source), TureviaSize.controlRadius, color = bare ?: colors.accent)
                    .semantics {
                        if (description != null) contentDescription = description
                        if (busy) {
                            stateDescription = loading
                            disabled()
                        }
                    },
                enabled = enabled,
                shape = shape,
                colors = ButtonDefaults.buttonColors(
                    containerColor = ground,
                    contentColor = text,
                    disabledContainerColor = ground.copy(alpha = ground.alpha * fade),
                    disabledContentColor = text.copy(alpha = fade),
                ),
                elevation = null,
                border = border?.let { BorderStroke(1.dp, it.copy(alpha = fade)) },
                contentPadding = PaddingValues(side, TureviaSize.gap),
                interactionSource = source,
            ) { content() }
        }
    }
}
