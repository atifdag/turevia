package io.github.atifdag.turevia

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight

/**
 * Uygulamanın ayar ekranı: bölümlere ayrılmış ayarlar, her değerin nereden geldiği, kendi değerini
 * bırakma düğmesi ve sistem yöneticisi için sınır düğmesi. Değerler “Kaydet” ile birlikte gönderilir.
 * The settings screen of an app: settings in parts, where each value comes from, a button that lets go
 * of the own value and a limit button for the system administrator. The values are sent together with
 * “Save”.
 *
 * @param parts uygulamanın Rust paketinden gelen, `setting_parts` ile hazırlanan bölümler.
 * The parts that come from the app's Rust package, prepared with `setting_parts`.
 * @param onBack kendi değerini bırakma düğmesine basılınca ayarın adını alır.
 * Takes the name of the setting when the button that lets go of the own value is pressed.
 * @param onLimit sınır düğmesine basılınca ayarın adını alır.
 * Takes the name of the setting when the limit button is pressed.
 * @param onSave bütün alanlar doğruysa çalışır; bitince [TureviaForm.finish] çağrılır.
 * Runs if all the fields are right; [TureviaForm.finish] is called when it ends.
 */
@Composable
fun TureviaSettings(
    form: TureviaForm,
    parts: List<SettingPart>,
    modifier: Modifier = Modifier,
    onBack: ((String) -> Unit)? = null,
    onLimit: ((String) -> Unit)? = null,
    onSave: () -> Unit,
) = TureviaFormView(form, modifier, onSave = onSave) {
    for (part in parts) {
        Text(
            part.title,
            Modifier.semantics { heading() },
            fontWeight = FontWeight.SemiBold,
            style = MaterialTheme.typography.titleMedium,
        )
        val rows = part.settings.map { row -> @Composable { Line(form, row, onBack, onLimit) } }
        TureviaSettingsCard(*rows.toTypedArray())
    }
    TureviaSubmit(Turevia.words.save)
}

@Composable
private fun Line(
    form: TureviaForm,
    row: SettingRow,
    onBack: ((String) -> Unit)?,
    onLimit: ((String) -> Unit)?,
) = Column(verticalArrangement = Arrangement.spacedBy(TureviaSize.gap / 2)) {
    val switch = form.read { field(row.name) }.kind is FieldKind.Checkbox
    TureviaField(
        row.name,
        row.label,
        help = row.help,
        options = row.options.map { it.id to it.label },
        widget = if (switch) TureviaWidget.Switch else TureviaWidget.Auto,
        marked = false,
        emptyRow = false,
    )
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        val small = MaterialTheme.typography.bodySmall
        Text(row.note, Modifier.padding(end = TureviaSize.gap), color = Turevia.colors.muted, style = small)
        val back = row.back
        if (back != null && onBack != null) {
            TureviaButton(back, icon = TureviaIcon.Undo, kind = TureviaButtonKind.Quiet) { onBack(row.name) }
        }
        if (row.limited && onLimit != null) {
            val limit = Turevia.words.tenantLimit
            TureviaButton(limit, icon = TureviaIcon.Lock, kind = TureviaButtonKind.Quiet) { onLimit(row.name) }
        }
    }
}
