import SwiftUI
import Turevia

/// Özet kartları ve her türden bir grafik.
/// The summary cards and one chart of every kind.
struct Charts: View {
    @Environment(\.turevia) private var turevia

    var body: some View {
        ForEach(sampleSummaries(language: turevia.language), id: \.label) { card in
            TureviaSummary(card.label, value: card.value, change: card.change, values: card.trend)
        }
        ForEach(sampleCharts(language: turevia.language), id: \.title) { one in
            TureviaCard {
                Heading(one.title)
                TureviaChart(one.title, one.chart)
            }
        }
    }
}
