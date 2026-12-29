import SwiftUI

/// Dönen simge. Telefonda hareket azaltılmışsa dönmez.
/// The spinning icon. It does not spin if motion is reduced on the phone.
struct Spinner: View {
    @Environment(\.accessibilityReduceMotion) private var still

    var body: some View {
        Group {
            if still {
                Circle()
                    .trim(from: 0, to: 0.75)
                    .stroke(style: StrokeStyle(lineWidth: 2, lineCap: .round))
                    .padding(2)
            } else {
                ProgressView()
            }
        }
        .frame(width: TureviaSize.icon, height: TureviaSize.icon)
        .accessibilityHidden(true)
    }
}

/// 0 ile 1 arasında gidip gelen değerle çizer. Telefonda hareket azaltılmışsa değer ortada durur.
/// Draws with a value that goes back and forth between 0 and 1. The value stands in the middle if
/// motion is reduced on the phone.
struct Swing<Content: View>: View {
    @Environment(\.accessibilityReduceMotion) private var still
    let seconds: Double
    @ViewBuilder let content: (Double) -> Content

    var body: some View {
        TimelineView(.animation(paused: still)) { time in
            let turn = time.date.timeIntervalSinceReferenceDate / seconds * .pi
            content(still ? 0.5 : (1 - cos(turn)) / 2)
        }
    }
}

/// İşin biten bölümünü okuma yönünde dolduran çizgi; yüzde bilinmiyorsa hareket eder.
/// The line that fills the finished part of the work in the reading direction; it moves if the
/// percentage is not known.
struct ProgressLine: View {
    @Environment(\.turevia) private var turevia
    let percent: Int?

    var body: some View {
        GeometryReader { room in
            let all = room.size.width
            if let percent {
                bar(all * CGFloat(percent) / 100)
            } else {
                Swing(seconds: 1.5) { place in
                    bar(all * 0.4).padding(.leading, all * 0.6 * place)
                }
            }
        }
        .frame(height: 4)
        .background(turevia.colors.line, in: Capsule())
        .accessibilityHidden(true)
    }

    private func bar(_ width: CGFloat) -> some View {
        Capsule().fill(turevia.colors.accent).frame(width: width)
    }
}
