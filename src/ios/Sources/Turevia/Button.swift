import SwiftUI

/// Yazılı düğme. SwiftUI'ın `disabled` ayarıyla pasif olur.
/// Button with a text. SwiftUI's `disabled` setting disables it.
///
/// - `busy`: iş sürüyor mu? Bekleyen düğme basılmaz, beklediğini ekran okuyucuya bildirir.
///   Is work in progress? A waiting button cannot be pressed and tells the screen reader that it is
///   waiting.
/// - `tip`: basılı tutunca görünen ve ekran okuyucuda okunan ek açıklama.
///   Extra explanation shown on a long press and read by the screen reader.
public struct TureviaButton: View {
    private let label: String
    private let kind: TureviaButtonKind
    private let icon: TureviaIcon?
    private let busy: Bool
    private let tip: String?
    private let action: () -> Void

    public init(
        _ label: String,
        kind: TureviaButtonKind = .secondary,
        icon: TureviaIcon? = nil,
        busy: Bool = false,
        tip: String? = nil,
        action: @escaping () -> Void
    ) {
        self.label = label
        self.kind = kind
        self.icon = icon
        self.busy = busy
        self.tip = tip
        self.action = action
    }

    public var body: some View {
        Press(kind: kind, busy: busy, tip: tip, side: TureviaSize.gap * 2, action: action) {
            HStack(spacing: TureviaSize.gap) {
                if busy || icon != nil {
                    Mark(icon: icon, busy: busy)
                }
                Text(label).multilineTextAlignment(.center)
            }
        }
        .accessibilityLabel(label)
        .accessibilityHint(tip ?? "")
    }
}

/// Yalnız simge taşıyan düğme. `label` ekran okuyucuda okunur ve ipucunda görünür.
/// Button that carries only an icon. `label` is read by the screen reader and shown in the tooltip.
public struct TureviaIconButton: View {
    private let icon: TureviaIcon
    private let label: String
    private let kind: TureviaButtonKind
    private let busy: Bool
    private let action: () -> Void

    public init(
        _ icon: TureviaIcon,
        label: String,
        kind: TureviaButtonKind = .quiet,
        busy: Bool = false,
        action: @escaping () -> Void
    ) {
        self.icon = icon
        self.label = label
        self.kind = kind
        self.busy = busy
        self.action = action
    }

    public var body: some View {
        Press(kind: kind, busy: busy, tip: label, side: 0, action: action) {
            Mark(icon: icon, busy: busy)
        }
        .accessibilityLabel(label)
    }
}

/// Düğmenin simgesi; beklerken yerine dönen gösterge gelir. Telefonda hareket azaltılmışsa dönmez.
/// The icon of the button; while waiting, a spinning indicator takes its place. It does not spin if
/// motion is reduced on the phone.
private struct Mark: View {
    @Environment(\.accessibilityReduceMotion) private var still
    let icon: TureviaIcon?
    let busy: Bool

    var body: some View {
        if busy {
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
        } else if let icon {
            TureviaSymbol(icon)
        }
    }
}

private struct Press<Label: View>: View {
    @Environment(\.turevia) private var turevia
    @State private var tipIsOpen = false
    /// Parmak ipucunu açacak kadar basılı kaldı mı?
    /// Was the finger held long enough to open the tooltip?
    @State private var held = false

    let kind: TureviaButtonKind
    let busy: Bool
    let tip: String?
    let side: CGFloat
    let action: () -> Void
    @ViewBuilder let label: Label

    var body: some View {
        Button {
            // Basılı tutmak düğmeye basmaz.
            // A long press does not press the button.
            if !busy && !held { action() }
        } label: {
            label
        }
        .buttonStyle(PressStyle(kind: kind, side: side) { held = false })
        .simultaneousGesture(
            LongPressGesture().onEnded { _ in
                guard tip != nil else { return }
                held = true
                tipIsOpen = true
            }
        )
        .popover(isPresented: $tipIsOpen) { TipText(text: tip ?? "") }
        .accessibilityValue(busy ? turevia.words.loading : "")
    }
}

private struct TipText: View {
    @Environment(\.turevia) private var turevia
    let text: String

    var body: some View {
        Text(text)
            .font(turevia.font(TureviaSize.smallText))
            .foregroundStyle(turevia.colors.background)
            .fixedSize(horizontal: false, vertical: true)
            .padding(TureviaSize.gap)
            .presentationCompactAdaptation(.popover)
            .presentationBackground(turevia.colors.text)
    }
}

private struct PressStyle: ButtonStyle {
    let kind: TureviaButtonKind
    let side: CGFloat
    /// Parmak düğmeye değince çalışır.
    /// Runs when a finger touches the button.
    let onTouch: () -> Void

    func makeBody(configuration: Configuration) -> some View {
        Face(kind: kind, side: side, pressed: configuration.isPressed, label: configuration.label)
            .onChange(of: configuration.isPressed) { _, pressed in
                if pressed { onTouch() }
            }
    }
}

private struct Face<Label: View>: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.isEnabled) private var enabled

    let kind: TureviaButtonKind
    let side: CGFloat
    let pressed: Bool
    let label: Label

    var body: some View {
        let colors = turevia.colors
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius)
        label
            .font(turevia.font(strong: true))
            .foregroundStyle(kind.text(colors))
            .tint(kind.text(colors))
            .padding(.horizontal, side)
            .padding(.vertical, TureviaSize.gap)
            .frame(minWidth: TureviaSize.touch, minHeight: TureviaSize.touch)
            .background(colors.text.opacity(pressed ? pressShare : 0), in: shape)
            .background(kind.ground(colors) ?? .clear, in: shape)
            .overlay(shape.strokeBorder(kind.border(colors) ?? .clear))
            .contentShape(shape)
            .opacity(enabled ? 1 : 0.5)
    }
}
