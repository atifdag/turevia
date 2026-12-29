package io.github.atifdag.turevia.gallery

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import io.github.atifdag.turevia.Sending
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaBack
import io.github.atifdag.turevia.TureviaCard
import io.github.atifdag.turevia.TureviaDetails
import io.github.atifdag.turevia.TureviaField
import io.github.atifdag.turevia.TureviaFields
import io.github.atifdag.turevia.TureviaFormView
import io.github.atifdag.turevia.TureviaSeparator
import io.github.atifdag.turevia.TureviaSize
import io.github.atifdag.turevia.TureviaSteps
import io.github.atifdag.turevia.TureviaSubmit
import io.github.atifdag.turevia.TureviaWidget
import io.github.atifdag.turevia.rememberTureviaForm
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/**
 * Bütün alan türlerini gösteren üç adımlı form.
 * The form with three steps that shows every kind of field.
 */
@Composable
internal fun SampleForm(texts: GalleryTexts) = TureviaCard {
    val language = Turevia.language
    val form = rememberTureviaForm(::sampleForm)
    val scope = rememberCoroutineScope()
    var sent by remember { mutableStateOf<List<Detail>?>(null) }

    // Sunucu yoktur; gönderme taklit edilir. İlk deneme yarıda kesilir, yeniden deneme düğmesi böyle
    // görünür.
    // There is no server; sending is imitated. The first try stops halfway; this is how the retry
    // button can be seen.
    fun imitate(id: Long, end: Sending) {
        form.change { setFile("papers", id, Sending.Going(40)) }
        scope.launch {
            delay(800)
            form.change { setFile("papers", id, end) }
        }
    }

    Heading(texts.form)
    TureviaFormView(
        form,
        onFiles = { files -> for ((id) in files) imitate(id, Sending.Failed) },
        onRetry = { imitate(it, Sending.Done) },
        onSave = {
            scope.launch {
                delay(800)
                form.finish(true)
                sent = sampleSummary(form.core, language)
            }
        },
    ) {
        TureviaSteps(listOf(texts.stepPerson, texts.stepWork, texts.stepSend))
        TureviaFields {
            for (field in sampleFields(form.step, language)) {
                TureviaField(
                    field.name,
                    field.label,
                    help = field.help,
                    unit = "%".takeIf { field.name == "level" },
                    options = field.options.named(),
                    widget = widget(field.name),
                )
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
            TureviaBack()
            TureviaSubmit(Turevia.words.save)
        }
    }
    sent?.let { rows ->
        Text(texts.saved, color = Turevia.colors.muted)
        TureviaSeparator()
        Heading(texts.summary)
        TureviaDetails(rows.map { it.label to it.value })
    }
}

/**
 * Seçim alanlarının görünüşü.
 * How the choice fields look.
 */
private fun widget(name: String) = when (name) {
    "contact" -> TureviaWidget.Radios
    "city", "languages" -> TureviaWidget.Search
    "teams" -> TureviaWidget.Transfer
    "news" -> TureviaWidget.Switch
    else -> TureviaWidget.Auto
}
