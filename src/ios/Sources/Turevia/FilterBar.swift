import SwiftUI

/// Tablonun üstündeki arama kutusu ve filtreler. Yazılan ve işaretlenen listeyi hemen süzer.
/// The search box and the filters above a table. What is typed and ticked narrows the list at once.
///
/// - `search`: yazıyla aranamayan listede yanlış verilir ve arama kutusu görünmez.
///   Given as false for a list that cannot be searched by text, and the search box is not seen.
public struct TureviaFilterBar: View {
    @Environment(\.turevia) private var turevia
    @State private var editing: Editing?
    private let table: TureviaTable
    private let searched: Bool

    /// Değerleri seçilen filtrenin sütunu.
    /// The column of the filter whose values are chosen.
    private struct Editing: Identifiable { let id: String }

    public init(_ table: TureviaTable, search: Bool = true) {
        self.table = table
        searched = search
    }

    public var body: some View {
        let words = turevia.words
        let state = table.state
        let search = Binding(get: { table.state.search }, set: { text in table.change { $0.search(text: text) } })
        TureviaCard {
            if searched { TureviaTextBox(TureviaNaming(words.search), text: search) }
            TureviaWrap {
                ForEach(state.filters, id: \.id) { filter in
                    FilterTag(filter: filter, table: table) { editing = Editing(id: filter.id) }
                }
                if !state.moreFilters.isEmpty { more(state.moreFilters) }
                if state.narrowed || !state.filters.isEmpty {
                    TureviaButton(words.clear, kind: .quiet) { table.change { $0.clearFilters() } }
                }
            }
        }
        .sheet(item: $editing) { FilterSheet(id: $0.id, table: table) }
    }

    /// Eklenebilecek filtreler; yeni seçilenin penceresi açık gelir.
    /// The filters that can be added; the window of the one just chosen comes open.
    private func more(_ filters: [TableOption]) -> some View {
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius)
        return Menu {
            ForEach(filters, id: \.id) { one in
                Button(one.label) {
                    table.change { $0.addFilter(column: one.id) }
                    editing = Editing(id: one.id)
                }
            }
        } label: {
            HStack(spacing: TureviaSize.gap) {
                TureviaSymbol(.filter)
                Text(turevia.words.addFilter).font(turevia.font(strong: true))
            }
            .foregroundStyle(turevia.colors.text)
            .padding(.horizontal, TureviaSize.gap * 2)
            .frame(minHeight: TureviaSize.touch)
            .overlay(shape.strokeBorder(turevia.colors.control))
            .contentShape(shape)
        }
    }
}

/// “Şehir: Konya” gibi bir etiket; basınca değerleri açılır, çarpısı filtreyi kaldırır.
/// A tag such as “City: Konya”; pressing it opens the values and its cross removes the filter.
private struct FilterTag: View {
    @Environment(\.turevia) private var turevia
    let filter: TableFilter
    let table: TureviaTable
    let open: () -> Void

    var body: some View {
        HStack(spacing: 0) {
            TureviaButton(filter.label, kind: .quiet, action: open)
            TureviaIconButton(.close, label: "\(turevia.words.remove): \(filter.heading)") {
                table.change { $0.removeFilter(column: filter.id) }
            }
        }
        .background(turevia.colors.selected, in: RoundedRectangle(cornerRadius: TureviaSize.controlRadius))
    }
}

private struct FilterSheet: View {
    @State private var form: TureviaForm
    let id: String
    let table: TureviaTable

    init(id: String, table: TureviaTable) {
        self.id = id
        self.table = table
        _form = State(initialValue: TureviaForm { _ in table.core.limits(column: id) })
    }

    var body: some View {
        if let filter = table.state.filters.first(where: { $0.id == id }) {
            if filter.first.isEmpty { options(filter) } else { limits(filter) }
        }
    }

    private func options(_ filter: TableFilter) -> some View {
        ListSheet(title: filter.heading) {
            ForEach(filter.options, id: \.id) { option in
                Tick(option.label, on: filter.chosen.contains(option.id), wide: true) {
                    table.change { $0.toggleChoice(column: id, choice: option.id) }
                }
            }
        }
    }

    private func limits(_ filter: TableFilter) -> some View {
        LimitSheet(filter: filter, form: form)
            .onChange(of: form.read { $0.values() }) {
                table.change { $0.setLimits(column: id, form: form.core) }
            }
    }
}

private struct LimitSheet: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.dismiss) private var dismiss
    let filter: TableFilter
    let form: TureviaForm

    var body: some View {
        NavigationStack {
            TureviaScroll(filter.heading) {
                // Kaydedilecek bir şey yoktur; yazılan listeyi hemen süzer.
                // There is nothing to save; what is typed narrows the list at once.
                TureviaFormView(form, onSave: {
                    form.finish(true)
                    dismiss()
                }) {
                    TureviaField("first", label: filter.first)
                    TureviaField("last", label: filter.last)
                    TureviaSubmit(turevia.words.ok)
                }
                .padding(TureviaSize.gap * 2)
            }
            .background(turevia.colors.surface)
            .sheetTitle(filter.heading) { dismiss() }
        }
        .presentationDetents([.medium, .large])
    }
}
