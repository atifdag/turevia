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
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import java.io.File

/**
 * Akış: kim, ne yaptı ve ne zaman. Günlere bölünür; yeni kayıt üsttedir.
 * Timeline: who did what and when. It is divided into days with the new record on top.
 *
 * @param days uygulamanın Rust paketinden gelen, `stream_days` ile hazırlanan günler.
 * The days that come from the app's Rust package, prepared with `stream_days`.
 * @param onOpen basılan ilgili kaydın kısa adını alır.
 * Takes the short name of the pressed related record.
 * @param onMore verilirse sonda eski kayıtları getiren düğme durur.
 * If given, there is a button at the end that brings the older records.
 * @param busy eski kayıtlar geliyor mu?
 * Are the older records on their way?
 */
@Composable
fun TureviaStream(
    days: List<StreamDay>,
    modifier: Modifier = Modifier,
    onOpen: ((String) -> Unit)? = null,
    onMore: (() -> Unit)? = null,
    busy: Boolean = false,
) = Column(modifier.fillMaxWidth()) {
    val words = Turevia.words
    if (days.isEmpty()) Text(words.noRecords, color = Turevia.colors.muted)
    for (day in days) {
        Text(
            day.title,
            Modifier.padding(bottom = TureviaSize.gap).semantics { heading() },
            color = Turevia.colors.muted,
            fontWeight = FontWeight.SemiBold,
        )
        day.records.forEachIndexed { at, record -> Record(record, at == day.records.lastIndex, onOpen) }
    }
    if (onMore != null) TureviaButton(words.showMore, busy = busy, onClick = onMore)
}

@Composable
private fun Record(record: StreamRecord, last: Boolean, onOpen: ((String) -> Unit)?) {
    val colors = Turevia.colors
    val small = MaterialTheme.typography.bodySmall
    Row(
        Modifier
            .fillMaxWidth()
            .drawBehind {
                // Kayıtları bağlayan çizgi, işaretin ortasından iner.
                // The line that ties the records goes down from the middle of the mark.
                if (last) return@drawBehind
                val middle = (MARK / 2).toPx()
                val x = if (layoutDirection == LayoutDirection.Rtl) size.width - middle else middle
                drawLine(colors.line, Offset(x, (MARK + 4.dp).toPx()), Offset(x, size.height - 4.dp.toPx()), 2.dp.toPx())
            }
            .padding(bottom = TureviaSize.gap * 2)
            .semantics(mergeDescendants = true) {},
        Arrangement.spacedBy(TureviaSize.gap * 1.5f),
    ) {
        Signed(record)
        Column(Modifier.weight(1f), Arrangement.spacedBy(TureviaSize.gap / 2)) {
            val told = buildAnnotatedString {
                record.person?.let {
                    withStyle(SpanStyle(fontWeight = FontWeight.SemiBold)) { append(it.name) }
                    append(" ")
                }
                append(record.title)
            }
            Text(told, style = running())
            Text(record.time, color = colors.muted, style = small)
            for (change in record.changes) Changed(change)
            record.comment?.let {
                val shape = RoundedCornerShape(TureviaSize.controlRadius)
                Text(it, Modifier.fillMaxWidth().background(colors.background, shape).padding(TureviaSize.gap * 1.5f))
            }
            val (id, title) = record.recordId to record.recordTitle
            if (title != null && onOpen != null && id != null) {
                TureviaButton(title, icon = TureviaIcon.File) { onOpen(id) }
            } else if (title != null) {
                Text(title, fontWeight = FontWeight.SemiBold)
            }
        }
    }
}

private val MARK = 40.dp

/**
 * Kişinin resmi ve köşesinde işin simgesi; kişi yoksa yalnız simge. Söylediklerini yazı da söyler.
 * The picture of the person with the icon of the work in its corner; only the icon if there is no
 * person. The text says the same things.
 */
@Composable
private fun Signed(record: StreamRecord) = Box(Modifier.size(MARK).clearAndSetSemantics {}) {
    val colors = Turevia.colors
    val tone = markTone(record.tone)
    val ground = if (tone == TureviaTone.Plain) colors.accent else tone.color(colors)
    val ink = if (tone == TureviaTone.Plain) colors.onAccent else colors.surface
    val person = record.person
    if (person != null) Face(person.name, picture(person.picture))
    val badge = if (person == null) Modifier.size(MARK - 4.dp) else Modifier.align(Alignment.BottomEnd).size(20.dp)
    Box(badge.border(2.dp, colors.surface, CircleShape).padding(1.dp).background(ground, CircleShape), Alignment.Center) {
        TureviaIcon(iconOf(record.icon), color = ink, size = if (person == null) TureviaSize.icon else 12.dp)
    }
}

@Composable
private fun Changed(change: StreamChange) {
    val colors = Turevia.colors
    val text = buildAnnotatedString {
        append("${change.label}: ")
        if (change.before.isNotEmpty()) {
            withStyle(SpanStyle(color = colors.muted, textDecoration = TextDecoration.LineThrough)) { append(change.before) }
            append("  ")
        }
        withStyle(SpanStyle(fontWeight = FontWeight.SemiBold)) { append(change.after) }
    }
    val style = running(MaterialTheme.typography.bodySmall)
    Text(text, Modifier.clearAndSetSemantics { contentDescription = change.told }, style = style)
}

/**
 * Yabancı bir adla başlayan cümle de ekranın yönünde yazılır.
 * A sentence that starts with a foreign name is written in the direction of the screen too.
 */
@Composable
private fun running(style: TextStyle = LocalTextStyle.current) =
    style.copy(textDirection = if (Turevia.language.rightToLeft) TextDirection.Rtl else TextDirection.Ltr)
