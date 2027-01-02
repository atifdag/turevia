import SwiftUI

/// Ekrandaki tablo. Kayıtları ve kuralları Rust'taki `core` taşır; `change` ile yapılan değişikliği
/// ekran görür.
/// The table on the screen. Its records and rules are in `core`, in Rust; the screen sees a change
/// made with `change`.
@Observable
public final class TureviaTable {
    @ObservationIgnored private let make: (Language) -> PhoneTable
    /// Rust'taki tablo; ilk kullanılınca kurulur.
    /// The table in Rust; it is built when it is first used.
    @ObservationIgnored public private(set) lazy var core: PhoneTable = {
        let core = make(phoneLanguage())
        if let kept = name.flatMap(store.read) { core.setLayout(text: kept) }
        return core
    }()
    @ObservationIgnored private let name: String?
    @ObservationIgnored private let store: TureviaStore
    private var version = 0

    /// `make`, uygulamanın Rust paketindeki, tabloyu kuran işlevdir.
    /// `make` is the function in the app's Rust package that builds the table.
    ///
    /// `name` verilirse kullanıcının seçtiği sütunlar ve sayfa boyu `store` içinde bu adla saklanır
    /// ve sonraki açılışta gelir. Ad, uygulamada tek olmalıdır.
    /// If `name` is given, the columns and the page size the user chose are kept in `store` under
    /// this name and come back at the next start. The name must be unique in the app.
    public init(
        name: String? = nil, store: TureviaStore = TureviaPhoneStore(),
        _ make: @escaping (Language) -> PhoneTable
    ) {
        self.name = name
        self.store = store
        self.make = make
    }

    /// Tablonun ekranda görünen hâli.
    /// The table as it is seen on the screen.
    public var state: TableState {
        _ = version
        return core.state()
    }

    /// Tabloyu veya kayıtlarını değiştirir ve ekranı yeniler.
    /// Changes the table or its records and refreshes the screen.
    @discardableResult
    public func change<T>(_ act: (PhoneTable) -> T) -> T {
        let before = core.layout()
        defer {
            version += 1
            let now = core.layout()
            if let name, now != before { store.write(name, now) }
        }
        return act(core)
    }

    /// Sunucudaki kayıtları yeniden ister; kayıt eklenince, değişince veya silinince çağrılır.
    /// Asks the server for the records again; called when a record is added, changed or deleted.
    public func reload() { change { $0.reload() } }

    /// Bekleyen soruyu arka planda sunucuya gönderir ve yanıtı ekrana getirir.
    /// Sends the waiting query to the server in the background and brings the answer to the screen.
    @MainActor
    func load() async {
        guard core.state().waiting else { return }
        let core = core
        await inBackground { core.load() }
        version += 1
    }
}

/// Bekleten işi kendi kuyruğunda yapar; ortak iş parçacıkları meşgul kalmaz.
/// Does work that waits in its own queue; the shared threads do not stay busy.
func inBackground<T: Sendable>(_ work: @escaping @Sendable () -> T) async -> T {
    await withCheckedContinuation { done in
        DispatchQueue.global(qos: .userInitiated).async { done.resume(returning: work()) }
    }
}

/// Kaydın üstünde yapılan bir iş; `action` kaydın kısa adını alır.
/// Something done on a record; `action` takes the short name of the record.
public struct TureviaRowAction {
    let label: String
    let icon: TureviaIcon
    let danger: Bool
    let action: (String) -> Void

    public init(_ label: String, icon: TureviaIcon, danger: Bool = false, action: @escaping (String) -> Void) {
        self.label = label
        self.icon = icon
        self.danger = danger
        self.action = action
    }
}

/// Kayıtların listesi: ilk sütun kaydın başlığıdır, öteki sütunlar adlarıyla altında durur.
/// The list of the records: the first column is the title of the record and the other columns stand
/// below it with their names.
///
/// - `label`: ekran okuyucuda okunan adı.
///   Its name read by the screen reader.
/// - `actions`: kayıt başına işler; ikiden çoksa tek düğmenin menüsünde durur.
///   The work done on each record; if there are more than two they are in the menu of one button.
/// - `pickable`: kayıtlar seçilebilir mi?
///   Can the records be chosen?
/// - `busy`: kayıtlar yüklenirken doğru verilir; kayıtlarını sunucudan kendisi isteyen tabloda
///   gerekmez.
///   Given as true while the records are loading; not needed for a table that asks the server itself.
/// - `empty`: hiç kayıt yokken yazan yazı.
///   The text written when there are no records at all.
/// - `onOpen`: başlığa basılınca kaydın kısa adını alır.
///   Takes the short name of the record when its title is pressed.
/// - `draw`: verilen değeri başka parçayla çizmek isteyen uygulama onu döndürür; `nil` ise yazısı
///   görünür.
///   An app that wants to draw the given value with another part returns it; with `nil` its text is
///   seen.
/// - `tools`: listenin üstündeki düğmeler.
///   The buttons above the list.
public struct TureviaTableView<Tools: View>: View {
    @Environment(\.turevia) private var turevia
    private let label: String
    private let table: TureviaTable
    private let actions: [TureviaRowAction]
    private let pickable: Bool
    private let busy: Bool
    private let empty: String?
    private let onOpen: ((String) -> Void)?
    private let draw: (TableValue) -> AnyView?
    private let tools: Tools
    @Namespace private var place

    public init(
        _ label: String,
        table: TureviaTable,
        actions: [TureviaRowAction] = [],
        pickable: Bool = false,
        busy: Bool = false,
        empty: String? = nil,
        onOpen: ((String) -> Void)? = nil,
        draw: @escaping (TableValue) -> AnyView? = { _ in nil },
        @ViewBuilder tools: () -> Tools = { EmptyView() }
    ) {
        self.label = label
        self.table = table
        self.actions = actions
        self.pickable = pickable
        self.busy = busy
        self.empty = empty
        self.onOpen = onOpen
        self.draw = draw
        self.tools = tools()
    }

    public var body: some View {
        let state = table.state
        let loading = busy || state.waiting
        let shape = RoundedRectangle(cornerRadius: TureviaSize.panelRadius)
        VStack(alignment: .leading, spacing: 0) {
            TopBar(table: table, state: state, pickable: pickable) { tools }.id(place)
            if loading {
                ProgressView().progressViewStyle(.linear).tint(turevia.colors.accent)
                    .accessibilityLabel(turevia.words.loading)
            }
            ForEach(state.records, id: \.id) { record in
                TureviaSeparator()
                Record(record: record, table: table, actions: actions, pickable: pickable, onOpen: onOpen, draw: draw)
            }
            if state.failed, let fault = table.core.fault() {
                TureviaFault(fault, onRetry: { table.change { $0.retry() } }).padding(TureviaSize.gap * 2)
            } else if state.records.isEmpty {
                nothing(state, loading).padding(TureviaSize.gap * 2)
            }
            TureviaSeparator()
            Pages(table: table, state: state, busy: loading, top: place)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(turevia.colors.surface, in: shape)
        .overlay(shape.strokeBorder(turevia.colors.line))
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
        .onChange(of: turevia.language, initial: true) { _, now in
            table.change { $0.changeLanguage(language: now) }
        }
        .task(id: state.asked) { await table.load() }
    }

    @ViewBuilder
    private func nothing(_ state: TableState, _ loading: Bool) -> some View {
        let words = turevia.words
        if loading {
            TureviaSkeleton(rows: 5)
        } else if state.narrowed {
            TureviaEmpty(words.noResults, icon: .search) {
                TureviaButton(words.clear) { table.change { $0.clearFilters() } }
            }
        } else {
            TureviaEmpty(empty ?? words.noRecords, icon: .search)
        }
    }
}

/// Sayfayı seçme, seçim sayısı, sıralama ve sütun pencereleri, uygulamanın düğmeleri.
/// Choosing the page, the number of chosen records, the sorting and column windows and the buttons
/// of the app.
private struct TopBar<Tools: View>: View {
    @Environment(\.turevia) private var turevia
    @State private var sorting = false
    @State private var choosing = false
    let table: TureviaTable
    let state: TableState
    let pickable: Bool
    @ViewBuilder let tools: Tools

    var body: some View {
        let words = turevia.words
        HStack(spacing: 0) {
            if pickable {
                PickMark(label: words.selectAll, state: state.pagePicked.map { $0 ? MarkState.on : .off } ?? .part) {
                    table.change { $0.pickPage() }
                }
                .disabled(state.records.isEmpty)
            }
            if state.picked > 0 {
                let count = ["count": TextValue.number(number: Int64(state.picked))]
                Text(fillText(text: words.picked, language: turevia.language, values: count))
                    .font(turevia.font(strong: true))
                TureviaIconButton(.close, label: words.clear) { table.change { $0.clearPicked() } }
            }
            Spacer(minLength: 0)
            if state.columns.contains(where: \.sortable) {
                TureviaIconButton(.sort, label: words.sort) { sorting = true }
            }
            if state.columns.count > 1 {
                TureviaIconButton(.columns, label: words.columns) { choosing = true }
            }
            tools
        }
        .padding(.horizontal, TureviaSize.gap)
        .sheet(isPresented: $sorting) { SortSheet(table: table) }
        .sheet(isPresented: $choosing) { ColumnSheet(table: table) }
    }
}

/// Yazısı yalnız ekran okuyucuda okunan onay kutusu.
/// A checkbox whose text is read only by the screen reader.
private struct PickMark: View {
    let label: String
    let state: MarkState
    let act: () -> Void

    var body: some View {
        Button(action: act) {
            MarkBox(shape: .square, state: state)
                .frame(width: TureviaSize.touch, height: TureviaSize.touch)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(label)
        .accessibilityAddTraits(state == .on ? .isSelected : [])
    }
}

private struct Record: View {
    @Environment(\.turevia) private var turevia
    let record: TableRecord
    let table: TureviaTable
    let actions: [TureviaRowAction]
    let pickable: Bool
    let onOpen: ((String) -> Void)?
    let draw: (TableValue) -> AnyView?

    var body: some View {
        let colors = turevia.colors
        VStack(alignment: .leading, spacing: TureviaSize.gap / 2) {
            HStack(spacing: 0) {
                if pickable {
                    PickMark(label: record.title, state: record.picked ? .on : .off) {
                        table.change { $0.pick(record: record.id) }
                    }
                }
                title.padding(.horizontal, TureviaSize.gap)
                work
            }
            ForEach(record.values, id: \.column) { value in
                HStack(spacing: TureviaSize.gap * 2) {
                    Text(value.heading).foregroundStyle(colors.muted)
                    Spacer(minLength: 0)
                    if let own = draw(value) { own } else { Text(value.text).multilineTextAlignment(.trailing) }
                }
                .frame(minHeight: 28)
                .padding(.horizontal, TureviaSize.gap)
                .accessibilityElement(children: .combine)
            }
        }
        .padding(.horizontal, TureviaSize.gap)
        .padding(.bottom, TureviaSize.gap)
        .overlay(alignment: .leading) {
            if record.picked { Rectangle().fill(colors.accent).frame(width: 3) }
        }
    }

    @ViewBuilder
    private var title: some View {
        let text = Text(record.title)
            .font(turevia.font(strong: true))
            .multilineTextAlignment(.leading)
            .frame(maxWidth: .infinity, minHeight: TureviaSize.touch, alignment: .leading)
            .contentShape(Rectangle())
        if let onOpen {
            Button { onOpen(record.id) } label: { text.foregroundStyle(turevia.colors.accent) }.buttonStyle(.plain)
        } else {
            text
        }
    }

    @ViewBuilder
    private var work: some View {
        if actions.count <= 2 {
            ForEach(actions, id: \.label) { one in
                TureviaIconButton(one.icon, label: "\(one.label): \(record.title)") { one.action(record.id) }
            }
        } else {
            let name = ["name": TextValue.text(text: record.title)]
            Menu {
                ForEach(actions, id: \.label) { one in
                    Button(role: one.danger ? .destructive : nil) { one.action(record.id) } label: {
                        Label { Text(one.label) } icon: { TureviaSymbol(one.icon) }
                    }
                }
            } label: {
                TureviaSymbol(.more)
                    .foregroundStyle(turevia.colors.text)
                    .frame(width: TureviaSize.touch, height: TureviaSize.touch)
                    .contentShape(Rectangle())
            }
            .accessibilityLabel(
                fillText(text: turevia.words.optionsOf, language: turevia.language, values: name))
        }
    }
}

/// Başlığı, kapatma düğmesi ve kayan satırları olan pencere.
/// A window with a title, a close button and rows that scroll.
struct ListSheet<Rows: View>: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.dismiss) private var dismiss
    let title: String
    @ViewBuilder let rows: Rows

    var body: some View {
        NavigationStack {
            List { rows.listRowBackground(turevia.colors.surface) }
                .listStyle(.plain)
                .scrollContentBackground(.hidden)
                .background(turevia.colors.surface)
                .sheetTitle(title) { dismiss() }
        }
        .presentationDetents([.medium, .large])
    }
}

/// Birden çok sütuna göre sıralama; her basışta artan, azalan ve sırasız arasında geçer.
/// Sorting by more than one column; each press moves between ascending, descending and unsorted.
private struct SortSheet: View {
    @Environment(\.turevia) private var turevia
    let table: TureviaTable

    var body: some View {
        let words = turevia.words
        ListSheet(title: words.sort) {
            ForEach(table.state.columns.filter(\.sortable), id: \.id) { column in
                Button { table.change { $0.sort(column: column.id) } } label: {
                    HStack {
                        Text(column.heading).foregroundStyle(turevia.colors.text)
                        Spacer()
                        if let up = column.up {
                            Group {
                                if let rank = column.rank { Text("\(rank)") }
                                TureviaSymbol(up ? .arrowUp : .arrowDown)
                            }
                            .foregroundStyle(turevia.colors.accent)
                        }
                    }
                    .contentShape(Rectangle())
                }
                .accessibilityLabel(column.heading)
                .accessibilityValue(column.up.map { $0 ? words.ascending : words.descending } ?? "")
                .accessibilityAddTraits(column.up == nil ? [] : .isSelected)
            }
        }
    }
}

/// Sütunları gizleme ve sıralarını değiştirme.
/// Hiding the columns and changing their order.
private struct ColumnSheet: View {
    @Environment(\.turevia) private var turevia
    let table: TureviaTable

    var body: some View {
        let words = turevia.words
        let columns = table.state.columns
        ListSheet(title: words.columns) {
            let first = ["name": TextValue.text(text: columns[0].heading)]
            Text(fillText(text: words.alwaysShown, language: turevia.language, values: first))
                .foregroundStyle(turevia.colors.muted)
            ForEach(Array(columns.enumerated()).dropFirst(), id: \.element.id) { at, column in
                HStack(spacing: 0) {
                    Tick(column.heading, on: column.visible, wide: true) {
                        table.change { $0.showColumn(column: column.id, visible: !column.visible) }
                    }
                    TureviaIconButton(.chevronUp, label: "\(column.heading): \(words.moveUp)") {
                        table.change { $0.moveColumn(column: column.id, by: -1) }
                    }
                    .disabled(at == 1)
                    TureviaIconButton(.chevronDown, label: "\(column.heading): \(words.moveDown)") {
                        table.change { $0.moveColumn(column: column.id, by: 1) }
                    }
                    .disabled(at == columns.count - 1)
                }
            }
        }
    }
}

/// Sayfanın yeri, sayfa düğmeleri ve sayfadaki kayıt sayısı.
/// The place of the page, the page buttons and the number of records on a page.
private struct Pages: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.scrolling) private var scrolling
    let table: TureviaTable
    let state: TableState
    let busy: Bool
    let top: Namespace.ID

    var body: some View {
        let words = turevia.words
        TureviaWrap {
            Text(state.place)
                .foregroundStyle(turevia.colors.muted)
                .environment(\.layoutDirection, .leftToRight)
            if state.grows {
                if state.more {
                    TureviaButton(words.showMore, busy: busy) { table.change { $0.loadMore() } }
                }
            } else {
                HStack(spacing: 0) {
                    button(.first, words.firstPage, 0)
                    button(.chevronStart, words.previousPage, state.page - 1)
                    button(.chevronEnd, words.nextPage, state.page + 1)
                    button(.last, words.lastPage, state.lastKnown ? state.pages - 1 : state.page)
                }
            }
            if state.sizes.count > 1 && !state.grows {
                let size = Binding(get: { state.size }, set: { size in table.change { $0.setSize(size: size) } })
                Menu {
                    Picker(words.rowsPerPage, selection: size) {
                        ForEach(state.sizes, id: \.self) { Text("\($0)").tag($0) }
                    }
                } label: {
                    Text("\(words.rowsPerPage): \(state.size)")
                        .font(turevia.font(strong: true))
                        .foregroundStyle(turevia.colors.text)
                        .frame(minHeight: TureviaSize.touch)
                }
            }
        }
        .padding(.horizontal, TureviaSize.gap * 2)
    }

    private func button(_ icon: TureviaIcon, _ label: String, _ page: Int32) -> some View {
        TureviaIconButton(icon, label: label) {
            table.change { $0.openPage(page: page) }
            // Yeni sayfa baştan okunur.
            // The new page is read from its start.
            scrolling?.scrollTo(top, anchor: .top)
        }
        .disabled(busy || page == state.page || page < 0 || page >= state.pages)
    }
}
