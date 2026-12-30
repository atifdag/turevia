import SwiftUI

/// Kayan kartlar. Parmakla, düğmelerle ve noktalarla gezilir. İlk ve son kartta durur.
/// Sliding cards. They are gone through with the finger, the buttons and the dots. They stop at the
/// first and the last card.
///
/// - `label`: ekran okuyucuda okunan adı.
///   Its name read by the screen reader.
/// - `beside`: doğruysa sığdığı kadar kart yan yana durur ve birlikte geçer.
///   If true, as many cards as fit stand side by side and move together.
/// - `every`: verilirse kartlar bu sürede bir kendiliğinden geçer; bir düğme durdurur.
///   If given, the cards move by themselves each time this much time has passed; a button stops them.
public struct TureviaSlides<Slide: View>: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.accessibilityReduceMotion) private var still
    @Environment(\.accessibilityVoiceOverEnabled) private var reads
    @Environment(\.scenePhase) private var phase
    @State private var shown: Int? = 0
    @State private var fits = 1
    @State private var playing = false
    private let label: String
    private let count: Int
    private let beside: Bool
    private let every: Duration?
    private let slide: (Int) -> Slide

    public init(
        _ label: String,
        count: Int,
        beside: Bool = false,
        every: Duration? = nil,
        @ViewBuilder slide: @escaping (Int) -> Slide
    ) {
        self.label = label
        self.count = count
        self.beside = beside
        self.every = every
        self.slide = slide
    }

    private var parts: Int { (count + fits - 1) / fits }

    /// Görünen bölüm. Eksik kalan son bölümün ilk kartı başa kadar gelemez.
    /// The seen part. The first card of a last part that is not full cannot come to the start.
    private var part: Int {
        let card = shown ?? 0
        return card >= count - fits ? parts - 1 : card / fits
    }

    public var body: some View {
        let gap = TureviaSize.gap * 2
        VStack(spacing: TureviaSize.gap) {
            ScrollView(.horizontal) {
                HStack(alignment: .top, spacing: gap) {
                    ForEach(0..<count, id: \.self) { at in
                        slide(at)
                            .containerRelativeFrame(.horizontal, count: fits, spacing: gap)
                            .accessibilityElement(children: .contain)
                            .accessibilityLabel(name(at))
                    }
                }
                .scrollTargetLayout()
            }
            .scrollTargetBehavior(.viewAligned)
            .scrollPosition(id: $shown)
            .scrollIndicators(.hidden)
            if parts > 1 { buttons }
        }
        .background {
            GeometryReader { room in
                Color.clear.onChange(of: room.size.width, initial: true) { _, width in
                    guard beside else { return }
                    fits = Int(cardsBeside(count: UInt32(count), room: Float(width), gap: Float(gap)))
                }
            }
        }
        .onAppear { playing = every != nil && !still && !reads }
        .task(id: Turn(playing: playing && phase == .active, shown: shown, parts: parts)) {
            guard let every, playing, phase == .active, parts > 1 else { return }
            try? await Task.sleep(for: every)
            if !Task.isCancelled { go((part + 1) % parts) }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
    }

    private var buttons: some View {
        let (words, colors) = (turevia.words, turevia.colors)
        let now = part
        return TureviaWrap(spacing: 0) {
            if every != nil {
                TureviaIconButton(playing ? .pause : .play, label: playing ? words.stopCards : words.playCards) {
                    playing.toggle()
                }
            }
            TureviaIconButton(.chevronStart, label: words.previous) { go(now - 1) }.disabled(now <= 0)
            ForEach(0..<parts, id: \.self) { at in
                let here = at == now
                Button { go(at) } label: {
                    Circle()
                        .fill(here ? colors.accent : colors.control)
                        .frame(width: here ? 10 : 8, height: here ? 10 : 8)
                        .frame(width: 32, height: TureviaSize.touch)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel(name(at * fits))
                .accessibilityAddTraits(here ? .isSelected : [])
            }
            TureviaIconButton(.chevronEnd, label: words.next) { go(now + 1) }.disabled(now >= parts - 1)
        }
    }

    private func name(_ at: Int) -> String {
        let values = ["at": TextValue.number(number: Int64(at + 1)), "count": .number(number: Int64(count))]
        return turevia.filled(turevia.words.slide, values)
    }

    private func go(_ at: Int) {
        withAnimation(still ? nil : .easeOut(duration: 0.25)) { shown = at * fits }
    }
}

/// Süreyi baştan başlatan değişiklikler.
/// The changes that start the time again.
private struct Turn: Equatable {
    let playing: Bool
    let shown: Int?
    let parts: Int
}
