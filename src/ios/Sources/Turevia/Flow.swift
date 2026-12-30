import SwiftUI

/// Yanıt beklemeyen noktanın türü.
/// The kind of a step that waits for no answer.
private let inform = "inform"
/// Bu sayıdan çok kişi varsa seçim aranarak yapılır.
/// With more people than this, they are chosen by searching.
private let few = 8

/// Onay akışı düzenleyicisi. Noktalar yukarıdan aşağıya bağlı durur; basılan noktanın ayarları
/// pencerede açılır, aradaki düğme oraya yeni nokta ekler. Geçilen nokta yalnız okunur.
/// Approval flow editor. The steps stand tied from top to bottom; the settings of the pressed step open
/// in a window, and the button between adds a new step there. A passed step is only read.
///
/// - `label`: ekran okuyucuda okunan adı.
///   Its name read by the screen reader.
/// - `start`: başlangıçta yazan söz; verilmezse “Başlangıç”.
///   The words written at the start; “Start” if not given.
/// - `locked`: akış yalnız okunur mu?
///   Is the flow only read?
/// - `onChange`: akış değişince çalışır.
///   Runs when the flow changes.
public struct TureviaFlowEditor: View {
    @Environment(\.turevia) private var turevia
    @State private var open: String?
    private let label: String
    private let flow: TureviaScreenData<PhoneFlow>
    private let start: String?
    private let locked: Bool
    private let onChange: () -> Void

    public init(
        _ label: String,
        flow: TureviaScreenData<PhoneFlow>,
        start: String? = nil,
        locked: Bool = false,
        onChange: @escaping () -> Void = {}
    ) {
        self.label = label
        self.flow = flow
        self.start = start
        self.locked = locked
        self.onChange = onChange
    }

    public var body: some View {
        let words = turevia.words
        let lines = flow.read { $0.lines(language: turevia.language) }
        let line = lines.first { $0.id == open }
        VStack(spacing: 0) {
            end(start ?? words.flowStart)
            ForEach(Array(lines.enumerated()), id: \.element.id) { at, line in
                between(at)
                StepCard(line: line) { open = line.id }
            }
            between(lines.count)
            end(words.flowEnd)
        }
        .frame(maxWidth: .infinity)
        .follows(flow)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
        .tureviaDialog(
            line.map { locked || !$0.open ? $0.name : words.flowEdit } ?? "",
            isPresented: Binding(get: { line != nil }, set: { if !$0 { open = nil } })
        ) {
            if let line { opened(line, lines) }
        }
    }

    @ViewBuilder
    private func opened(_ line: FlowLine, _ lines: [FlowLine]) -> some View {
        let words = turevia.words
        if locked || !line.open {
            StepDetails(line: line)
            if !locked { Text(words.flowLocked).foregroundStyle(turevia.colors.muted) }
        } else {
            StepForm(flow: flow, id: line.id) { form in
                change { $0.save(id: line.id, form: form) }
                open = nil
            } tools: {
                TureviaIconButton(.arrowUp, label: words.moveUp) { move(line, lines, by: -1) }
                    .disabled(!line.rises)
                TureviaIconButton(.arrowDown, label: words.moveDown) { move(line, lines, by: 1) }
                    .disabled(!line.sinks)
                TureviaButton(words.delete, icon: .delete) {
                    open = nil
                    change { $0.remove(id: line.id) }
                }
                .disabled(!line.removable)
            }
            .id(line.id)
        }
    }

    private func end(_ text: String) -> some View {
        Text(text)
            .font(turevia.font(TureviaSize.smallText, strong: true))
            .padding(.horizontal, TureviaSize.gap * 2)
            .padding(.vertical, TureviaSize.gap)
            .background(turevia.colors.selected, in: Capsule())
    }

    /// Noktaların arasındaki çizgi ve üstündeki ekleme düğmesi.
    /// The line between the steps and the add button over it.
    private func between(_ at: Int) -> some View {
        let colors = turevia.colors
        let adds = !locked && flow.read { $0.canAdd(place: Int32(at)) }
        return ZStack {
            Rectangle().fill(colors.control).frame(width: 2).accessibilityHidden(true)
            if adds {
                Button {
                    guard let id = flow.change({ $0.add(place: Int32(at)) }) else { return }
                    open = id
                    onChange()
                } label: {
                    TureviaSymbol(.add, size: 16)
                        .foregroundStyle(colors.accent)
                        .frame(width: 28, height: 28)
                        .background(colors.surface, in: Circle())
                        .overlay(Circle().strokeBorder(colors.control))
                        .frame(width: TureviaSize.touch, height: TureviaSize.touch)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel(turevia.words.flowAdd)
            }
        }
        .frame(height: adds ? TureviaSize.touch + TureviaSize.gap : TureviaSize.gap * 3)
    }

    @discardableResult
    private func change(_ act: (PhoneFlow) -> Bool) -> Bool {
        let changed = flow.change(act)
        if changed { onChange() }
        return changed
    }

    private func move(_ line: FlowLine, _ lines: [FlowLine], by: Int) {
        guard let at = lines.firstIndex(where: { $0.id == line.id }) else { return }
        guard change({ $0.moveTo(id: line.id, place: Int32(at + by)) }) else { return }
        say("\(line.name), \(at + by + 1) / \(lines.count)")
    }
}

private struct StepCard: View {
    @Environment(\.turevia) private var turevia
    let line: FlowLine
    let open: () -> Void

    var body: some View {
        let colors = turevia.colors
        let shape = RoundedRectangle(cornerRadius: TureviaSize.panelRadius)
        let current = line.state?.tone == TureviaTone.info.rawValue
        Button(action: open) {
            HStack(alignment: .top, spacing: TureviaSize.gap * 1.5) {
                TureviaSymbol(iconOf(line.icon))
                    .foregroundStyle(line.passed ? colors.surface : colors.accent)
                    .frame(width: 40, height: 40)
                    .background(line.passed ? colors.success : colors.selected, in: Circle())
                VStack(alignment: .leading, spacing: TureviaSize.gap / 2) {
                    Text(line.name).font(turevia.font(strong: true))
                    StepDetails(line: line)
                    if let state = line.state { TureviaBadge(state.name, tone: markTone(state.tone)) }
                }
                .multilineTextAlignment(.leading)
                .frame(maxWidth: .infinity, alignment: .leading)
                if !line.people.isEmpty { TureviaPeople(line.people) }
            }
            .padding(TureviaSize.gap * 1.5)
            .background(colors.surface, in: shape)
            .overlay(shape.strokeBorder(current ? colors.accent : colors.line, lineWidth: current ? 2 : 1))
            .contentShape(shape)
        }
        .buttonStyle(.plain)
        .frame(maxWidth: 480)
        .accessibilityLabel(line.told)
    }
}

private struct StepDetails: View {
    @Environment(\.turevia) private var turevia
    let line: FlowLine

    var body: some View {
        Group {
            ForEach(Array(line.details.enumerated()), id: \.offset) { _, detail in
                Text(detail).foregroundStyle(turevia.colors.muted)
            }
            if let warning = line.warning { Text(warning).foregroundStyle(turevia.colors.danger) }
        }
        .font(turevia.font(TureviaSize.smallText))
    }
}

private struct StepForm<Tools: View>: View {
    @Environment(\.turevia) private var turevia
    @State private var form: TureviaForm
    private let flow: TureviaScreenData<PhoneFlow>
    private let id: String
    private let save: (PhoneForm) -> Void
    private let tools: Tools

    init(
        flow: TureviaScreenData<PhoneFlow>,
        id: String,
        save: @escaping (PhoneForm) -> Void,
        @ViewBuilder tools: () -> Tools
    ) {
        self.flow = flow
        self.id = id
        self.save = save
        self.tools = tools()
        let core = flow.core
        _form = State(initialValue: TureviaForm { core.form(id: id, language: $0) })
    }

    var body: some View {
        let words = turevia.words
        let options = flow.read { $0.options(id: id, language: turevia.language) }
        let named = { (all: [TableOption]) in all.map { (value: $0.id, name: $0.label) } }
        TureviaFormView(form, onSave: { save(form.core) }) {
            TureviaField("title", label: words.flowName, marked: false)
            TureviaField("kind", label: words.flowKind, options: named(options.kinds))
            TureviaField(
                "people",
                label: words.flowPeople,
                options: named(options.people),
                widget: options.people.count > few ? .search : .auto,
                marked: false
            )
            // Bilgilendirme yanıt beklemez; yanıtla ilgili ayarları da yoktur.
            // Informing waits for no answer, so it has no settings about the answer either.
            if form.read({ $0.field(name: "kind") }).chosen.first != inform {
                TureviaField("answer", label: words.flowAnswer, options: named(options.answers), widget: .radios)
                TureviaField("days", label: words.flowDays, unit: words.dayUnit, marked: false)
                TureviaField("back", label: words.flowBack, options: named(options.backs))
            }
            TureviaWrap {
                tools
                TureviaSubmit(words.save)
            }
        }
    }
}
