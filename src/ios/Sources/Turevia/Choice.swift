import SwiftUI

/// Onay kutusu veya açma kapama. Etikete dokununca da değişir.
/// Checkbox or switch. It changes when the label is touched too.
///
/// `isSwitch`: onay kutusu yerine açma kapama görünsün mü?
/// `isSwitch`: should a switch be shown instead of a checkbox?
public struct TureviaCheckbox: View {
    @Environment(\.turevia) private var turevia
    private let naming: TureviaNaming
    @Binding private var on: Bool
    private let isSwitch: Bool

    public init(_ naming: TureviaNaming, isOn: Binding<Bool>, isSwitch: Bool = false) {
        self.naming = naming
        _on = isOn
        self.isSwitch = isSwitch
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: TureviaSize.gap / 2) {
            Group {
                let toggle = Toggle(naming.title(turevia.words), isOn: $on)
                if isSwitch {
                    // Sistem düğmeyi kendi kutusundan iki nokta dışarı taşırır; boşluk olmazsa kayan
                    // bölüm düğmenin kenarını keser.
                    // The system draws the switch two points past its own box; without the space a
                    // scrolling area cuts the edge of the switch.
                    toggle.toggleStyle(.switch).frame(minHeight: TureviaSize.touch).padding(.trailing, 2)
                } else {
                    toggle.toggleStyle(TickStyle())
                }
            }
            .told(naming)
            .reached()
            Note(naming: naming)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// Seçeneklerinin hepsi görünen tek seçim.
/// Single choice with all options visible.
///
/// `options` kısa adları ve yazılarıdır.
/// `options` are their short names and texts.
public struct TureviaRadios: View {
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
        Headed(naming: naming) {
            Choices(naming: naming) {
                ForEach(options, id: \.value) { option in
                    let chosen = option.value == selection
                    Button { selection = option.value } label: {
                        Line(mark: .dot, state: chosen ? .on : .off, text: option.name)
                    }
                    .buttonStyle(.plain)
                    .accessibilityAddTraits(chosen ? .isSelected : [])
                }
            }
        }
    }
}

/// Onay kutularıyla çoklu seçim.
/// Multiple choice with checkboxes.
public struct TureviaChecks: View {
    private let naming: TureviaNaming
    private let options: [(value: String, name: String)]
    private let selected: [String]
    private let onToggle: (String) -> Void

    public init(
        _ naming: TureviaNaming,
        options: [(value: String, name: String)],
        selected: [String],
        onToggle: @escaping (String) -> Void
    ) {
        self.naming = naming
        self.options = options
        self.selected = selected
        self.onToggle = onToggle
    }

    public var body: some View {
        Headed(naming: naming) {
            Choices(naming: naming) {
                ForEach(options, id: \.value) { option in
                    Tick(option.name, on: selected.contains(option.value)) { onToggle(option.value) }
                }
            }
        }
    }
}

/// Yan yana dizilen seçenekler; sığmayan alt satıra geçer.
/// Options side by side; one that does not fit moves to the next line.
private struct Choices<Content: View>: View {
    let naming: TureviaNaming
    @ViewBuilder let content: Content

    var body: some View {
        TureviaWrap(spacing: TureviaSize.gap * 2) { content }
            .accessibilityElement(children: .contain)
            .told(naming)
            .reached()
    }
}

/// İşaretlenen satır. Bütün satır tek düğmedir; `wide` onu listenin enine yayar, boş yerine de
/// basılır.
/// A row that is ticked. The whole row is one button; `wide` spreads it over the width of the list,
/// and its empty part can be pressed too.
struct Tick: View {
    private let text: String
    private let on: Bool
    private let wide: Bool
    private let act: () -> Void

    init(_ text: String, on: Bool, wide: Bool = false, act: @escaping () -> Void) {
        self.text = text
        self.on = on
        self.wide = wide
        self.act = act
    }

    var body: some View {
        Toggle(text, isOn: Binding(get: { on }, set: { _ in act() })).toggleStyle(TickStyle(wide: wide))
    }
}

private struct TickStyle: ToggleStyle {
    var wide = false

    func makeBody(configuration: Configuration) -> some View {
        Button { configuration.isOn.toggle() } label: {
            Line(mark: .square, state: configuration.isOn ? .on : .off) { configuration.label }
                .frame(maxWidth: wide ? .infinity : nil, alignment: .leading)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityRepresentation { Toggle(isOn: configuration.$isOn) { configuration.label } }
    }
}

/// İşaretin durumu; `part`, listenin bir bölümünün işaretli olduğunu gösterir.
/// The state of the mark; `part` shows that a part of the list is ticked.
enum MarkState { case on, off, part }

enum MarkShape { case square, dot }

/// İşareti başında duran satır.
/// A row with its mark at the start.
struct Line<Label: View>: View {
    @Environment(\.isEnabled) private var enabled
    let mark: MarkShape
    let state: MarkState
    let label: Label

    init(mark: MarkShape, state: MarkState, @ViewBuilder label: () -> Label) {
        self.mark = mark
        self.state = state
        self.label = label()
    }

    var body: some View {
        HStack(spacing: TureviaSize.gap) {
            MarkBox(shape: mark, state: state)
            label.multilineTextAlignment(.leading)
        }
        .frame(minHeight: TureviaSize.touch)
        .contentShape(Rectangle())
        .opacity(enabled ? 1 : 0.5)
    }
}

extension Line where Label == Text {
    init(mark: MarkShape, state: MarkState, text: String) {
        self.init(mark: mark, state: state) { Text(text) }
    }
}

/// Kutucuk veya yuvarlak. Seçili olan renkten başka içindeki işaretle de belli olur.
/// The small square or circle. The chosen one is told apart by the mark inside too, not only by
/// color.
struct MarkBox: View {
    @Environment(\.turevia) private var turevia
    let shape: MarkShape
    let state: MarkState

    var body: some View {
        let colors = turevia.colors
        let radius = shape == .dot ? 11 : TureviaSize.smallRadius
        let outline = RoundedRectangle(cornerRadius: radius)
        let filled = state != .off
        ZStack {
            outline.fill(filled && shape == .square ? colors.accent : .clear)
            outline.strokeBorder(filled ? colors.accent : colors.control, lineWidth: 2)
            switch (shape, state) {
            case (_, .off): EmptyView()
            case (.dot, _): Circle().fill(colors.accent).padding(5.5)
            case (.square, .on):
                TureviaSymbol(.check).scaleEffect(0.8).foregroundStyle(colors.onAccent)
            case (.square, .part):
                Capsule().fill(colors.onAccent).frame(width: 10, height: 2)
            }
        }
        .frame(width: 22, height: 22)
    }
}
