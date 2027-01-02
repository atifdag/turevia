package io.github.atifdag.turevia

import android.net.Uri
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.focusGroup
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.autofill.ContentType
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.ParentDataModifier
import androidx.compose.ui.layout.Placeable
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp

/**
 * Ekrandaki form. Kuralları Rust'taki [core] taşır; [change] ile yapılan değişikliği ekran görür.
 * The form on the screen. Its rules are in [core], in Rust; the screen sees a change made with
 * [change].
 */
@Stable
class TureviaForm(val core: PhoneForm, private val draft: String? = null, private val store: TureviaStore? = null) {
    private var version by mutableIntStateOf(0)
    private var kept = draft?.let { store?.readDraft(it) }

    init {
        kept?.let(core::offerDraft)
    }

    /**
     * Odaklanacak alan.
     * The field to be focused.
     */
    internal var wanted by mutableStateOf<String?>(null)

    /**
     * Formdan bilgi okur; form değişince okuyan ekran yenilenir.
     * Reads information from the form; the screen that reads it is refreshed when the form changes.
     */
    fun <T> read(ask: PhoneForm.() -> T): T {
        version
        return core.ask()
    }

    /**
     * Formu değiştirir ve ekranı yeniler.
     * Changes the form and refreshes the screen.
     */
    fun <T> change(act: PhoneForm.() -> T): T = core.act().also {
        version++
        if (draft != null) {
            val now = core.draft()
            if (now != kept) store?.writeDraft(draft, now)
            kept = now
        }
    }

    /**
     * Bulunulan adım; ilki sıfırdır.
     * The current step; the first one is zero.
     */
    val step: Int get() = read { step() }

    /**
     * Kayıt sürüyor mu?
     * Is saving in progress?
     */
    val isSending: Boolean get() = read { isSending() }

    /**
     * Kaydedilmemiş değişiklik var mı?
     * Is there an unsaved change?
     */
    val isChanged: Boolean get() = read { isChanged() }

    /**
     * Kaydın sonucunu bildirir. Yazılanlar korunur.
     * Reports the result of saving. What was written is kept.
     */
    fun finish(saved: Boolean) = change { finish(saved) }

    /**
     * Sunucunun yapamadığı kaydı bildirir; kabul edilmeyen alanların hatası altlarına yazılır.
     * `false` dönerse cümle ayrıca gösterilir: `if (!form.receive(fault)) notices.show(fault, language)`.
     * Tells that the server could not save; the errors of the fields that were not accepted are
     * written below them. If it returns `false` the sentence is shown as well:
     * `if (!form.receive(fault)) notices.show(fault, language)`.
     */
    fun receive(fault: PhoneFault): Boolean = change { receive(fault) }
}

/**
 * Formu bir kez kurar ve ekran döndürülünce de korur. Dil değişince form da değişir.
 * Builds the form once and keeps it when the screen is rotated too. When the language changes, the
 * form changes too.
 *
 * @param make uygulamanın Rust paketindeki, formu kuran işlev.
 * The function in the app's Rust package that builds the form.
 */
@Composable
fun rememberTureviaForm(make: (Language) -> PhoneForm): TureviaForm = formOf(null, make)

/**
 * Yarım kalırsa [draft] adıyla saklanan form. Saklanan taslak varsa [TureviaFormView] bunu
 * kullanıcıya sorar. Parola, tek kullanımlık kod, kart numarası ve dosyalar saklanmaz. Kayıt
 * düzenleyen formda ad, kaydın kısa adını da içermelidir.
 * A form kept under the name [draft] if it is left unfinished. If there is a kept draft,
 * [TureviaFormView] asks the user about it. A password, a one-time code, a card number and files
 * are not kept. In a form that edits a record the name must also have the short name of the record.
 */
@Composable
fun rememberTureviaForm(draft: String, make: (Language) -> PhoneForm): TureviaForm = formOf(draft, make)

@Composable
private fun formOf(draft: String?, make: (Language) -> PhoneForm): TureviaForm {
    val (language, store) = Turevia.language to Turevia.store
    val form = retain(draft) { TureviaForm(make(language), draft, store) }
    remember(form, language) { form.change { changeLanguage(language) } }
    return form
}

private class Shown(
    val form: TureviaForm,
    val submit: () -> Unit,
    val onFiles: (List<Pair<Long, Uri>>) -> Unit,
    val onRetry: (Long) -> Unit,
)

private val LocalForm = staticCompositionLocalOf<Shown> { error("Form parçaları TureviaFormView { } içinde kullanılır.") }

/**
 * Formu ekranda gösterir. İçine alanlar ve düğmeler yazılır.
 * Shows the form on the screen. The fields and the buttons are written inside.
 *
 * @param onFiles listeye giren dosyaların numarası ve yeri; dosyayı uygulama gönderir.
 * The number and the place of the files that enter the list; the app sends the file.
 * @param onRetry gönderilemeyen dosya yeniden denenince çalışır.
 * Runs when a file that could not be sent is tried again.
 * @param onSave bütün alanlar doğruysa çalışır; bitince [TureviaForm.finish] çağrılır.
 * Runs if all the fields are right; [TureviaForm.finish] is called when it ends.
 */
@Composable
fun TureviaFormView(
    form: TureviaForm,
    modifier: Modifier = Modifier,
    onFiles: (List<Pair<Long, Uri>>) -> Unit = {},
    onRetry: (Long) -> Unit = {},
    onSave: () -> Unit,
    content: @Composable ColumnScope.() -> Unit,
) {
    val keyboard = LocalSoftwareKeyboardController.current
    val submit = {
        when (val pressed = form.change { pressSubmit() }) {
            is Pressed.Wrong -> form.wanted = pressed.name
            Pressed.Ready -> {
                keyboard?.hide()
                onSave()
            }
            Pressed.Next, Pressed.Busy -> Unit
        }
    }
    CompositionLocalProvider(LocalForm provides Shown(form, submit, onFiles, onRetry)) {
        Column(modifier.fillMaxWidth(), Arrangement.spacedBy(TureviaSize.gap * 2)) {
            if (form.read { hasDraft() }) DraftFound(form)
            content()
        }
    }
}

/**
 * Önceki açılıştan kalan taslağı bildirir; kullanıcı sürdürür veya boş başlar.
 * Tells of the draft left from the last time; the user continues it or starts empty.
 */
@Composable
private fun DraftFound(form: TureviaForm) = Column(verticalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
    val words = Turevia.words
    TureviaAlert(words.draftFound, tone = TureviaTone.Info)
    Row(horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
        TureviaButton(words.draftContinue, kind = TureviaButtonKind.Primary) { form.change { continueDraft() } }
        TureviaButton(words.draftDrop) { form.change { dropDraft() } }
    }
}

/**
 * Seçim alanının görünüşü.
 * How a choice field looks.
 */
enum class TureviaWidget {
    /**
     * Tek seçimde açılan liste, çoklu seçimde onay kutuları.
     * A list that opens for a single choice, checkboxes for a multiple choice.
     */
    Auto,

    /**
     * Tek seçimde seçeneklerin hepsi görünür.
     * All options of a single choice are visible.
     */
    Radios,

    /**
     * Yazınca daralan liste.
     * A list that narrows while typing.
     */
    Search,

    /**
     * Çoklu seçimde iki liste arasında taşıma.
     * Moving between two lists for a multiple choice.
     */
    Transfer,

    /**
     * Onay kutusu yerine açma kapama.
     * A switch instead of a checkbox.
     */
    Switch,
}

/**
 * Forma bağlı alan. Türüne uyan kutuyu kendisi çizer.
 * A field tied to the form. It draws the box that fits its kind by itself.
 *
 * @param unit yazının veya değerin yanındaki birim.
 * The unit next to the text or the value.
 * @param options seçeneklerin kısa adları ve yazıları.
 * The short names and texts of the options.
 * @param wide bütün satırı kaplasın mı? Verilmezse türü belirler.
 * Should it take the whole row? If not given, its kind decides.
 * @param marked zorunlu olmayan alanın adında “isteğe bağlı” yazsın mı? Yeterince açık bir onay
 * kutusunda gereksizdir.
 * Should the name of a field that is not required say “optional”? It is not needed on a checkbox that
 * is clear enough.
 * @param autofill telefonda kayıtlı bilgiden neyin önerileceği.
 * What is suggested from the information stored on the phone.
 * @param emptyRow açılan seçim listesinin başında seçimi kaldıran boş satır bulunsun mu? Verilmezse
 * yalnız zorunlu olmayan alanda bulunur.
 * Should the drop-down list start with an empty row that removes the choice? If not given, only a field
 * that is not required has it.
 * @param emptyText açılan seçim listesinde seçim yokken görünen metin. Verilmezse “Seçin” yazar.
 * The text shown in the drop-down list while nothing is chosen. “Choose” if not given.
 */
@Composable
fun TureviaField(
    name: String,
    label: String,
    modifier: Modifier = Modifier,
    help: String? = null,
    unit: String? = null,
    options: List<Pair<String, String>> = emptyList(),
    widget: TureviaWidget = TureviaWidget.Auto,
    wide: Boolean? = null,
    marked: Boolean = true,
    autofill: ContentType? = null,
    emptyRow: Boolean? = null,
    emptyText: String? = null,
) {
    val shown = LocalForm.current
    val form = shown.form
    val state by remember(form, name) { derivedStateOf { form.read { field(name) } } }
    val kind = state.kind
    val plain = state.required || !marked || kind is FieldKind.Slider
    val naming = TureviaNaming(label, help, state.error, plain, form.isSending)

    val focus = remember { FocusRequester() }
    val place = remember { BringIntoViewRequester() }
    LaunchedEffect(form.wanted) {
        if (form.wanted == name) {
            place.bringIntoView()
            focus.requestFocus()
            form.wanted = null
        }
    }
    var inside by remember { mutableStateOf(false) }
    val whole = wide ?: state.wide
    Box(
        modifier
            .then(if (whole) Wide else Modifier)
            .bringIntoViewRequester(place)
            .focusRequester(focus)
            .onFocusChanged {
                if (it.hasFocus != inside) {
                    inside = it.hasFocus
                    form.change { if (inside) enter(name) else leave(name) }
                }
            }
            .focusGroup(),
    ) {
        when (kind) {
            is FieldKind.Checkbox -> TureviaCheckbox(naming, state.on, switch = widget == TureviaWidget.Switch) { on ->
                form.change { tick(name, on) }
            }
            is FieldKind.Choice -> {
                val chosen = state.chosen.firstOrNull()
                Single(form, name, naming, options, chosen, widget, emptyRow, emptyText)
            }
            is FieldKind.Choices -> Several(form, name, naming, options, state.chosen, widget)
            is FieldKind.Files -> TureviaFilePicker(
                naming,
                state.files,
                many = kind.many,
                kinds = kind.kinds,
                onRetry = shown.onRetry,
                onRemove = { id -> form.change { removeFile(name, id) } },
            ) { picked ->
                val taken = form.change {
                    clearRefused(name)
                    picked.mapNotNull { file -> addFile(name, file.name, file.size)?.let { it to file.uri } }
                }
                if (taken.isNotEmpty()) shown.onFiles(taken)
            }
            is FieldKind.Slider ->
                TureviaRange(naming, state.position, kind.min..kind.max, step = kind.step, unit = unit) { value ->
                    form.change { slide(name, value) }
                }
            else -> Written(shown, name, naming, state, unit, autofill)
        }
    }
}

@Composable
private fun Single(
    form: TureviaForm,
    name: String,
    naming: TureviaNaming,
    options: List<Pair<String, String>>,
    chosen: String?,
    widget: TureviaWidget,
    emptyRow: Boolean?,
    emptyText: String?,
) {
    val choose = { id: String? -> form.change { choose(name, id) } }
    when (widget) {
        TureviaWidget.Radios -> TureviaRadios(naming, options, chosen, onSelect = choose)
        TureviaWidget.Search -> TureviaSearchSelect(naming, options, chosen, onSelect = choose)
        else -> TureviaSelect(
            naming,
            options,
            chosen,
            emptyRow = emptyRow,
            emptyText = emptyText,
            onSelect = choose,
        )
    }
}

@Composable
private fun Several(
    form: TureviaForm,
    name: String,
    naming: TureviaNaming,
    options: List<Pair<String, String>>,
    chosen: List<String>,
    widget: TureviaWidget,
) {
    val replace = { all: List<String> -> form.change { chooseAll(name, all) } }
    when (widget) {
        TureviaWidget.Search -> TureviaSearchChecks(naming, options, chosen, onChange = replace)
        TureviaWidget.Transfer -> TureviaTransfer(naming, options, chosen, onChange = replace)
        else -> TureviaChecks(naming, options, chosen) { id -> form.change { toggle(name, id) } }
    }
}

/**
 * Yazılan alanlar. Kutuda duracak yazıyı ve imlecin yerini kural belirler.
 * The fields that are typed into. The rule decides the text that stays in the box and the place of
 * the caret.
 */
@Composable
private fun Written(
    shown: Shown,
    name: String,
    naming: TureviaNaming,
    state: FieldState,
    unit: String?,
    autofill: ContentType?,
) {
    val form = shown.form
    val ruled = TextFieldValue(state.text, TextRange(state.caret))
    var typed by remember { mutableStateOf(ruled) }
    // Yazı ekranın dışından değiştiyse o gösterilir.
    // If the text was changed from outside the screen, that one is shown.
    val value = if (typed.text == state.text) typed else ruled
    val edit = { after: TextFieldValue ->
        val now = form.change { edit(name, after.text, after.selection.end) }
        typed = if (now.text == after.text) after else TextFieldValue(now.text, TextRange(now.caret))
    }
    when (val kind = state.kind) {
        is FieldKind.LongText -> TureviaLongText(naming, value, edit)
        is FieldKind.Password ->
            TureviaPasswordBox(naming, value, edit, autofill = autofill ?: ContentType.Password, onSubmit = shown.submit)
        is FieldKind.Color -> TureviaColorBox(naming, value, state.color, edit, onSubmit = shown.submit)
        is FieldKind.Moment -> {
            val day = TureviaDayPick(state.day, kind.first, kind.last) { form.change { pickDay(name, it) } }
            val time = TureviaTimePick(state.time) { form.change { pickTime(name, it) } }
            TureviaDateBox(
                naming,
                value,
                edit,
                date = day.takeIf { kind.hasDay },
                time = time.takeIf { kind.hasTime },
                onSubmit = shown.submit,
            )
        }
        else -> TureviaTextBox(
            naming,
            value,
            edit,
            keyboard = state.keyboard,
            leftToRight = state.leftToRight,
            number = kind is FieldKind.Number,
            sign = (kind as? FieldKind.Number)?.sign,
            unit = unit,
            autofill = autofill ?: when (state.keyboard) {
                FieldKeyboard.EMAIL -> ContentType.EmailAddress
                FieldKeyboard.PHONE -> ContentType.PhoneNumber
                FieldKeyboard.CODE -> ContentType.SmsOtpCode
                else -> null
            },
            onSubmit = shown.submit,
        )
    }
}

private object Wide : ParentDataModifier {
    override fun Density.modifyParentData(parentData: Any?) = Wide
}

/**
 * Alanları genişliğe göre bir ile dört eşit sütuna dizer.
 * Places the fields in one to four equal columns by the width.
 */
@Composable
fun TureviaFields(modifier: Modifier = Modifier, content: @Composable () -> Unit) =
    Layout(content, modifier.fillMaxWidth()) { fields, limits ->
        val (least, across, down) = listOf(240.dp, TureviaSize.gap * 2, TureviaSize.gap).map { it.roundToPx() }
        val columns = ((limits.maxWidth + across) / (least + across)).coerceIn(1, 4)
        val cell = (limits.maxWidth - across * (columns - 1)) / columns

        val rows = mutableListOf(mutableListOf<Placeable>())
        for (field in fields) {
            val whole = field.parentData == Wide
            if (rows.last().isNotEmpty() && (whole || rows.last().size == columns)) rows.add(mutableListOf())
            val width = if (whole) limits.maxWidth else cell
            rows.last().add(field.measure(limits.copy(minWidth = width, maxWidth = width, minHeight = 0)))
            if (whole) rows.add(mutableListOf())
        }
        if (rows.last().isEmpty()) rows.removeAt(rows.lastIndex)

        val heights = rows.map { row -> row.maxOf { it.height } }
        layout(limits.maxWidth, heights.sum() + down * (rows.size - 1).coerceAtLeast(0)) {
            var top = 0
            rows.forEachIndexed { index, row ->
                row.forEachIndexed { column, field -> field.placeRelative(column * (cell + across), top) }
                top += heights[index] + down
            }
        }
    }

/**
 * Gönderme düğmesi. Son adıma kadar “İleri” yazar ve sonraki adıma geçer.
 * The submit button. Until the last step it says “Next” and goes to the next step.
 */
@Composable
fun TureviaSubmit(label: String, modifier: Modifier = Modifier) {
    val shown = LocalForm.current
    val last = shown.form.read { step() == stepCount() - 1 }
    TureviaButton(
        if (last) label else Turevia.words.next,
        modifier,
        TureviaButtonKind.Primary,
        busy = shown.form.isSending,
        onClick = shown.submit,
    )
}

/**
 * Önceki adıma dönen düğme; ilk adımda görünmez.
 * The button that goes back to the previous step; it is not shown on the first step.
 */
@Composable
fun TureviaBack(modifier: Modifier = Modifier) {
    val form = LocalForm.current.form
    if (form.step > 0) {
        TureviaButton(Turevia.words.back, modifier, enabled = !form.isSending) { form.change { back() } }
    }
}

/**
 * Adımların adları. Bulunulan, biten ve kalan adım renkten başka numara ve işaretle de ayrılır.
 * The names of the steps. The current, finished and remaining steps are told apart by a number and a
 * mark too, not only by color.
 */
@Composable
fun TureviaSteps(names: List<String>, modifier: Modifier = Modifier) {
    val now = LocalForm.current.form.step
    val (words, colors) = Turevia.words to Turevia.colors
    val values = mapOf("step" to now + 1, "count" to names.size).mapValues { TextValue.Number(it.value.toLong()) }
    val told = fillText(words.step, Turevia.language, values)
    FlowRow(
        modifier.semantics {
            contentDescription = told
            liveRegion = LiveRegionMode.Polite
        },
        Arrangement.spacedBy(TureviaSize.gap * 2),
        Arrangement.spacedBy(TureviaSize.gap),
    ) {
        names.forEachIndexed { index, name ->
            val (done, current) = (index < now) to (index == now)
            Row(
                Modifier.clearAndSetSemantics {
                    contentDescription = if (done) "$name, ${words.done}" else name
                    selected = current
                },
                Arrangement.spacedBy(TureviaSize.gap),
                Alignment.CenterVertically,
            ) {
                Box(
                    Modifier
                        .size(28.dp)
                        .background(if (current) colors.accent else colors.background, CircleShape)
                        .border(1.dp, if (current) colors.accent else colors.control, CircleShape),
                    Alignment.Center,
                ) {
                    if (done) {
                        TureviaIcon(TureviaIcon.Check, Modifier.size(16.dp), color = colors.accent)
                    } else {
                        Text("${index + 1}", color = if (current) colors.onAccent else colors.muted)
                    }
                }
                val style = with(MaterialTheme.typography) { if (current) titleSmall else bodyMedium }
                Text(name, color = if (current) colors.text else colors.muted, style = style)
            }
        }
    }
}

/**
 * Okunan bilgiler: etiketler ve değerleri. Boş değere “Boş” yazar.
 * Information to read: labels and their values. An empty value is written as “Empty”.
 */
@Composable
fun TureviaDetails(rows: List<Pair<String, String>>, modifier: Modifier = Modifier) =
    Column(modifier.fillMaxWidth(), Arrangement.spacedBy(TureviaSize.gap)) {
        val colors = Turevia.colors
        for ((label, value) in rows) {
            Row(
                Modifier.semantics(mergeDescendants = true) {},
                Arrangement.spacedBy(TureviaSize.gap * 2),
            ) {
                Text(label, Modifier.weight(1f), color = colors.muted)
                val empty = value.isBlank()
                val color = if (empty) colors.muted else colors.text
                Text(if (empty) Turevia.words.empty else value, Modifier.weight(2f), color = color)
            }
        }
    }
