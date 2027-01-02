import SwiftUI

/// Kayıtları sunucudan gelen akış: kimin neyi ne zaman yaptığı, süzgeçleriyle. Eskiler “Daha fazla
/// göster” düğmesiyle gelir.
/// A timeline whose records come from a server: who did what and when, with its filters. The older ones
/// come with the “Show more” button.
///
/// - `table`: uygulamanın Rust paketinde `moments` ile akış olarak kurulan tablo.
///   The table built as a timeline with `moments` in the app's Rust package.
/// - `today`: günlerin adı için bugün; verilmezse telefonun günüdür.
///   Today, for the names of the days; the day of the phone if not given.
/// - `filters`: yanlış verilirse süzgeçler görünmez; bir kaydın sayfasında yalnız o kaydın geçmişi için.
///   With false the filters are not seen; for the history of a single record on the page of that record.
/// - `onOpen`: basılan ilgili kaydın kısa adını alır.
///   Takes the short name of the pressed related record.
public struct TureviaHistory: View {
    @Environment(\.turevia) private var turevia
    private let table: TureviaTable
    private let today: Day?
    private let filters: Bool
    private let onOpen: ((String) -> Void)?

    public init(
        _ table: TureviaTable,
        today: Day? = nil,
        filters: Bool = true,
        onOpen: ((String) -> Void)? = nil
    ) {
        self.table = table
        self.today = today
        self.filters = filters
        self.onOpen = onOpen
    }

    public var body: some View {
        let state = table.state
        let days = table.core.days(today: today ?? thisDay())
        VStack(alignment: .leading, spacing: TureviaSize.gap * 2) {
            if filters { TureviaFilterBar(table, search: false) }
            if !days.isEmpty {
                let more = state.more && !state.failed
                TureviaStream(
                    days, busy: state.waiting, onOpen: onOpen,
                    onMore: more ? { table.change { $0.loadMore() } } : nil)
            }
            if state.failed, let fault = table.core.fault() {
                TureviaFault(fault, onRetry: { table.change { $0.retry() } })
            } else if days.isEmpty {
                nothing(state)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .onChange(of: turevia.language, initial: true) { _, now in
            table.change { $0.changeLanguage(language: now) }
        }
        .task(id: state.asked) { await table.load() }
    }

    @ViewBuilder
    private func nothing(_ state: TableState) -> some View {
        let words = turevia.words
        if state.waiting {
            TureviaSkeleton(rows: 5)
        } else if filters && state.narrowed {
            TureviaEmpty(words.noResults, icon: .clock) {
                TureviaButton(words.clear) { table.change { $0.clearFilters() } }
            }
        } else {
            TureviaEmpty(words.noRecords, icon: .clock)
        }
    }
}

/// Telefonun günü. Yılı her dilde miladi takvimle okunur.
/// The day of the phone. Its year is read in the Gregorian calendar in every language.
private func thisDay() -> Day {
    let parts = Calendar(identifier: .gregorian).dateComponents([.year, .month, .day], from: .now)
    return Day(year: Int32(parts.year ?? 1970), month: Int32(parts.month ?? 1), day: Int32(parts.day ?? 1))
}
