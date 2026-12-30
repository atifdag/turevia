import SwiftUI

/// Simge. Yanında yazı yoksa ekran okuyucu için `label` verilir. Rengini bulunduğu yazıdan alır.
/// Icon. If there is no text next to it, `label` is given for the screen reader. It takes its color
/// from the text around it.
public struct TureviaSymbol: View {
    private let icon: TureviaIcon
    private let label: String?
    private let size: CGFloat

    public init(_ icon: TureviaIcon, label: String? = nil, size: CGFloat = TureviaSize.icon) {
        self.icon = icon
        self.label = label
        self.size = size
    }

    public var body: some View {
        Self.image(icon)
            .resizable()
            .frame(width: size, height: size)
            .flipsForRightToLeftLayoutDirection(icon.turns)
            .accessibilityLabel(label ?? "")
            .accessibilityHidden(label == nil)
    }

    /// Simgenin resmi; telefonun kendi menüleri yalnız resim gösterir.
    /// The picture of the icon; the phone's own menus show only pictures.
    static func image(_ icon: TureviaIcon) -> Image {
        Image(icon.rawValue, bundle: .module).renderingMode(.template)
    }
}

/// Kart. İçindekiler alt alta dizilir.
/// Card. Its content is stacked vertically.
public struct TureviaCard<Content: View>: View {
    @Environment(\.turevia) private var turevia
    private let spacing: CGFloat
    private let content: Content

    public init(spacing: CGFloat = TureviaSize.gap, @ViewBuilder content: () -> Content) {
        self.spacing = spacing
        self.content = content()
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: TureviaSize.panelRadius)
        VStack(alignment: .leading, spacing: spacing) { content }
            .padding(TureviaSize.gap * 2)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(turevia.colors.surface, in: shape)
            .overlay(shape.strokeBorder(turevia.colors.line))
    }
}

/// İnce ayırma çizgisi.
/// Thin dividing line.
public struct TureviaSeparator: View {
    @Environment(\.turevia) private var turevia

    public init() {}

    public var body: some View {
        Rectangle()
            .fill(turevia.colors.line)
            .frame(height: 1)
            .accessibilityHidden(true)
    }
}

/// Dikey kaydırma alanı. `label` ekran okuyucuda okunur.
/// Vertical scroll area. `label` is read by the screen reader.
public struct TureviaScroll<Content: View>: View {
    private let label: String
    private let spacing: CGFloat
    private let content: Content

    public init(
        _ label: String,
        spacing: CGFloat = TureviaSize.gap,
        @ViewBuilder content: () -> Content
    ) {
        self.label = label
        self.spacing = spacing
        self.content = content()
    }

    public var body: some View {
        ScrollViewReader { scrolling in
            ScrollView(.vertical) {
                VStack(alignment: .leading, spacing: spacing) { content }
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            // Rakam klavyesinde kapatma tuşu yoktur; ekran kaydırılınca klavye kapanır.
            // A digits keyboard has no key that closes it; the keyboard closes when the screen is
            // scrolled.
            .scrollDismissesKeyboard(.interactively)
            .environment(\.scrolling, scrolling)
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
    }
}

private struct ScrollingKey: EnvironmentKey {
    static let defaultValue: ScrollViewProxy? = nil
}

extension EnvironmentValues {
    /// İçinde durulan kaydırma alanı; form hatalı alana onunla kayar.
    /// The scroll area around; the form scrolls to a wrong field with it.
    var scrolling: ScrollViewProxy? {
        get { self[ScrollingKey.self] }
        set { self[ScrollingKey.self] = newValue }
    }
}

/// Öğeleri okuma yönünde yan yana dizer; sığmayan alt satıra geçer.
/// Lays the items side by side in the reading direction; one that does not fit moves to the next
/// line.
public struct TureviaWrap: Layout {
    private let spacing: CGFloat

    public init(spacing: CGFloat = TureviaSize.gap) {
        self.spacing = spacing
    }

    public func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        arrange(subviews, width: proposal.width ?? .infinity).size
    }

    public func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        for (subview, frame) in zip(subviews, arrange(subviews, width: bounds.width).frames) {
            let place = CGPoint(x: bounds.minX + frame.minX, y: bounds.minY + frame.minY)
            subview.place(at: place, proposal: ProposedViewSize(frame.size))
        }
    }

    private func arrange(_ subviews: Subviews, width: CGFloat) -> (frames: [CGRect], size: CGSize) {
        var frames: [CGRect] = []
        var size = CGSize.zero
        var row = 0
        var x: CGFloat = 0
        var y: CGFloat = 0
        var height: CGFloat = 0

        // Satırdaki öğeler dikeyde ortalanır.
        // The items in a line are centered vertically.
        func finishRow() {
            for index in row..<frames.count {
                frames[index].origin.y += (height - frames[index].height) / 2
            }
            row = frames.count
        }

        for subview in subviews {
            var item = subview.sizeThatFits(.unspecified)
            if item.width > width {
                item = subview.sizeThatFits(ProposedViewSize(width: width, height: nil))
            }
            // Yarım pikselin altındaki yuvarlama farkı satırı bozmaz.
            // A rounding difference below half a pixel does not break the line.
            if x > 0 && x + item.width > width + 0.5 {
                finishRow()
                x = 0
                y += height + spacing
                height = 0
            }
            frames.append(CGRect(origin: CGPoint(x: x, y: y), size: item))
            size.width = max(size.width, x + item.width)
            height = max(height, item.height)
            x += item.width + spacing
        }
        finishRow()
        size.height = y + height
        return (frames, size)
    }
}
