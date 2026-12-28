import SwiftUI

/// Yan yana duran, biri hep seçili olan seçenekler. Sığmayan seçenek alt satıra geçer.
///
/// `label` ekran okuyucuda okunan adıdır; `options` değerler ve yazılarıdır.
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
        .background(colors.surface, in: shape)
        .overlay(shape.strokeBorder(colors.control))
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
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius - 1)
        label
            .font(turevia.font())
            .foregroundStyle(colors.text)
            .multilineTextAlignment(.center)
            .padding(.horizontal, TureviaSize.gap * 1.5)
            .padding(.vertical, TureviaSize.gap)
            .frame(minWidth: TureviaSize.touch, minHeight: TureviaSize.touch)
            .background(colors.text.opacity(pressed ? pressShare : 0), in: shape)
            .background(selected ? colors.selected : .clear, in: shape)
            // Seçili olan yalnız renkle değil, altındaki çizgiyle de belli olur.
            .overlay(alignment: .bottom) {
                if selected {
                    Rectangle()
                        .fill(colors.accent)
                        .frame(height: 3)
                        .padding(.horizontal, TureviaSize.controlRadius)
                }
            }
            .padding(1)
            .contentShape(Rectangle())
    }
}
