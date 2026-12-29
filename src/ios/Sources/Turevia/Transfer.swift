import SwiftUI

/// Seçenekleri iki liste arasında taşıyan çoklu seçim; seçilenlerin sırası da değişir. Dar ekranda
/// listeler alt alta durur.
/// Multiple choice that moves options between two lists; the order of the chosen ones changes too.
/// On a narrow screen the lists stand one below the other.
public struct TureviaTransfer: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.horizontalSizeClass) private var width
    @State private var free: [String] = []
    @State private var taken: [String] = []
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
        let wide = width == .regular
        let left = options.filter { !selection.contains($0.value) }
        let right = selection.compactMap { one in options.first { $0.value == one } }
        let sides = wide
            ? AnyLayout(HStackLayout(spacing: TureviaSize.gap))
            : AnyLayout(VStackLayout(spacing: TureviaSize.gap))
        let middle = wide
            ? AnyLayout(VStackLayout(spacing: TureviaSize.gap))
            : AnyLayout(HStackLayout(spacing: TureviaSize.gap))
        Headed(naming: naming) {
            sides {
                SideList(title: words.options, rows: left, marked: $free, shift: nil)
                middle {
                    TureviaIconButton(wide ? .chevronEnd : .arrowDown, label: words.add, kind: .secondary) {
                        selection = addChosen(chosen: selection, ids: free)
                        free = []
                    }
                    .disabled(free.isEmpty)
                    TureviaIconButton(wide ? .chevronStart : .arrowUp, label: words.remove, kind: .secondary) {
                        selection.removeAll(where: taken.contains)
                        taken = []
                    }
                    .disabled(taken.isEmpty)
                }
                SideList(title: words.chosen, rows: right, marked: $taken) { up in
                    selection = shiftChosen(chosen: selection, marked: taken, up: up)
                }
            }
            .accessibilityElement(children: .contain)
            .told(naming)
            .reached()
        }
    }
}

private struct SideList: View {
    @Environment(\.turevia) private var turevia
    @State private var query = ""
    let title: String
    let rows: [(value: String, name: String)]
    @Binding var marked: [String]
    let shift: ((_ up: Bool) -> Void)?

    var body: some View {
        let words = turevia.words
        let colors = turevia.colors
        let shown = searched(rows, query)
        let ids = shown.map(\.value)
        let count = ids.filter(marked.contains).count
        let full = count > 0 && count == ids.count
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: TureviaSize.gap) {
                Button {
                    let others = marked.filter { !ids.contains($0) }
                    marked = full ? others : others + ids
                } label: {
                    MarkBox(shape: .square, state: full ? .on : count > 0 ? .part : .off)
                        .frame(width: TureviaSize.touch, height: TureviaSize.touch)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .disabled(ids.isEmpty)
                .accessibilityLabel("\(title): \(words.selectAll)")
                .accessibilityAddTraits(full ? .isSelected : [])
                Text(title).font(turevia.font(strong: true)).frame(maxWidth: .infinity, alignment: .leading)
                Text(count == 0 ? "\(ids.count)" : "\(count) / \(ids.count)")
                    .font(turevia.font(TureviaSize.smallText))
                    .foregroundStyle(colors.muted)
                if let shift {
                    Group {
                        TureviaIconButton(.chevronUp, label: words.moveUp) { shift(true) }
                        TureviaIconButton(.chevronDown, label: words.moveDown) { shift(false) }
                    }
                    .disabled(marked.isEmpty)
                }
            }
            EntryBox(
                naming: TureviaNaming("\(title): \(words.search)"),
                entry: Entry($query),
                look: EntryLook(plain: true),
                onSubmit: nil
            ) {
                TureviaSymbol(.search).foregroundStyle(colors.muted)
            } trailing: {
                EmptyView()
            }
            // Arama kutusu formun alanı değildir.
            // The search box is not a field of the form.
            .environment(\.reach, nil)
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    ForEach(shown, id: \.value) { row in
                        let on = marked.contains(row.value)
                        Tick(row.name, on: on) {
                            if on { marked.removeAll { $0 == row.value } } else { marked.append(row.value) }
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                    }
                    if shown.isEmpty {
                        Text(words.noResults).foregroundStyle(colors.muted).padding(TureviaSize.gap)
                    }
                }
            }
            .frame(height: 216)
        }
        .padding(TureviaSize.gap)
        .overlay(RoundedRectangle(cornerRadius: TureviaSize.controlRadius).strokeBorder(colors.line))
    }
}
