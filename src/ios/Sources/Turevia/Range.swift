import SwiftUI

/// Sürgü; değeri yanında yazar. `unit` değerin birimidir.
/// Slider; its value is written next to it. `unit` is the unit of the value.
public struct TureviaRange: View {
    @Environment(\.turevia) private var turevia
    private let naming: TureviaNaming
    @Binding private var value: Int64
    private let range: ClosedRange<Int64>
    private let step: Int64
    private let unit: String?

    public init(
        _ naming: TureviaNaming,
        value: Binding<Int64>,
        in range: ClosedRange<Int64>,
        step: Int64 = 1,
        unit: String? = nil
    ) {
        self.naming = naming
        _value = value
        self.range = range
        self.step = step
        self.unit = unit
    }

    public var body: some View {
        let number = formatNumber(value: value, decimals: 0, language: turevia.language)
        let written = unit.map { "\(number) \($0)" } ?? number
        Headed(naming: naming) {
            HStack(spacing: TureviaSize.gap * 2) {
                Slider(
                    value: Binding(get: { Double(value) }, set: { value = Int64($0.rounded()) }),
                    in: Double(range.lowerBound)...Double(range.upperBound),
                    step: Double(step)
                )
                .told(naming)
                .accessibilityValue(written)
                .reached()
                Text(written).accessibilityHidden(true)
            }
            .frame(minHeight: TureviaSize.touch)
        }
    }
}
