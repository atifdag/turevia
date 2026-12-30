import SwiftUI

/// Yazılı düğme. SwiftUI'ın `disabled` ayarıyla pasif olur.
/// Button with a text. SwiftUI's `disabled` setting disables it.
///
/// - `busy`: iş sürüyor mu? Bekleyen düğme basılmaz, beklediğini ekran okuyucuya bildirir.
///   Is work in progress? A waiting button cannot be pressed and tells the screen reader that it is
///   waiting.
/// - `tip`: basılı tutunca görünen ve ekran okuyucuda okunan ek açıklama.
///   Extra explanation shown on a long press and read by the screen reader.
/// - `wide`: düğme bulunduğu yerin enini doldursun mu?
///   Should the button fill the width of its place?
public struct TureviaButton: View {
    private let label: String
    private let kind: TureviaButtonKind
    private let icon: TureviaIcon?
    private let busy: Bool
    private let tip: String?
    private let wide: Bool
    private let action: () -> Void

    public init(
        _ label: String,
        kind: TureviaButtonKind = .secondary,
        icon: TureviaIcon? = nil,
        busy: Bool = false,
        tip: String? = nil,
        wide: Bool = false,
        action: @escaping () -> Void
    ) {
        self.label = label
        self.kind = kind
        self.icon = icon
        self.busy = busy
        self.tip = tip
        self.wide = wide
        self.action = action
    }

    public var body: some View {
        ButtonPress(kind: kind, busy: busy, tip: tip, side: TureviaSize.gap * 2, wide: wide, action: action) {
            HStack(spacing: TureviaSize.gap) {
                if busy || icon != nil {
                    ButtonMark(icon: icon, busy: busy)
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
        ButtonPress(kind: kind, busy: busy, tip: label, side: 0, action: action) {
            ButtonMark(icon: icon, busy: busy)
        }
        .accessibilityLabel(label)
    }
}

/// Düğmenin simgesi; beklerken yerine dönen simge gelir.
/// The icon of the button; while waiting, the spinning icon takes its place.
struct ButtonMark: View {
    let icon: TureviaIcon?
    let busy: Bool

    var body: some View {
        if busy {
            Spinner()
        } else if let icon {
            TureviaSymbol(icon)
        }
    }
}

/// Düğmenin basılan bölümü; yazıyı ve simgeyi `label` çizer.
/// The part of the button that is pressed; `label` draws the text and the icon.
struct ButtonPress<Label: View>: View {
    @Environment(\.turevia) private var turevia
    @State private var tipIsOpen = false
    /// Parmak ipucunu açacak kadar basılı kaldı mı?
    /// Was the finger held long enough to open the tooltip?
    @State private var held = false

    let kind: TureviaButtonKind
    let busy: Bool
    let tip: String?
    let side: CGFloat
    var part = ButtonPart.whole
    var wide = false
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
        .buttonStyle(PressStyle(kind: kind, side: side, part: part, wide: wide) { held = false })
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
    let part: ButtonPart
    let wide: Bool
    /// Parmak düğmeye değince çalışır.
    /// Runs when a finger touches the button.
    let onTouch: () -> Void

    func makeBody(configuration: Configuration) -> some View {
        let pressed = configuration.isPressed
        ButtonFace(kind: kind, side: side, part: part, wide: wide, pressed: pressed) { configuration.label }
            .onChange(of: configuration.isPressed) { _, pressed in
                if pressed { onTouch() }
            }
    }
}

/// Düğmenin tamamı veya ikili düğmenin bir yarısı.
/// The whole of a button or one half of a split button.
enum ButtonPart {
    case whole, start, end

    var corners: RectangleCornerRadii {
        let round = TureviaSize.controlRadius
        let (start, end) = (self == .end ? 0 : round, self == .start ? 0 : round)
        return RectangleCornerRadii(topLeading: start, bottomLeading: start, bottomTrailing: end, topTrailing: end)
    }
}

/// Düğmenin görünüşü. Menü açan düğmeler de bununla çizilir.
/// The look of a button. The buttons that open a menu are drawn with it too.
struct ButtonFace<Label: View>: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.ink) private var ink
    @Environment(\.isEnabled) private var enabled

    let kind: TureviaButtonKind
    let side: CGFloat
    var part = ButtonPart.whole
    var wide = false
    var pressed = false
    @ViewBuilder let label: Label

    var body: some View {
        let colors = turevia.colors
        let shape = UnevenRoundedRectangle(cornerRadii: part.corners)
        let text = (kind == .quiet ? ink : nil) ?? kind.text(colors)
        label
            .font(turevia.font(strong: true))
            .foregroundStyle(text)
            .tint(text)
            .padding(.horizontal, side)
            .padding(.vertical, TureviaSize.gap)
            .frame(minWidth: TureviaSize.touch, maxWidth: wide ? .infinity : nil, minHeight: TureviaSize.touch)
            .background((ink ?? colors.text).opacity(pressed ? pressShare : 0), in: shape)
            .background(kind.ground(colors) ?? .clear, in: shape)
            .overlay(shape.strokeBorder(kind.border(colors) ?? .clear))
            .contentShape(shape)
            .opacity(enabled ? 1 : 0.5)
    }
}

private struct InkKey: EnvironmentKey {
    static let defaultValue: Color? = nil
}

extension EnvironmentValues {
    /// Üst çubuk gibi, temanın yazı rengiyle okunmayan bir zemindeki sade düğmelerin rengi.
    /// The color of quiet buttons on a ground where the text color of the theme cannot be read, such as
    /// the top bar.
    var ink: Color? {
        get { self[InkKey.self] }
        set { self[InkKey.self] = newValue }
    }
}
