import SwiftUI

/// Yan yana duran, biri hep seçili olan seçenekler. Sığmayan seçenek alt satıra geçer.
/// Options side by side, one of which is always selected. An option that does not fit moves to the
/// next line.
///
/// `label` ekran okuyucuda okunan adıdır; `options` değerler ve yazılarıdır.
/// `label` is the name read by the screen reader; `options` are the values and their texts.
public struct TureviaSegments<Value: Hashable>: View {
    @Environment(\.turevia) private var turevia
    private let label: String
    private let options: [(value: Value, name: String)]
    @Binding private var selection: Value

    public init(_ label: String, options: [(value: Value, name: String)], selection: Binding<Value>) {
        self.label = label
        self.options = options
        _selection = selection
    }

    public var body: some View {
        let colors = turevia.colors
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius)
        TureviaWrap(spacing: 0) {
            ForEach(options, id: \.value) { option in
                let selected = option.value == selection
                Button(option.name) { selection = option.value }
                    .buttonStyle(SegmentStyle(selected: selected))
                    .accessibilityAddTraits(selected ? .isSelected : [])
            }
        }
        .padding(1)
        .background(colors.text.opacity(0.08), in: shape)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
    }
}

private struct SegmentStyle: ButtonStyle {
    let selected: Bool

    func makeBody(configuration: Configuration) -> some View {
        SegmentFace(selected: selected, pressed: configuration.isPressed, label: configuration.label)
    }
}

private struct SegmentFace<Label: View>: View {
    @Environment(\.turevia) private var turevia
    let selected: Bool
    let pressed: Bool
    let label: Label

    var body: some View {
        let colors = turevia.colors
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius - 3)
        label
            .font(turevia.font())
            .foregroundStyle(selected ? colors.accent : colors.muted)
            .multilineTextAlignment(.center)
            .padding(.horizontal, TureviaSize.gap * 1.5)
            .padding(.vertical, TureviaSize.gap)
            .frame(minWidth: TureviaSize.touch, minHeight: TureviaSize.touch)
            .background(colors.text.opacity(pressed ? pressShare : 0), in: shape)
            // Seçili olan yalnız renkle değil, şeritten kabarık durmasıyla da belli olur.
            // The selected one is told apart not only by color but also by standing out of the
            // strip.
            .background {
                if selected {
                    shape
                        .fill(colors.surface)
                        .shadow(color: .black.opacity(0.2), radius: 1.5, y: 1)
                    shape.strokeBorder(colors.line)
                }
            }
            .padding(2)
            .contentShape(Rectangle())
    }
}
