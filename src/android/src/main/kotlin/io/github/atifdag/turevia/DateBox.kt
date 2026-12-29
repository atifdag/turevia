package io.github.atifdag.turevia

import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.DatePickerState
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.SelectableDates
import androidx.compose.material3.TimeInput
import androidx.compose.material3.TimePicker
import androidx.compose.material3.TimePickerDialog
import androidx.compose.material3.TimePickerDialogDefaults
import androidx.compose.material3.TimePickerDisplayMode
import androidx.compose.material3.isInputValid
import androidx.compose.material3.rememberTimePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.TextFieldValue
import java.time.LocalDate
import java.time.LocalTime
import java.util.Locale

/**
 * Takvimden seçilen gün.
 * The day chosen from the calendar.
 *
 * @param first seçilebilen ilk gün.
 * The first day that can be chosen.
 * @param last seçilebilen son gün.
 * The last day that can be chosen.
 */
class TureviaDayPick(
    val day: Day?,
    val first: Day? = null,
    val last: Day? = null,
    val onPick: (Day) -> Unit,
)

/**
 * Saat penceresinden seçilen saat.
 * The time chosen from the clock window.
 */
class TureviaTimePick(val time: Moment?, val onPick: (Moment) -> Unit)

/**
 * Tarih, saat veya ikisinin kutusu. Yazılır; yanındaki düğme telefonun takvimini ve saatini açar.
 * Box for a date, a time or both. It is typed into; the button next to it opens the phone's
 * calendar and clock.
 *
 * @param date verilirse takvim açılır.
 * If given, the calendar opens.
 * @param time verilirse saat açılır; ikisi de verilirse takvimden sonra açılır.
 * If given, the clock opens; if both are given, it opens after the calendar.
 */
@Composable
fun TureviaDateBox(
    naming: TureviaNaming,
    value: TextFieldValue,
    onEdit: (TextFieldValue) -> Unit,
    modifier: Modifier = Modifier,
    date: TureviaDayPick? = null,
    time: TureviaTimePick? = null,
    onSubmit: (() -> Unit)? = null,
) {
    val words = Turevia.words
    var calendar by rememberSaveable { mutableStateOf(false) }
    var clock by rememberSaveable { mutableStateOf(false) }
    val label = if (date == null) words.chooseTime else words.chooseDate
    EntryBox(
        naming,
        value,
        onEdit,
        modifier,
        // Rakam klavyesinde gün ile ay arasındaki nokta ve saatin iki noktası bulunmaz.
        // A digits keyboard has neither the dot between day and month nor the colon of the time.
        plain(KeyboardType.Text),
        style = boxText(leftToRight = true),
        trailing = {
            TureviaIconButton(
                if (date == null) TureviaIcon.Clock else TureviaIcon.Calendar,
                "$label: ${naming.label}",
                enabled = !naming.locked,
            ) { if (date == null) clock = true else calendar = true }
        },
        onSubmit = onSubmit,
    )
    if (calendar && date != null) {
        CalendarWindow(date, { onEdit(TextFieldValue()) }, { calendar = false }) {
            calendar = false
            date.onPick(it)
            clock = time != null
        }
    }
    if (clock && time != null) {
        ClockWindow(time.time, { clock = false }) {
            clock = false
            time.onPick(it)
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun CalendarWindow(date: TureviaDayPick, onClear: () -> Unit, onClose: () -> Unit, onPick: (Day) -> Unit) {
    val (words, language) = Turevia.words to Turevia.language
    val pick by rememberUpdatedState(onPick)
    val state = remember {
        val days = millis(date.first ?: Day(1900, 1, 1))..millis(date.last ?: Day(2100, 12, 31))
        val today = LocalDate.now().toEpochDay() * DAY
        val base = DatePickerState(
            Locale.forLanguageTag(language.phoneId),
            initialSelectedDateMillis = date.day?.let(::millis)?.takeIf { it in days },
            initialDisplayedMonthMillis = (date.day?.let(::millis) ?: today).coerceIn(days),
            yearRange = dayAt(days.first).year..dayAt(days.last).year,
            selectableDates = object : SelectableDates {
                override fun isSelectableDate(utcTimeMillis: Long) = utcTimeMillis in days
                override fun isSelectableYear(year: Int) = year in dayAt(days.first).year..dayAt(days.last).year
            },
        )
        // Basılan gün, zaten seçili olsa bile seçilmiş sayılır ve pencere kapanır.
        // The day pressed counts as chosen even if it is already the chosen one, and the window
        // closes.
        object : DatePickerState by base {
            override var selectedDateMillis: Long?
                get() = base.selectedDateMillis
                set(value) {
                    base.selectedDateMillis = value
                    value?.let { pick(dayAt(it)) }
                }
        }
    }
    val today = dayAt(LocalDate.now().toEpochDay() * DAY)
    DatePickerDialog(
        onDismissRequest = onClose,
        confirmButton = {
            Row {
                TureviaButton(words.clear, kind = TureviaButtonKind.Quiet) {
                    onClear()
                    onClose()
                }
                val allowed = state.selectableDates.isSelectableDate(millis(today))
                TureviaButton(words.today, kind = TureviaButtonKind.Quiet, enabled = allowed) { pick(today) }
            }
        },
    ) {
        InLanguage(language) { DatePicker(state, title = null, headline = null, showModeToggle = false) }
    }
}

/**
 * Kadrandaki sayıların birbirine değmediği en büyük yazı ölçeği.
 * The largest text scale at which the numbers on the dial do not touch each other.
 */
private const val DIAL_SCALE = 1.5f

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun ClockWindow(time: Moment?, onClose: () -> Unit, onPick: (Moment) -> Unit) {
    val (words, language) = Turevia.words to Turevia.language
    val start = remember { time ?: LocalTime.now().let { Moment(it.hour, it.minute) } }
    val state = rememberTimePickerState(start.hour, start.minute, !language.twelveHours)
    var typed by rememberSaveable { mutableStateOf(false) }
    // Yan tutulan telefonda kadran sığmaz, büyük yazıda sayıları birbirine değer; saat o zaman yalnız
    // yazılır.
    // The dial does not fit on a phone held sideways and its numbers touch in large text; the time
    // is only typed then.
    val dial = LocalDensity.current.fontScale <= DIAL_SCALE &&
        LocalWindowInfo.current.containerDpSize.height >= TimePickerDialogDefaults.MinHeightForTimePicker
    val mode = if (dial && !typed) TimePickerDisplayMode.Picker else TimePickerDisplayMode.Input
    TimePickerDialog(
        onDismissRequest = onClose,
        confirmButton = {
            TureviaButton(words.ok, kind = TureviaButtonKind.Quiet, enabled = state.isInputValid) {
                onPick(Moment(state.hour, state.minute))
            }
        },
        title = { InLanguage(language) { TimePickerDialogDefaults.Title(mode, Modifier.fillMaxWidth()) } },
        modeToggleButton = {
            if (dial) InLanguage(language) { TimePickerDialogDefaults.DisplayModeToggle({ typed = !typed }, mode) }
        },
        dismissButton = { TureviaButton(words.cancel, kind = TureviaButtonKind.Quiet, onClick = onClose) },
    ) {
        InLanguage(language) { if (mode == TimePickerDisplayMode.Picker) TimePicker(state) else TimeInput(state) }
    }
}

private const val DAY = 86_400_000L

/**
 * Material'in takvimi günü, o günün Londra'daki başlangıcıyla tutar.
 * Material's calendar keeps a day as the start of that day in London.
 */
private fun millis(day: Day) = LocalDate.of(day.year, day.month, day.day).toEpochDay() * DAY

private fun dayAt(millis: Long): Day =
    LocalDate.ofEpochDay(Math.floorDiv(millis, DAY)).let { Day(it.year, it.monthValue, it.dayOfMonth) }
