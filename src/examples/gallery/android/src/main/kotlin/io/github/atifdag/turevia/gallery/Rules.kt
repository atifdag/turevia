package io.github.atifdag.turevia.gallery

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaDialog
import io.github.atifdag.turevia.TureviaField
import io.github.atifdag.turevia.TureviaFields
import io.github.atifdag.turevia.TureviaFormView
import io.github.atifdag.turevia.TureviaHistory
import io.github.atifdag.turevia.TureviaSettings
import io.github.atifdag.turevia.TureviaSubmit
import io.github.atifdag.turevia.rememberTureviaForm
import io.github.atifdag.turevia.rememberTureviaTable

/**
 * Kimin neyi ne zaman değiştirdiği.
 * Who changed what and when.
 */
@Composable
internal fun Changes() {
    val say = say()
    TureviaHistory(rememberTureviaTable(::changeHistory), today = sampleToday()) { say(it) }
}

/**
 * Kurumun ayarları ve bir ayara kurumlar için sınır çizilen pencere.
 * The settings of the organization and the window where a limit is set for the tenants on a setting.
 */
@Composable
internal fun Rules(texts: GalleryTexts) {
    val language = Turevia.language
    val say = say()
    val rules = retain { OrgRules() }
    val form = rememberTureviaForm(rules::form)
    var version by rememberSaveable { mutableIntStateOf(0) }
    var limited by rememberSaveable { mutableStateOf<String?>(null) }
    val parts = remember(language, version) { rules.parts(language) }
    TureviaSettings(
        form,
        parts,
        onBack = { name ->
            form.change { rules.back(this, name) }
            version++
        },
        onLimit = { limited = it },
    ) {
        form.change { rules.save(this) }
        form.finish(true)
        version++
        say(texts.noticeSaved)
    }
    limited?.let { name ->
        Limit(rules, name, { limited = null }) {
            limited = null
            version++
            say(texts.noticeSaved)
        }
    }
}

@Composable
private fun Limit(rules: OrgRules, name: String, close: () -> Unit, saved: () -> Unit) {
    val (language, words) = Turevia.language to Turevia.words
    val form = rememberTureviaForm { checkNotNull(rules.limitForm(it, name)) }
    TureviaDialog("${words.tenantLimit}: ${rules.title(language, name)}", close) {
        TureviaFormView(form, onSave = {
            rules.limit(form.core, name)
            form.finish(true)
            saved()
        }) {
            TureviaFields {
                for (field in rules.limitFields(language, name)) {
                    val options = field.options.map { it.id to it.name }
                    TureviaField(field.name, field.label, options = options, marked = false)
                }
            }
            TureviaSubmit(words.save)
        }
    }
}
