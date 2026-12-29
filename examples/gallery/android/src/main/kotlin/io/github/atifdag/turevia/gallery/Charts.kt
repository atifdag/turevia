package io.github.atifdag.turevia.gallery

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaCard
import io.github.atifdag.turevia.TureviaChart
import io.github.atifdag.turevia.TureviaSummary

/**
 * Özet kartları ve her türden bir grafik.
 * The summary cards and one chart of every kind.
 */
@Composable
internal fun Charts() {
    val language = Turevia.language
    val cards = remember(language) { sampleSummaries(language) }
    val charts = remember(language) { sampleCharts(language) }
    for (card in cards) TureviaSummary(card.label, card.value, change = card.change, values = card.trend)
    for (one in charts) {
        TureviaCard {
            Heading(one.title)
            TureviaChart(one.title, one.chart)
        }
    }
}
