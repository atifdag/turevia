import SwiftUI

/// Açılan listeden tek seçim.
/// Single choice from a list that opens.
///
/// - `emptyRow`: listenin başında seçimi kaldıran boş satır bulunsun mu? Verilmezse yalnız zorunlu
///   olmayan kutuda bulunur.
///   Should the list start with an empty row that removes the choice? If not given, only a box that
///   is not required has it.
/// - `emptyText`: seçim yokken görünen metin ve boş satırın yazısı. Verilmezse “Seçin” yazar.
///   The text shown while nothing is chosen, also written on the empty row. “Choose” if not given.
public struct TureviaSelect: View {
    @Environment(\.turevia) private var turevia
    private let naming: TureviaNaming
    private let options: [(value: String, name: String)]
    private let emptyRow: Bool?
    private let emptyText: String?
    @Binding private var selection: String?

    public init(
        _ naming: TureviaNaming,
        options: [(value: String, name: String)],
        selection: Binding<String?>,
        emptyRow: Bool? = nil,
        emptyText: String? = nil
    ) {
        self.naming = naming
        self.options = options
        self.emptyRow = emptyRow
        self.emptyText = emptyText
        _selection = selection
    }

    public var body: some View {
        let empty = emptyText ?? turevia.words.choose
        let now = options.first { $0.value == selection }?.name ?? ""
        Noted(naming: naming) {
            Menu {
                Picker(naming.label, selection: $selection) {
                    if emptyRow ?? !naming.required { Text(empty).tag(String?.none) }
                    ForEach(options, id: \.value) { Text($0.name).tag(Optional($0.value)) }
                }
            } label: {
                PickFace(naming: naming, text: now, icon: .chevronDown, emptyText: emptyText ?? "")
            }
            .buttonStyle(.plain)
            .told(naming)
            .accessibilityValue(now.isEmpty ? empty : now)
            .reached()
        }
    }
}

/// Aranan listeden tek seçim; seçenek çoksa kullanılır.
/// Single choice from a list that is searched; used when there are many options.
public struct TureviaSearchSelect: View {
    @State private var open = false
    private let naming: TureviaNaming
    private let options: [(value: String, name: String)]
    @Binding private var selection: String?

    public init(
        _ naming: TureviaNaming,
        options: [(value: String, name: String)],
        selection: Binding<String?>
    ) {
        self.naming = naming
        self.options = options
        _selection = selection
    }

    public var body: some View {
        let now = options.first { $0.value == selection }?.name ?? ""
        Noted(naming: naming) {
            PickBox(naming: naming, text: now, icon: .search) { open = true }
        }
        .sheet(isPresented: $open) {
            SearchSheet(title: naming.label, options: options) { option in
                let chosen = option.value == selection
                Button {
                    // Seçili satıra yeniden basmak zorunlu olmayan seçimi kaldırır.
                    // Pressing the chosen row again removes a choice that is not required.
                    selection = chosen && !naming.required ? nil : option.value
                    open = false
                } label: {
                    ChosenRow(name: option.name, chosen: chosen)
                }
                .accessibilityAddTraits(chosen ? .isSelected : [])
            } below: { _ in
                EmptyView()
            }
        }
    }
}

/// Aranan listeden çoklu seçim. Seçilenler kutunun altında durur ve oradan kaldırılır.
/// Multiple choice from a list that is searched. The chosen ones stand below the box and are removed
/// from there.
public struct TureviaSearchChecks: View {
    @Environment(\.turevia) private var turevia
    @State private var open = false
    private let naming: TureviaNaming
    private let options: [(value: String, name: String)]
    @Binding private var selection: [String]

    public init(
        _ naming: TureviaNaming,
        options: [(value: String, name: String)],
        selection: Binding<[String]>
    ) {
        self.naming = naming
        self.options = options
        _selection = selection
    }

    public var body: some View {
        let words = turevia.words
        let named = selection.compactMap { one in options.first { $0.value == one } }
        VStack(alignment: .leading, spacing: 0) {
            Noted(naming: naming) {
                let text = named.map(\.name).joined(separator: ", ")
                PickBox(naming: naming, text: text, icon: .search) { open = true }
            }
            if !named.isEmpty {
                TureviaWrap {
                    ForEach(named, id: \.value) { option in
                        Button { selection.removeAll { $0 == option.value } } label: { Chip(name: option.name) }
                            .buttonStyle(.plain)
                            .accessibilityLabel("\(words.remove): \(option.name)")
                    }
                    TureviaButton(words.clear, kind: .quiet) { selection = [] }
                }
            }
        }
        .sheet(isPresented: $open) {
            SearchSheet(title: naming.label, options: options) { option in
                let on = selection.contains(option.value)
                Tick(option.name, on: on, wide: true) {
                    if on { selection.removeAll { $0 == option.value } } else { selection.append(option.value) }
                }
            } below: { shown in
                HStack {
                    TureviaButton(words.selectAll) {
                        let fresh = shown.filter { !selection.contains($0) }
                        selection = addChosen(chosen: selection, ids: fresh)
                    }
                    Spacer()
                    TureviaButton(words.ok, kind: .primary) { open = false }
                }
                .padding(TureviaSize.gap * 2)
                .background(turevia.colors.background)
            }
        }
    }
}

private struct ChosenRow: View {
    @Environment(\.turevia) private var turevia
    let name: String
    let chosen: Bool

    var body: some View {
        HStack {
            Text(name).foregroundStyle(turevia.colors.text)
            Spacer()
            if chosen { TureviaSymbol(.check).foregroundStyle(turevia.colors.accent) }
        }
        .frame(minHeight: TureviaSize.touch - TureviaSize.gap * 2)
        .contentShape(Rectangle())
    }
}

/// Seçilen seçenek; basınca kaldırılır.
/// A chosen option; it is removed when pressed.
private struct Chip: View {
    @Environment(\.turevia) private var turevia
    let name: String

    var body: some View {
        HStack(spacing: TureviaSize.gap / 2) {
            Text(name)
            TureviaSymbol(.close)
        }
        .foregroundStyle(turevia.colors.text)
        .padding(.horizontal, TureviaSize.gap * 1.5)
        .padding(.vertical, TureviaSize.gap / 2)
        .background(turevia.colors.selected, in: Capsule())
        .frame(minHeight: TureviaSize.touch)
        .contentShape(Rectangle())
    }
}

/// Yazınca daralan seçenekler. `below`, görünen seçenekleri alan alt düğmelerdir.
/// Options that narrow while typing. `below` are the buttons at the bottom that take the options
/// shown.
private struct SearchSheet<Row: View, Below: View>: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.dismiss) private var dismiss
    @State private var query = ""
    let title: String
    let options: [(value: String, name: String)]
    @ViewBuilder let row: ((value: String, name: String)) -> Row
    @ViewBuilder let below: ([String]) -> Below

    var body: some View {
        let words = turevia.words
        let shown = searched(options, query)
        NavigationStack {
            List {
                ForEach(shown, id: \.value) { row($0) }
                    .listRowBackground(turevia.colors.surface)
                if shown.isEmpty {
                    Text(words.noResults)
                        .foregroundStyle(turevia.colors.muted)
                        .listRowBackground(turevia.colors.surface)
                }
            }
            .listStyle(.plain)
            .scrollContentBackground(.hidden)
            .background(turevia.colors.surface)
            .searchable(
                text: $query,
                placement: .navigationBarDrawer(displayMode: .always),
                prompt: Text(words.search)
            )
            .autocorrectionDisabled()
            .safeAreaInset(edge: .bottom, spacing: 0) { below(shown.map(\.value)) }
            .sheetTitle(title) { dismiss() }
        }
    }
}

/// Açılan pencerenin başlığı ve kapatma düğmesi.
/// The title and the close button of a window that opens.
private struct SheetTitle: ViewModifier {
    @Environment(\.turevia) private var turevia
    let title: String
    let close: () -> Void

    func body(content: Content) -> some View {
        content
            .navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    TureviaIconButton(.close, label: turevia.words.close, action: close)
                }
            }
    }
}

extension View {
    func sheetTitle(_ title: String, close: @escaping () -> Void) -> some View {
        modifier(SheetTitle(title: title, close: close))
    }
}

func searched(_ options: [(value: String, name: String)], _ query: String) -> [(value: String, name: String)] {
    if query.allSatisfy(\.isWhitespace) { return options }
    return searchOptions(query: query, labels: options.map(\.name)).map { options[Int($0)] }
}
