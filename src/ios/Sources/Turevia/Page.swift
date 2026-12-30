import SwiftUI
import UIKit

/// Sayfa başlığının ve giriş ekranlarındaki adın yazı boyu.
/// The text size of the page heading and of the name on the entry screens.
let headingSize: CGFloat = 24

/// Sayfanın başlığı ve sonunda sayfanın düğmeleri.
/// The heading of the page, with the buttons of the page at its end.
///
/// - `detail`: başlığın altındaki bir satır açıklama.
///   A line of explanation under the heading.
/// - `onBack`: verilirse geri oku çıkar.
///   If given, a back arrow appears.
public struct TureviaPageHeader<Actions: View>: View {
    @Environment(\.turevia) private var turevia
    private let title: String
    private let detail: String?
    private let onBack: (() -> Void)?
    private let actions: Actions

    public init(
        _ title: String,
        detail: String? = nil,
        onBack: (() -> Void)? = nil,
        @ViewBuilder actions: () -> Actions = { EmptyView() }
    ) {
        self.title = title
        self.detail = detail
        self.onBack = onBack
        self.actions = actions()
    }

    public var body: some View {
        let colors = turevia.colors
        // Düğmeler başlığın yanına sığmazsa altına iner.
        // The buttons go below the heading if they do not fit next to it.
        ViewThatFits(in: .horizontal) {
            HStack(spacing: TureviaSize.gap) {
                heading(colors)
                Spacer(minLength: TureviaSize.gap)
                actions
            }
            VStack(alignment: .leading, spacing: TureviaSize.gap) {
                heading(colors)
                TureviaWrap { actions }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func heading(_ colors: TureviaColors) -> some View {
        HStack(spacing: TureviaSize.gap) {
            if let onBack {
                TureviaIconButton(.chevronStart, label: turevia.words.back, action: onBack)
                    .keyboardShortcut(.cancelAction)
            }
            VStack(alignment: .leading, spacing: 0) {
                Text(title)
                    .font(turevia.font(headingSize, strong: true))
                    .foregroundStyle(colors.text.blended(with: colors.accent, 0.25))
                    .accessibilityAddTraits(.isHeader)
                if let detail { Text(detail).foregroundStyle(colors.muted) }
            }
        }
    }
}

/// Uzun sayfayı bölümlere ayıran sekmeler. Sığmayan sekmeler yana kaydırılır; takılı klavyede sağ
/// ve sol ok komşu sekmeyi açar.
/// Tabs that divide a long page into sections. Tabs that do not fit are scrolled sideways; on an
/// attached keyboard the right and left arrows open the neighboring tab.
///
/// - `label`: ekran okuyucuda okunan adı.
///   The name read by the screen reader.
/// - `tabs`: değerler ve yazıları.
///   The values and their texts.
/// - `inner`: başka bir sekmenin içindeki sekmeler; hafif renkli bir şeritte durur.
///   Tabs inside another tab; they stand in a lightly colored strip.
public struct TureviaTabs<Value: Hashable, Content: View>: View {
    @Environment(\.turevia) private var turevia
    private let label: String
    private let tabs: [(value: Value, name: String)]
    @Binding private var selection: Value
    private let inner: Bool
    private let content: Content

    public init(
        _ label: String,
        tabs: [(value: Value, name: String)],
        selection: Binding<Value>,
        inner: Bool = false,
        @ViewBuilder content: () -> Content
    ) {
        self.label = label
        self.tabs = tabs
        _selection = selection
        self.inner = inner
        self.content = content()
    }

    public var body: some View {
        let colors = turevia.colors
        let round = TureviaSize.panelRadius
        let shape = UnevenRoundedRectangle(bottomLeadingRadius: round, bottomTrailingRadius: round)
        VStack(alignment: .leading, spacing: 0) {
            strip
            Rectangle()
                .fill(inner ? colors.line : colors.accent)
                .frame(height: inner ? 1 : 2)
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: TureviaSize.gap * 2) { content }
                .padding(TureviaSize.gap * 2)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(inner ? .clear : colors.surface, in: shape)
                .overlay(shape.strokeBorder(inner ? .clear : colors.line))
        }
    }

    private var strip: some View {
        let colors = turevia.colors
        return ScrollViewReader { scrolling in
            ScrollView(.horizontal) {
                HStack(spacing: TureviaSize.gap / 2) {
                    ForEach(tabs, id: \.value) { tab in
                        Button(tab.name) { selection = tab.value }
                            .buttonStyle(TabStyle(selected: tab.value == selection, inner: inner))
                            .accessibilityAddTraits(tab.value == selection ? .isSelected : [])
                            .id(tab.value)
                    }
                }
                .padding(.horizontal, inner ? TureviaSize.gap : 0)
            }
            .scrollIndicators(.hidden)
            .scrollBounceBehavior(.basedOnSize, axes: .horizontal)
            .onChange(of: selection, initial: true) { _, now in scrolling.scrollTo(now) }
        }
        .padding(.top, inner ? TureviaSize.gap : 0)
        .background(inner ? colors.surface.blended(with: colors.accent, 0.09) : .clear)
        .focusable(interactions: .activate)
        .onKeyPress(keys: [.leftArrow, .rightArrow, .home, .end]) { press in
            open(press.key)
            return .handled
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
        .accessibilityAddTraits(.isTabBar)
    }

    private func open(_ key: KeyEquivalent) {
        guard let now = tabs.firstIndex(where: { $0.value == selection }) else { return }
        let forward = key == (turevia.language.rightToLeft ? .leftArrow : .rightArrow)
        let next: Int
        switch key {
        case .home: next = 0
        case .end: next = tabs.count - 1
        default: next = (now + (forward ? 1 : tabs.count - 1)) % tabs.count
        }
        selection = tabs[next].value
    }
}

private struct TabStyle: ButtonStyle {
    let selected: Bool
    let inner: Bool

    func makeBody(configuration: Configuration) -> some View {
        TabFace(selected: selected, inner: inner, pressed: configuration.isPressed, label: configuration.label)
    }
}

private struct TabFace<Label: View>: View {
    @Environment(\.turevia) private var turevia
    let selected: Bool
    let inner: Bool
    let pressed: Bool
    let label: Label

    var body: some View {
        let colors = turevia.colors
        let round = inner ? TureviaSize.controlRadius : TureviaSize.panelRadius
        let shape = UnevenRoundedRectangle(topLeadingRadius: round, topTrailingRadius: round)
        let top = inner ? colors.surface : colors.accent.blended(with: colors.onAccent, 0.1)
        let ground = LinearGradient(
            colors: [top, inner ? colors.surface : colors.accent], startPoint: .top, endPoint: .bottom)
        let quiet = colors.muted.blended(with: colors.text, 0.3)
        label
            .font(turevia.font(strong: selected || !inner))
            .foregroundStyle(selected ? (inner ? colors.accent : colors.onAccent) : quiet)
            .padding(.horizontal, TureviaSize.gap * 2)
            .frame(minHeight: TureviaSize.touch)
            .background(colors.text.opacity(pressed ? pressShare : 0), in: shape)
            .background { if selected { shape.fill(ground) } }
            .contentShape(Rectangle())
    }
}

/// Başlığına basınca açılıp kapanan bölüm. Açık olduğunu kendi tutar.
/// A section that opens and closes when its heading is pressed. It keeps by itself whether it is open.
///
/// `start`, açık gelsin mi?
/// `start`: should it come open?
public struct TureviaCollapse<Content: View>: View {
    @Environment(\.turevia) private var turevia
    @State private var open: Bool
    private let label: String
    private let content: Content

    public init(_ label: String, start: Bool = false, @ViewBuilder content: () -> Content) {
        self.label = label
        _open = State(initialValue: start)
        self.content = content()
    }

    public var body: some View {
        let colors = turevia.colors
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius)
        let edge = TureviaSize.gap * 1.5
        VStack(alignment: .leading, spacing: 0) {
            Button {
                open.toggle()
            } label: {
                HStack(spacing: TureviaSize.gap) {
                    Text(label)
                        .font(turevia.font(strong: true))
                        .multilineTextAlignment(.leading)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    TureviaSymbol(open ? .chevronUp : .chevronDown).foregroundStyle(colors.muted)
                }
                .padding(.horizontal, edge)
                .frame(minHeight: TureviaSize.touch)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityValue(open ? turevia.words.expanded : turevia.words.collapsed)
            if open {
                VStack(alignment: .leading, spacing: TureviaSize.gap) { content }
                    .padding(edge)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .background(colors.surface, in: shape)
        .overlay(shape.strokeBorder(colors.line))
    }
}

/// Kişi resmi; resim yoksa adın baş harfleri yazar. Ekran okuyucuda ad okunur.
/// The picture of a person; the initials of the name are written if there is no picture. The screen
/// reader reads the name.
public struct TureviaAvatar<Picture: View>: View {
    private let name: String
    private let picture: Picture

    public init(_ name: String, @ViewBuilder picture: () -> Picture = { EmptyView() }) {
        self.name = name
        self.picture = picture()
    }

    public var body: some View {
        Portrait(name: name, picture: picture)
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(name)
            .accessibilityAddTraits(.isImage)
    }
}

struct Portrait<Picture: View>: View {
    @Environment(\.turevia) private var turevia
    let name: String
    let picture: Picture

    var body: some View {
        ZStack {
            if Picture.self == EmptyView.self {
                Text(initials(name: name))
                    .font(turevia.font(TureviaSize.smallText, strong: true))
                    .foregroundStyle(turevia.colors.text)
                    // Daire yazıyla büyümez.
                    // The circle does not grow with the text.
                    .dynamicTypeSize(.large)
            } else {
                picture
            }
        }
        .frame(width: 32, height: 32)
        .background(turevia.colors.selected)
        .clipShape(Circle())
    }
}

/// Ayar ve hakkında kartının en geniş hâli; geniş ekranda ad ile seçim birbirinden uzaklaşmaz.
/// The widest the settings and about cards get; on a wide screen the name and the choice do not move
/// far apart.
private let cardWidth: CGFloat = 768

/// Ayarların kartı; içine `TureviaSetting` satırları yazılır.
/// The card of the settings; `TureviaSetting` rows are written in it.
public struct TureviaSettingsCard<Content: View>: View {
    @Environment(\.turevia) private var turevia
    private let content: Content

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: TureviaSize.panelRadius)
        VStack(alignment: .leading, spacing: 0) { content }
            // Her satır altına çizgi çeker; sonuncununki kartın dışında kalır ve kesilir.
            // Every row draws a line below itself; that of the last one is left outside the card and
            // is cut off.
            .padding(.bottom, -1)
            .clipped()
            .padding(.horizontal, TureviaSize.gap * 2)
            .background(turevia.colors.surface, in: shape)
            .overlay(shape.strokeBorder(turevia.colors.line))
            .frame(maxWidth: cardWidth)
    }
}

/// Bir ayar: adı ve açıklaması başta, seçimi sondadır; dar ekranda seçim altta durur. Seçim hemen
/// uygulanmalıdır.
/// A setting: its name and explanation are at the start and its choice at the end; on a narrow screen
/// the choice stands below. The choice must be applied at once.
public struct TureviaSetting<Choice: View>: View {
    @Environment(\.turevia) private var turevia
    private let label: String
    private let help: String?
    private let choice: Choice

    public init(_ label: String, help: String? = nil, @ViewBuilder choice: () -> Choice) {
        self.label = label
        self.help = help
        self.choice = choice()
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            ViewThatFits(in: .horizontal) {
                HStack(spacing: TureviaSize.gap * 2) {
                    texts
                    Spacer(minLength: 0)
                    choice
                }
                VStack(alignment: .leading, spacing: TureviaSize.gap) {
                    texts
                    choice
                }
            }
            .padding(.vertical, TureviaSize.gap * 2)
            TureviaSeparator()
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private var texts: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(label)
            if let help {
                Text(help)
                    .font(turevia.font(TureviaSize.smallText))
                    .foregroundStyle(turevia.colors.muted)
            }
        }
    }
}

/// Uygulamanın logosu, adı, sürümü ve kullandıklarının lisansları.
/// The logo, name and version of the app and the licenses of what it uses.
///
/// - `version`: verilmezse telefondaki uygulamanın sürümü yazar.
///   If not given, the version of the app on the phone is written.
/// - `licenses`: lisansların başlıkları ve tam metinleri.
///   The titles and full texts of the licenses.
public struct TureviaAbout<Logo: View>: View {
    @Environment(\.turevia) private var turevia
    private let name: String
    private let version: String?
    private let copyright: String?
    private let licenses: [(title: String, text: String)]
    private let logo: Logo

    public init(
        _ name: String,
        version: String? = nil,
        copyright: String? = nil,
        licenses: [(title: String, text: String)] = [],
        @ViewBuilder logo: () -> Logo = { EmptyView() }
    ) {
        self.name = name
        self.version = version
        self.copyright = copyright
        self.licenses = licenses
        self.logo = logo()
    }

    public var body: some View {
        let (words, colors) = (turevia.words, turevia.colors)
        let own = version ?? Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String
        let values = ["version": TextValue.text(text: own ?? "")]
        TureviaCard(spacing: TureviaSize.gap * 2) {
            HStack(spacing: TureviaSize.gap * 2) {
                logo
                VStack(alignment: .leading, spacing: 0) {
                    Text(name)
                        .font(turevia.font(TureviaSize.title, strong: true))
                        .foregroundStyle(colors.accent)
                        .accessibilityAddTraits(.isHeader)
                    Text(fillText(text: words.version, language: turevia.language, values: values))
                        .foregroundStyle(colors.muted)
                    if let copyright { Text(copyright).foregroundStyle(colors.muted) }
                }
            }
            if !licenses.isEmpty {
                Text(words.licenses)
                    .font(turevia.font(strong: true))
                    .accessibilityAddTraits(.isHeader)
            }
            ForEach(licenses, id: \.title) { one in
                TureviaCollapse(one.title) {
                    // Lisanslar İngilizcedir; her dilde soldan sağa okunur.
                    // Licenses are in English; they are read from left to right in every language.
                    Text(one.text)
                        .font(turevia.font(TureviaSize.smallText))
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .environment(\.layoutDirection, .leftToRight)
                }
            }
        }
        .frame(maxWidth: cardWidth)
    }
}

extension Color {
    /// Verilen pay kadar başka bir renk katılmış hâli.
    /// This color with the given share of another color mixed in.
    func blended(with other: Color, _ share: Double) -> Color {
        let (one, two) = (parts, other.parts)
        let mix = { (at: Int) in one[at] + (two[at] - one[at]) * share }
        return Color(.sRGB, red: mix(0), green: mix(1), blue: mix(2), opacity: 1)
    }

    private var parts: [Double] {
        var (red, green, blue, alpha): (CGFloat, CGFloat, CGFloat, CGFloat) = (0, 0, 0, 0)
        UIColor(self).getRed(&red, green: &green, blue: &blue, alpha: &alpha)
        return [Double(red), Double(green), Double(blue)]
    }
}
