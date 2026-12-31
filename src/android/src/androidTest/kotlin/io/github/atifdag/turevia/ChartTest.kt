package io.github.atifdag.turevia

import androidx.compose.runtime.Composable
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertRangeInfoEquals
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipe
import org.junit.Rule
import org.junit.Test

/**
 * Grafiğin ve özet kartının okunması.
 * How the chart and the summary card are read.
 */
class ChartTest {
    @get:Rule
    val screen = createComposeRule()

    private fun show(language: String = "tr", content: @Composable () -> Unit) = screen.setContent {
        Turevia(language = chooseLanguage(language)) { content() }
    }

    private fun said(text: String) = SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, text)

    /**
     * Üç aylık tek serili sütun grafiği.
     * A column chart of three months with one series.
     */
    private fun months(): PhoneChart {
        val values = listOf("Ocak" to 10, "Şubat" to 20, "Mart" to 30)
        return PhoneChart(
            kind = PhoneChartKind.COLUMNS,
            empty = false,
            slots = 1,
            ticks = listOf(ChartTick(0f, "0", true), ChartTick(1f, "30", false)),
            bars = values.mapIndexed { at, (_, value) -> ChartBar(at, 0, 0, 0f, value / 30f, true) },
            runs = emptyList(),
            slices = emptyList(),
            legend = listOf(ChartEntry(0, "Satışlar", "")),
            total = "",
            spots = values.mapIndexed { at, (name, value) ->
                val entry = ChartEntry(0, "Satışlar", "$value")
                ChartSpot(name, listOf(entry), "$name, Satışlar: $value", (at + 0.5f) / 3, emptyList())
            },
        )
    }

    /**
     * Neyi: dokunulan ve parmağın kaydığı yerin okunması. Niçin: çizim ile dokunma yeri kayarsa
     * yanlış ayın değeri okunur. Nasıl: ilk aya dokunulur, parmak son aya kaydırılır, aynı yere bir
     * daha dokunulup kapatılır.
     * What: the place that is touched and slid to is read. Why: if the drawing and the touch drift
     * apart, the value of the wrong month is read. How: the first month is touched, the finger slides
     * to the last one, and the same place is touched again to close it.
     */
    @Test
    fun theTouchedPlaceIsRead() {
        show { TureviaChart("Satışlar grafiği", months()) }
        val chart = screen.onNodeWithContentDescription("Satışlar grafiği")
        chart.performTouchInput { down(percentOffset(0.2f, 0.5f)); up() }
        chart.assert(said("Ocak, Satışlar: 10"))
        chart.performTouchInput { swipe(percentOffset(0.2f, 0.5f), percentOffset(0.95f, 0.5f)) }
        chart.assert(said("Mart, Satışlar: 30"))
        chart.performTouchInput { down(percentOffset(0.95f, 0.5f)); up() }
        chart.assert(said("Seçin"))
    }

    /**
     * Neyi: sağdan sola dilde ilk ayın sağda durması. Niçin: okuma yönü ters kalırsa zaman geriye
     * akar. Nasıl: Arapçada sağ uca dokunulur ve ilk ayın okunduğuna bakılır.
     * What: the first month stands on the right in a right to left language. Why: if the reading
     * direction stayed reversed, time would flow backwards. How: the right end is touched in Arabic
     * and the first month must be read.
     */
    @Test
    fun theFirstMonthIsOnTheRightInArabic() {
        show("ar") { TureviaChart("Satışlar grafiği", months()) }
        val chart = screen.onNodeWithContentDescription("Satışlar grafiği")
        chart.performTouchInput { down(percentOffset(0.8f, 0.5f)); up() }
        chart.assert(said("Ocak, Satışlar: 10"))
    }

    /**
     * Neyi: ekran okuyucunun ses tuşuyla ay ay gezmesi. Niçin: görmeyen kullanıcı grafiğe
     * dokunarak yer seçemez. Nasıl: değeri artırma isteği iki kez, azaltma bir kez gönderilir ve
     * uçtan taşmadığına bakılır.
     * What: the screen reader walks month by month with the volume keys. Why: a user who cannot see
     * cannot pick a place by touching the chart. How: the request to increase is sent twice, the one
     * to decrease once, and it must not go beyond the end.
     */
    @Test
    fun theScreenReaderWalksThroughThePlaces() {
        show { TureviaChart("Satışlar grafiği", months()) }
        val chart = screen.onNodeWithContentDescription("Satışlar grafiği")
        val go = { to: Float -> chart.performSemanticsAction(SemanticsActions.SetProgress) { it(to) } }
        chart.assertRangeInfoEquals(ProgressBarRangeInfo(-1f, -1f..2f, 2))
        go(0f)
        go(1f)
        chart.assert(said("Şubat, Satışlar: 20"))
        go(0f)
        chart.assert(said("Ocak, Satışlar: 10"))
        repeat(5) { go(2f) }
        chart.assert(said("Mart, Satışlar: 30"))
    }

    /**
     * Neyi: düğmenin aynı değerleri tablo olarak göstermesi. Niçin: renkleri ayırt edemeyen veya çok
     * büyük yazı kullanan kişi değerleri oradan okur. Nasıl: düğmeye basılır, satırın bütünüyle
     * okunduğuna ve grafiğe dönülebildiğine bakılır.
     * What: the button shows the same values as a table. Why: people who cannot tell the colors apart
     * or use very large text read the values there. How: the button is pressed, a row must be read as
     * a whole, and it must be possible to return to the chart.
     */
    @Test
    fun theSameValuesAreShownAsATable() {
        show { TureviaChart("Satışlar grafiği", months()) }
        val words = Words(readyWords(chooseLanguage("tr")))
        screen.onNodeWithContentDescription(words.showTable).performClick()
        screen.onNodeWithContentDescription("Şubat, Satışlar: 20").assertExists()
        screen.onNodeWithContentDescription(words.showChart).performClick()
        screen.onNodeWithContentDescription("Şubat, Satışlar: 20").assertDoesNotExist()
    }

    /**
     * Neyi: özet kartının tek cümle olarak okunması. Niçin: ok ve renk ekran okuyucuya hiçbir şey
     * söylemez. Nasıl: azalan bir değerin kartı çizilir ve yönünün sözle okunduğuna bakılır.
     * What: the summary card is read as one sentence. Why: the arrow and the color tell nothing to a
     * screen reader. How: the card of a falling value is drawn and its direction must be read in
     * words.
     */
    @Test
    fun theSummaryTellsItsDirectionInWords() {
        val change = changeBetween(200, 150, "geçen aya göre", false)
        show { TureviaSummary("Siparişler", "150", change = change, values = listOf(180, 200, 150)) }
        val less = Words(readyWords(chooseLanguage("tr"))).decrease
        screen.onNodeWithContentDescription("Siparişler: 150, $less %25 geçen aya göre").assertExists()
    }
}
