package io.github.atifdag.turevia

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import java.time.LocalDate

/**
 * Kayıtları sunucudan gelen akış: kimin neyi ne zaman yaptığı, süzgeçleriyle. Eskiler “Daha fazla
 * göster” düğmesiyle gelir.
 * A timeline whose records come from a server: who did what and when, with its filters. The older ones
 * come with the “Show more” button.
 *
 * @param table uygulamanın Rust paketinde `moments` ile akış olarak kurulan tablo.
 * The table built as a timeline with `moments` in the app's Rust package.
 * @param today günlerin adı için bugün.
 * Today, for the names of the days.
 * @param filters yanlış verilirse süzgeçler görünmez; bir kaydın sayfasında yalnız o kaydın geçmişi için.
 * With false the filters are not seen; for the history of a single record on the page of that record.
 * @param onOpen basılan ilgili kaydın kısa adını alır.
 * Takes the short name of the pressed related record.
 */
@Composable
fun TureviaHistory(
    table: TureviaTable,
    modifier: Modifier = Modifier,
    today: Day = LocalDate.now().let { Day(it.year, it.monthValue, it.dayOfMonth) },
    filters: Boolean = true,
    onOpen: ((String) -> Unit)? = null,
) = Column(modifier.fillMaxWidth(), Arrangement.spacedBy(TureviaSize.gap * 2)) {
    val (state, words) = table.state to Turevia.words
    val days = remember(state, today) { table.core.days(today) }
    LaunchedEffect(table, state.asked) { table.load() }
    if (filters) TureviaFilterBar(table, search = false)
    if (days.isNotEmpty()) {
        val more = { table.change { loadMore() } }.takeIf { state.more && !state.failed }
        TureviaStream(days, onOpen = onOpen, onMore = more, busy = state.waiting)
    }
    val fault = if (state.failed) remember(state) { table.core.fault() } else null
    if (fault != null) {
        TureviaFault(fault, onRetry = { table.change { retry() } })
    } else if (days.isEmpty() && state.waiting) {
        TureviaSkeleton(5)
    } else if (days.isEmpty()) {
        val narrowed = filters && state.narrowed
        val title = if (narrowed) words.noResults else words.noRecords
        val clear = @Composable { TureviaButton(words.clear) { table.change { clearFilters() } } }
        TureviaEmpty(title, icon = TureviaIcon.Clock, action = clear.takeIf { narrowed })
    }
}
