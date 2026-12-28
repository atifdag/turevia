import SwiftUI

/// Simge. Yanında yazı yoksa ekran okuyucu için `label` verilir. Rengini bulunduğu yazıdan alır.
public struct TureviaSymbol: View {
    private let icon: TureviaIcon
    private let label: String?

    public init(_ icon: TureviaIcon, label: String? = nil) {
        self.icon = icon
        self.label = label
    }

    public var body: some View {
        Image(icon.rawValue, bundle: .module)
            .renderingMode(.template)
            .resizable()
            .frame(width: TureviaSize.icon, height: TureviaSize.icon)
            .flipsForRightToLeftLayoutDirection(icon.turns)
            .accessibilityLabel(label ?? "")
            .accessibilityHidden(label == nil)
    }
}

/// Kart. İçindekiler alt alta dizilir.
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
        ScrollView(.vertical) {
            VStack(alignment: .leading, spacing: spacing) { content }
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
    }
}

/// Öğeleri okuma yönünde yan yana dizer; sığmayan alt satıra geçer.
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
