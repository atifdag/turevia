import SwiftUI
import UIKit

/// Menünün eni.
/// The width of the menu.
let menuWidth: CGFloat = 272

/// Bulunulan yerin zeminine katılan ana rengin payı.
/// The share of the accent color mixed into the ground of the current place.
private let lit = 0.16

/// Gezinme menüsü: üstte arama, ortada yerler, altta sabit yerler.
/// The navigation menu: the search on top, the places in the middle, the pinned places at the bottom.
struct NavMenu: View {
    @Environment(\.turevia) private var turevia
    @State private var core = PhoneNavigation()
    @State private var version = 0
    /// Bulunulan yerin kaç kez gösterildiği; satır bununla görünür yere kayar. Menü her açılışta
    /// baştan kurulur, o zaman da kayar.
    /// How many times the current place was shown; the row scrolls into view by it. The menu is built
    /// again each time it opens, and it scrolls then too.
    @State private var moves = 0
    @State private var query = ""
    /// Satırların boyu; manzaranın üstüne taşıp taşmadıkları bununla anlaşılır.
    /// The height of the rows; it tells whether they reach over the scene.
    @State private var height: CGFloat = 0
    let items: [NavItem]
    let pinned: [NavItem]
    let current: String
    let icon: (String) -> TureviaIcon
    let go: (String) -> Void

    var body: some View {
        let lines = self.lines
        let words = turevia.words
        VStack(alignment: .leading, spacing: 0) {
            TureviaTextBox(TureviaNaming(words.searchMenu, required: true), text: $query)
                .padding(.horizontal, TureviaSize.gap * 1.5)
                .padding(.top, TureviaSize.gap)
            GeometryReader { room in
                ZStack(alignment: .bottom) {
                    ThemeScene(faint: height > room.size.height)
                    ScrollViewReader { scrolling in
                        ScrollView {
                            VStack(alignment: .leading, spacing: TureviaSize.gap / 2) {
                                ForEach(lines, id: \.id) { line in
                                    PlaceRow(line: line, icon: icon(line.id)) { press(line) }
                                }
                                if lines.isEmpty { Text(words.noResults).foregroundStyle(turevia.colors.muted) }
                            }
                            .padding(TureviaSize.gap)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .background(
                                GeometryReader { rows in
                                    Color.clear.onChange(of: rows.size.height, initial: true) { _, now in
                                        height = now
                                    }
                                }
                            )
                        }
                        .scrollBounceBehavior(.basedOnSize)
                        .onChange(of: moves) { scrolling.scrollTo(current) }
                    }
                }
            }
            if !pinned.isEmpty {
                VStack(spacing: TureviaSize.gap / 2) {
                    ForEach(pinned, id: \.id) { one in
                        let line = NavLine(
                            id: one.id, label: one.label, level: 1, open: nil, here: one.id == current)
                        PlaceRow(line: line, icon: icon(one.id)) { go(one.id) }
                    }
                }
                .padding(TureviaSize.gap)
            }
        }
        .onChange(of: current, initial: true) { _, now in
            core.fill(items: items)
            _ = core.show(current: now)
            moves += 1
            version += 1
        }
        .onChange(of: lines.isEmpty) { _, empty in
            if empty { AccessibilityNotification.Announcement(words.noResults).post() }
        }
    }

    private var lines: [NavLine] {
        _ = version
        core.fill(items: items)
        core.search(query: query)
        return core.lines(current: current)
    }

    private func press(_ line: NavLine) {
        guard line.open != nil else { return go(line.id) }
        core.toggle(id: line.id)
        version += 1
    }
}

private struct PlaceRow: View {
    @Environment(\.turevia) private var turevia
    let line: NavLine
    let icon: TureviaIcon
    let action: () -> Void

    var body: some View {
        let colors = turevia.colors
        let top = line.level == 1
        let depth = CGFloat(min(line.level - 1, 4))
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius)
        let ink = colors.text.blended(with: colors.accent, line.here ? 0.68 : top ? 0.28 : 0)
        Button(action: action) {
            HStack(spacing: 0) {
                Capsule()
                    .fill(line.here ? colors.accent : .clear)
                    .frame(width: 4, height: 24)
                    .padding(.trailing, TureviaSize.gap + TureviaSize.gap * 4 * depth)
                if top {
                    TureviaSymbol(icon)
                        .foregroundStyle(colors.text.blended(with: colors.accent, 0.72))
                        .padding(.trailing, TureviaSize.gap * 1.5)
                }
                Text(line.label)
                    .font(turevia.font(strong: line.here || top))
                    .foregroundStyle(ink)
                    .multilineTextAlignment(.leading)
                    .frame(maxWidth: .infinity, alignment: .leading)
                if let open = line.open {
                    TureviaSymbol(open ? .chevronUp : .chevronDown, size: 16).foregroundStyle(colors.muted)
                }
            }
            .padding(.trailing, TureviaSize.gap * 1.5)
            .frame(minHeight: TureviaSize.touch)
            .background(line.here ? colors.surface.blended(with: colors.accent, lit) : .clear, in: shape)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(line.label)
        .accessibilityValue(line.open.map { $0 ? turevia.words.expanded : turevia.words.collapsed } ?? "")
        .accessibilityAddTraits(line.here ? .isSelected : [])
    }
}

/// Temanın menünün dibinde duran manzarası. Satırlar üstüne taşınca soluklaşır.
/// The scene of the theme at the bottom of the menu. It fades when the rows reach over it.
private struct ThemeScene: View {
    @Environment(\.turevia) private var turevia
    @State private var picture: UIImage?
    let faint: Bool

    var body: some View {
        Group {
            if let picture { Image(uiImage: picture).resizable().scaledToFit() }
        }
        .frame(maxWidth: .infinity)
        .opacity((turevia.dark ? sceneDark : sceneLight) * (faint ? 0.6 : 1))
        .accessibilityHidden(true)
        .onChange(of: turevia.theme, initial: true) { _, theme in
            let file = Bundle.module.path(forResource: theme.rawValue, ofType: "png", inDirectory: "scenes")
            picture = theme.hasScene ? file.flatMap(UIImage.init(contentsOfFile:)) : nil
        }
    }
}

/// Yerlerin, ekranın altındaki çubuğu.
/// The bar of the places at the bottom of the screen.
struct BottomBar: View {
    @Environment(\.turevia) private var turevia
    let items: [NavItem]
    let current: String
    let icon: (String) -> TureviaIcon
    let go: (String) -> Void

    var body: some View {
        let colors = turevia.colors
        VStack(spacing: 0) {
            TureviaSeparator()
            HStack(spacing: 0) {
                ForEach(items, id: \.id) { item in place(item, colors) }
            }
        }
        .background(colors.surface, ignoresSafeAreaEdges: [.bottom, .horizontal])
        // Yazısı büyüyen çubuk sayfaya yer bırakmaz; telefonun kendi çubuğu gibi sınırlıdır.
        // A bar whose text grows leaves no room for the page; it is limited like the phone's own bar.
        .dynamicTypeSize(...DynamicTypeSize.xxxLarge)
        .accessibilityElement(children: .contain)
        .accessibilityAddTraits(.isTabBar)
    }

    private func place(_ item: NavItem, _ colors: TureviaColors) -> some View {
        let here = item.id == current
        let ground = here ? colors.surface.blended(with: colors.accent, lit) : .clear
        return Button { go(item.id) } label: {
            VStack(spacing: 0) {
                TureviaSymbol(icon(item.id))
                    .frame(width: 56, height: 28)
                    .background(ground, in: Capsule())
                Text(item.label)
                    .font(turevia.font(TureviaSize.smallText, strong: here))
                    .lineLimit(1)
            }
            .foregroundStyle(here ? colors.text.blended(with: colors.accent, 0.68) : colors.muted)
            .padding(.vertical, TureviaSize.gap / 2)
            .frame(maxWidth: .infinity, minHeight: 56)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(item.label)
        .accessibilityAddTraits(here ? .isSelected : [])
    }
}
