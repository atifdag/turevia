import SwiftUI

extension TureviaTone {
    /// Türün adıyla başlayan yazı; ekran okuyucu türü renkten değil buradan öğrenir.
    /// The text that starts with the name of the kind; the screen reader learns the kind from here,
    /// not from the color.
    func told(_ text: String, _ words: Words) -> String {
        switch self {
        case .plain: return text
        case .info: return "\(words.info): \(text)"
        case .success: return "\(words.success): \(text)"
        case .warning: return "\(words.warning): \(text)"
        case .danger: return "\(words.error): \(text)"
        }
    }
}

/// Türün simgesi ve yazısı.
/// The icon and the text of the kind.
struct Told: View {
    @Environment(\.turevia) private var turevia
    let tone: TureviaTone
    let text: String
    let ink: Color

    var body: some View {
        HStack(spacing: TureviaSize.gap) {
            if let icon = tone.icon { TureviaSymbol(icon).foregroundStyle(ink) }
            Text(text).fixedSize(horizontal: false, vertical: true)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(tone.told(text, turevia.words))
        .accessibilityAddTraits(.isStaticText)
    }
}

/// Sorun bitene kadar kalan uyarı şeridi. `action` çözüm düğmesidir.
/// An alert strip that stays until the problem is over. `action` is the button that solves it.
public struct TureviaAlert<Action: View>: View {
    @Environment(\.turevia) private var turevia
    private let text: String
    private let tone: TureviaTone
    private let action: Action

    public init(_ text: String, tone: TureviaTone = .warning, @ViewBuilder action: () -> Action = { EmptyView() }) {
        self.text = text
        self.tone = tone
        self.action = action()
    }

    public var body: some View {
        let colors = turevia.colors
        let ink = tone.color(colors)
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius)
        HStack(spacing: TureviaSize.gap) {
            Told(tone: tone, text: text, ink: ink).frame(maxWidth: .infinity, alignment: .leading)
            action
        }
        .padding(.horizontal, TureviaSize.gap * 1.5)
        .padding(.vertical, TureviaSize.gap)
        .background(ink.opacity(0.08), in: shape)
        .background(colors.surface, in: shape)
        .overlay(shape.strokeBorder(ink))
        // Ekran okuyucu çıkan uyarıyı kendiliğinden okur.
        // The screen reader reads an alert that appears by itself.
        .onAppear { AccessibilityNotification.Announcement(tone.told(text, turevia.words)).post() }
    }
}

/// İlerleme çizgisi: işin adı ve yüzdesi. `percent` 0 ile 100 arasındadır; verilmezse çizgi hareket
/// eder.
/// Progress line: the name of the work and its percentage. `percent` is between 0 and 100; without
/// it the line moves.
public struct TureviaProgress: View {
    @Environment(\.turevia) private var turevia
    private let label: String
    private let percent: Int?

    public init(_ label: String, percent: Int? = nil) {
        self.label = label
        self.percent = percent.map { min(max($0, 0), 100) }
    }

    public var body: some View {
        let written = percent.map { percent in
            let value = ["value": TextValue.number(number: Int64(percent))]
            return fillText(text: turevia.words.percent, language: turevia.language, values: value)
        }
        VStack(spacing: TureviaSize.gap / 2) {
            HStack(spacing: TureviaSize.gap) {
                Text(label).frame(maxWidth: .infinity, alignment: .leading)
                if let written { Text(written) }
            }
            ProgressLine(percent: percent)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(label)
        .accessibilityValue(written ?? "")
        .accessibilityAddTraits(.updatesFrequently)
    }
}

/// Dönen simge ve yapılan işin adı; ad verilmezse “Yükleniyor” yazar. 0,3 saniyeden kısa işte
/// görünmez, yeri baştan durur.
/// A spinning icon and the name of the work being done; it says “Loading” if no name is given. It is
/// not seen for work shorter than 0.3 seconds; its place is kept from the start.
public struct TureviaLoading: View {
    @Environment(\.turevia) private var turevia
    @State private var seen = false
    private let label: String?

    public init(_ label: String? = nil) {
        self.label = label
    }

    public var body: some View {
        let label = label ?? turevia.words.loading
        HStack(spacing: TureviaSize.gap) {
            Spinner().tint(turevia.colors.accent).foregroundStyle(turevia.colors.accent)
            Text(label).foregroundStyle(turevia.colors.muted)
        }
        .opacity(seen ? 1 : 0)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(label)
        .accessibilityHidden(!seen)
        .task {
            try? await Task.sleep(for: .seconds(0.3))
            guard !Task.isCancelled else { return }
            seen = true
            AccessibilityNotification.Announcement(label).post()
        }
    }
}

/// Liste ilk kez yüklenirken satırların yerini tutan taslak.
/// A placeholder that keeps the place of the rows while a list loads for the first time.
public struct TureviaSkeleton: View {
    @Environment(\.turevia) private var turevia
    private let rows: Int

    public init(rows: Int) {
        self.rows = rows
    }

    public var body: some View {
        GeometryReader { room in
            Swing(seconds: 1) { fade in
                VStack(alignment: .leading, spacing: 0) {
                    ForEach(0..<rows, id: \.self) { row in
                        Capsule()
                            .fill(turevia.colors.line)
                            .frame(width: room.size.width * (row % 2 == 0 ? 0.45 : 0.7), height: 12)
                            .frame(height: TureviaSize.row)
                    }
                }
                .opacity(1 - 0.6 * fade)
            }
        }
        .frame(height: TureviaSize.row * CGFloat(rows))
        // Ekran okuyucu satırları gezmez, yüklendiğini söyler.
        // The screen reader does not go through the rows, it says that they are loading.
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(turevia.words.loading)
    }
}

/// Durumu bir iki sözcükle yazan rozet. `active` verilirse temanın ana rengiyle dolar.
/// A badge that tells a state in a word or two. With `active` it is filled with the accent color of
/// the theme.
public struct TureviaBadge: View {
    @Environment(\.turevia) private var turevia
    private let label: String
    private let tone: TureviaTone
    private let active: Bool

    public init(_ label: String, tone: TureviaTone = .plain, active: Bool = false) {
        self.label = label
        self.tone = tone
        self.active = active
    }

    public var body: some View {
        let colors = turevia.colors
        if active {
            Pill(text: label, ink: colors.onAccent, ground: colors.accent)
        } else if tone == .plain {
            Pill(text: label, ink: colors.accent, ground: colors.selected)
        } else {
            Pill(text: label, ink: colors.surface, ground: tone.color(colors))
        }
    }
}

/// Küçük yazılı, dolu ve yuvarlak zemin.
/// A filled round ground with a small text.
private struct Pill: View {
    @Environment(\.turevia) private var turevia
    let text: String
    let ink: Color
    let ground: Color

    var body: some View {
        Text(text)
            .font(turevia.font(TureviaSize.smallText, strong: true))
            .foregroundStyle(ink)
            .padding(.horizontal, TureviaSize.gap)
            .padding(.vertical, 2)
            .background(ground, in: Capsule())
    }
}

extension View {
    /// Öğenin köşesindeki sayı veya nokta; sayı sıfırken görünmez. `label` ekran okuyucuda okunan tam
    /// adıdır: “3 okunmamış ileti”.
    /// The number or dot at the corner of an item; it is not seen while the number is zero. `label`
    /// is its full name read by the screen reader: “3 unread messages”.
    public func tureviaCount(_ count: Int, label: String, dot: Bool = false) -> some View {
        overlay(alignment: .topTrailing) {
            if count > 0 {
                CountBadge(count: count, dot: dot)
                    .alignmentGuide(.top) { $0.height * 0.25 }
                    .alignmentGuide(.trailing) { $0.width * 0.75 }
                    .allowsHitTesting(false)
                    .accessibilityElement(children: .ignore)
                    .accessibilityLabel(label)
            }
        }
    }
}

private struct CountBadge: View {
    @Environment(\.turevia) private var turevia
    let count: Int
    let dot: Bool

    var body: some View {
        let colors = turevia.colors
        if dot {
            Circle().fill(colors.danger).frame(width: 10, height: 10)
        } else {
            let text = badgeText(count: UInt32(count), language: turevia.language)
            Pill(text: text, ink: colors.onDanger, ground: colors.danger).fixedSize()
        }
    }
}

/// Gösterilecek kayıt olmayınca görünen açıklama: ne olmadığı, ne yapılabileceği ve düğmesi.
/// The explanation shown when there is nothing to show: what is missing, what can be done and its
/// button.
public struct TureviaEmpty<Action: View>: View {
    @Environment(\.turevia) private var turevia
    private let title: String
    private let text: String?
    private let icon: TureviaIcon?
    private let action: Action

    public init(
        _ title: String,
        text: String? = nil,
        icon: TureviaIcon? = nil,
        @ViewBuilder action: () -> Action = { EmptyView() }
    ) {
        self.title = title
        self.text = text
        self.icon = icon
        self.action = action()
    }

    public var body: some View {
        VStack(spacing: TureviaSize.gap) {
            if let icon { TureviaSymbol(icon, size: 32).foregroundStyle(turevia.colors.muted) }
            Text(title).font(turevia.font(16, strong: true)).accessibilityAddTraits(.isHeader)
            if let text { Text(text).foregroundStyle(turevia.colors.muted) }
            action
        }
        .multilineTextAlignment(.center)
        .padding(.horizontal, TureviaSize.gap * 2)
        .padding(.vertical, TureviaSize.gap * 4)
        .frame(maxWidth: .infinity)
    }
}
