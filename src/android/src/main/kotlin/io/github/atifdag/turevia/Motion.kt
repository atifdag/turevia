package io.github.atifdag.turevia

import android.animation.ValueAnimator
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.material3.LocalContentColor
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp

/**
 * 0 ile 1 arasında gidip gelen değer. Telefonda hareketler kapatılmışsa ortada durur.
 * A value that goes back and forth between 0 and 1. It stands in the middle if animations are
 * turned off on the phone.
 */
@Composable
internal fun swing(millis: Int): State<Float> {
    if (!remember { ValueAnimator.areAnimatorsEnabled() }) return remember { mutableFloatStateOf(0.5f) }
    val change = infiniteRepeatable<Float>(tween(millis), RepeatMode.Reverse)
    return rememberInfiniteTransition().animateFloat(0f, 1f, change)
}

/**
 * Dönen simge. Telefonda hareketler kapatılmışsa durur.
 * The spinning icon. It stands still if animations are turned off on the phone.
 */
@Composable
internal fun Spinner(color: Color = LocalContentColor.current) {
    val turn by rememberInfiniteTransition().animateFloat(
        0f,
        360f,
        infiniteRepeatable(tween(1000, easing = LinearEasing)),
    )
    Canvas(Modifier.size(TureviaSize.icon).graphicsLayer { rotationZ = turn }) {
        val line = 2.dp.toPx()
        drawArc(
            color,
            startAngle = -90f,
            sweepAngle = 270f,
            useCenter = false,
            topLeft = Offset(line, line),
            size = Size(size.width - line * 2, size.height - line * 2),
            style = Stroke(line, cap = StrokeCap.Round),
        )
    }
}

/**
 * İşin biten bölümünü okuma yönünde dolduran çizgi; yüzde bilinmiyorsa hareket eder.
 * The line that fills the finished part of the work in the reading direction; it moves if the
 * percentage is not known.
 */
@Composable
internal fun ProgressLine(percent: Int?, modifier: Modifier = Modifier) {
    val colors = Turevia.colors
    val place = if (percent == null) swing(1500) else null
    Canvas(modifier.fillMaxWidth().height(4.dp)) {
        val round = CornerRadius(size.height / 2)
        val width = size.width * (percent?.div(100f) ?: 0.4f)
        val start = (size.width - width) * (place?.value ?: 0f)
        val left = if (layoutDirection == LayoutDirection.Rtl) size.width - width - start else start
        drawRoundRect(colors.line, cornerRadius = round)
        drawRoundRect(colors.accent, Offset(left, 0f), Size(width, size.height), round)
    }
}
