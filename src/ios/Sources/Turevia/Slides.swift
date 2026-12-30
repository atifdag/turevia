import SwiftUI

/// Kayan kartlar. Parmakla, düğmelerle ve noktalarla gezilir; kendiliğinden ilerlemez. İlk ve son
/// kartta durur.
/// Sliding cards. They are gone through with the finger, the buttons and the dots; they do not move on
/// by themselves. They stop at the first and the last card.
///
/// - `label`: ekran okuyucuda okunan adı.
///   Its name read by the screen reader.
public struct TureviaSlides<Slide: View>: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.accessibilityReduceMotion) private var still
    @State private var shown: Int? = 0
    private let label: String
    private let count: Int
    private let slide: (Int) -> Slide

    public init(_ label: String, count: Int, @ViewBuilder slide: @escaping (Int) -> Slide) {
        self.label = label
        self.count = count
        self.slide = slide
    }

    public var body: some View {
        VStack(spacing: TureviaSize.gap) {
            ScrollView(.horizontal) {
                HStack(alignment: .top, spacing: TureviaSize.gap * 2) {
                    ForEach(0..<count, id: \.self) { at in
                        slide(at)
                            .containerRelativeFrame(.horizontal)
                            .accessibilityElement(children: .contain)
                            .accessibilityLabel(name(at))
                    }
                }
                .scrollTargetLayout()
            }
            .scrollTargetBehavior(.viewAligned)
            .scrollPosition(id: $shown)
            .scrollIndicators(.hidden)
            if count > 1 { buttons }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
    }

    private var buttons: some View {
        let (words, colors) = (turevia.words, turevia.colors)
        let now = shown ?? 0
        return TureviaWrap(spacing: 0) {
            TureviaIconButton(.chevronStart, label: words.previous) { go(now - 1) }.disabled(now <= 0)
            ForEach(0..<count, id: \.self) { at in
                let here = at == now
                Button { go(at) } label: {
                    Circle()
                        .fill(here ? colors.accent : colors.control)
                        .frame(width: here ? 10 : 8, height: here ? 10 : 8)
                        .frame(width: 32, height: TureviaSize.touch)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel(name(at))
                .accessibilityAddTraits(here ? .isSelected : [])
            }
            TureviaIconButton(.chevronEnd, label: words.next) { go(now + 1) }.disabled(now >= count - 1)
        }
    }

    private func name(_ at: Int) -> String {
        let values = ["at": TextValue.number(number: Int64(at + 1)), "count": .number(number: Int64(count))]
        return turevia.filled(turevia.words.slide, values)
    }

    private func go(_ at: Int) {
        withAnimation(still ? nil : .easeOut(duration: 0.25)) { shown = at }
    }
}
