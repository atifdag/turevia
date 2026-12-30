import SwiftUI

/// Ekrandaki hesap tablosu. Kayıtları ve kuralları Rust'taki `core` taşır; `change` ile yapılan
/// değişikliği ekran görür.
/// The sheet on the screen. Its records and rules are in `core`, in Rust; the screen sees a change
/// made with `change`.
@Observable
public final class TureviaSheet {
    @ObservationIgnored private let make: (Language) -> PhoneSheet
    /// Rust'taki tablo; ilk kullanılınca kurulur.
    /// The sheet in Rust; it is built when it is first used.
    @ObservationIgnored public private(set) lazy var core: PhoneSheet = make(phoneLanguage())
    private var version = 0

    /// `make`, uygulamanın Rust paketindeki, tabloyu kuran işlevdir.
    /// `make` is the function in the app's Rust package that builds the sheet.
    public init(_ make: @escaping (Language) -> PhoneSheet) {
        self.make = make
    }

    /// Tablonun ekranda görünen hâli.
    /// The sheet as it is seen on the screen.
    public var state: SheetState {
        _ = version
        return core.state()
    }

    /// Tabloyu değiştirir ve ekranı yeniler.
    /// Changes the sheet and refreshes the screen.
    @discardableResult
    public func change<T>(_ act: (PhoneSheet) -> T) -> T {
        defer { version += 1 }
        return act(core)
    }
}

/// Düzenlenen hesap tablosu. Değere basınca altta tek hücrenin kutusu açılır; değişen ve hatalı
/// hücre listede belli olur.
/// The sheet that is edited. Pressing a value opens the box of that one cell below; a cell that is
/// changed or has an error can be told apart in the list.
///
/// - `label`: ekran okuyucuda okunan adı.
///   Its name read by the screen reader.
/// - `busy`: kayıt sürerken doğru verilir; tablo değişmez.
///   Given as true while saving; the sheet does not change.
/// - `onSave`: kaydedilecek değişiklik varsa ve bütün hücreler doğruysa çalışır.
///   Runs if there are changes to save and all the cells are right.
/// - `tools`: tablonun üstündeki düğmeler.
///   The buttons above the sheet.
public struct TureviaSheetView<Tools: View>: View {
    @Environment(\.turevia) private var turevia
    @State private var open: OpenCell?
    private let label: String
    private let sheet: TureviaSheet
    private let busy: Bool
    private let onSave: () -> Void
    private let tools: Tools

    public init(
        _ label: String,
        sheet: TureviaSheet,
        busy: Bool = false,
        onSave: @escaping () -> Void,
        @ViewBuilder tools: () -> Tools = { EmptyView() }
    ) {
        self.label = label
        self.sheet = sheet
        self.busy = busy
        self.onSave = onSave
        self.tools = tools()
    }

    public var body: some View {
        let words = turevia.words
        let state = sheet.state
        let shape = RoundedRectangle(cornerRadius: TureviaSize.panelRadius)
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 0) {
                Spacer(minLength: 0)
                if let fresh = state.fresh {
                    TureviaButton(words.newRecord, kind: .quiet, icon: .add) { open = OpenCell(spot: fresh) }
                        .disabled(busy)
                }
                tools
            }
            .padding(.horizontal, TureviaSize.gap)
            ForEach(state.records, id: \.row) { record in
                TureviaSeparator()
                SheetLine(record: record, sheet: sheet) { column in
                    open = OpenCell(spot: SheetSpot(row: record.row, column: column))
                }
                .disabled(busy)
            }
            if state.records.isEmpty {
                TureviaEmpty(words.noRecords, icon: .file).padding(TureviaSize.gap * 2)
            }
            TureviaSeparator()
            bottom(state)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(turevia.colors.surface, in: shape)
        .overlay(shape.strokeBorder(turevia.colors.line))
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
        .onChange(of: turevia.language, initial: true) { _, now in
            sheet.change { $0.changeLanguage(language: now) }
        }
        .sheet(item: $open) { CellSheet(sheet: sheet, spot: $0.spot) }
    }

    private func bottom(_ state: SheetState) -> some View {
        let words = turevia.words
        let changed = state.changed > 0
        return TureviaWrap {
            if changed {
                let count = ["count": TextValue.number(number: Int64(state.changed))]
                Text(fillText(text: words.changedRows, language: turevia.language, values: count))
                    .foregroundStyle(turevia.colors.muted)
            }
            TureviaIconButton(.undo, label: words.undo) { sheet.change { $0.undo() } }
                .disabled(!state.canUndo || busy)
            TureviaButton(words.dropChanges, kind: .quiet) { sheet.change { $0.discard() } }
                .disabled(!changed || busy)
            TureviaButton(words.save, kind: .primary, icon: .save, busy: busy) {
                switch sheet.core.pressSave() {
                case .wrong(let spot): open = OpenCell(spot: spot)
                case .ready: onSave()
                case .nothing: break
                }
            }
            .disabled(!changed)
        }
        .padding(TureviaSize.gap)
    }
}

private struct OpenCell: Identifiable {
    let spot: SheetSpot
    var id: String { "\(spot.row) \(spot.column)" }
}

private struct SheetLine: View {
    @Environment(\.turevia) private var turevia
    let record: SheetRecord
    let sheet: TureviaSheet
    let open: (Int32) -> Void

    var body: some View {
        let words = turevia.words
        let title = record.cells[0]
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 0) {
                CellButton(cell: title, removed: record.removed, isTitle: true) { open(title.column) }
                TureviaIconButton(
                    record.removed ? .undo : .delete,
                    label: "\(record.removed ? words.keepRow : words.removeRow): \(title.text)"
                ) { sheet.change { $0.remove(row: record.row) } }
            }
            ForEach(record.cells.dropFirst(), id: \.column) { cell in
                if let on = cell.on {
                    let turned = Binding(
                        get: { on },
                        set: { _ in sheet.change { $0.turn(row: record.row, column: cell.column) } }
                    )
                    Toggle(isOn: turned) { Text(cell.heading).foregroundStyle(turevia.colors.muted) }
                        .tint(turevia.colors.accent)
                        .frame(minHeight: TureviaSize.touch)
                        .padding(.horizontal, TureviaSize.gap)
                        .disabled(!cell.editable)
                } else {
                    CellButton(cell: cell, removed: record.removed, isTitle: false) { open(cell.column) }
                }
            }
        }
        .padding(.horizontal, TureviaSize.gap)
        .padding(.bottom, TureviaSize.gap)
    }
}

/// Basınca açılan değer; altında önceki değeri veya hatası yazar.
/// A value that opens when pressed; its value before or its error is written below it.
private struct CellButton: View {
    @Environment(\.turevia) private var turevia
    let cell: SheetCell
    let removed: Bool
    let isTitle: Bool
    let open: () -> Void

    var body: some View {
        let colors = turevia.colors
        let isWrong = cell.error != nil
        let ink = isWrong ? colors.danger : removed ? colors.muted : colors.text
        Button(action: open) {
            VStack(alignment: .leading, spacing: 0) {
                HStack(spacing: TureviaSize.gap * 2) {
                    if !isTitle {
                        Text(cell.heading).foregroundStyle(colors.muted)
                        Spacer(minLength: 0)
                    }
                    Text(cell.text).font(turevia.font(strong: isTitle)).foregroundStyle(ink).strikethrough(removed)
                        .multilineTextAlignment(isTitle ? .leading : .trailing)
                }
                if let note, !removed {
                    Text(note)
                        .font(turevia.font(TureviaSize.smallText))
                        .foregroundStyle(isWrong ? colors.danger : colors.muted)
                        .multilineTextAlignment(.leading)
                }
            }
            .frame(maxWidth: .infinity, minHeight: TureviaSize.touch, alignment: .leading)
            .padding(.horizontal, TureviaSize.gap)
            .background(
                cell.before != nil && !removed ? colors.selected : .clear,
                in: RoundedRectangle(cornerRadius: TureviaSize.itemRadius)
            )
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .disabled(!cell.editable)
    }

    private var note: String? {
        if let error = cell.error { return error }
        guard let before = cell.before else { return nil }
        let value = ["value": TextValue.text(text: before.isEmpty ? "-" : before)]
        return fillText(text: turevia.words.oldValue, language: turevia.language, values: value)
    }
}

/// Tek hücrenin kutusu. Değer kuralına uyunca hücreye yazılır.
/// The box of one cell. The value is written into the cell when it fits its rule.
private struct CellSheet: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.dismiss) private var dismiss
    @State private var form: TureviaForm
    private let sheet: TureviaSheet
    private let spot: SheetSpot

    init(sheet: TureviaSheet, spot: SheetSpot) {
        self.sheet = sheet
        self.spot = spot
        _form = State(initialValue: TureviaForm { _ in sheet.core.form(row: spot.row, column: spot.column) })
    }

    var body: some View {
        let heading = sheet.state.headings[Int(spot.column)]
        let options = sheet.core.options(column: spot.column).map { (value: $0.id, name: $0.label) }
        NavigationStack {
            TureviaScroll(heading) {
                TureviaFormView(form, onSave: {
                    sheet.change { $0.put(row: spot.row, column: spot.column, form: form.core) }
                    form.finish(true)
                    dismiss()
                }) {
                    TureviaField("value", label: heading, options: options)
                    TureviaSubmit(turevia.words.ok)
                }
                .padding(TureviaSize.gap * 2)
            }
            .background(turevia.colors.surface)
            .sheetTitle(heading) { dismiss() }
            // Kutu açılınca imleç içindedir; kullanıcı hemen yazar.
            // The cursor is in the box when it opens; the user types at once.
            .onAppear { form.wanted = "value" }
        }
        .presentationDetents([.medium, .large])
    }
}
