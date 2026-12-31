import SwiftUI
import UIKit

/// Menünün başta hep durduğu en dar ekran.
/// The narrowest screen on which the menu always stands at the start.
let wideScreen: CGFloat = 840

/// Sayfanın kenarlarındaki boşluk. Çubuktaki düğmeler de sayfadaki kartlarla aynı yerde biter.
/// The space at the edges of the page. The buttons in the bar end where the cards of the page do.
private let pageEdge = TureviaSize.gap * 2

/// Uygulamanın çerçevesi: üst çubuk, gezinme ve sayfa.
/// The frame of the app: the top bar, the navigation and the page.
///
/// Bölümsüz iki ile beş yer ekranın altındaki çubukta durur; daha çoğu ve bölümler üst çubuktaki
/// düğmeyle açılan menüdedir. Geniş ekranda menü başta hep görünür. Yer değişince önceki sayfada
/// yazılanlar ve kaydırılan yer korunur.
/// Between two and five places without sections stand in the bar at the bottom of the screen; more of
/// them, and sections, are in the menu opened with the button in the top bar. On a wide screen the menu
/// is always seen at the start. When the place changes, what was written and the scroll position on the
/// previous page are kept.
///
/// - `items`: yerler ve onları toplayan bölümler.
///   The places and the sections that gather them.
/// - `current`: bulunulan yerin kısa adı.
///   The short name of the current place.
/// - `pinned`: Ayarlar gibi, menünün altında hep duran yerler.
///   Places such as Settings that always stand at the bottom of the menu.
/// - `icon`: kısa adı verilen yerin simgesi.
///   The icon of the place whose short name is given.
/// - `fixed`: kendi içinde kayan sayfaların kısa adları.
///   The short names of the pages that scroll inside themselves.
/// - `page`: kısa adı verilen yerin sayfası.
///   The page of the place whose short name is given.
/// - `logo`: adın yerine duran 32 birimlik çizim; ad ekran okuyucuda okunur.
///   The drawing of 32 units that stands in place of the name; the screen reader reads the name.
/// - `tools`: üst çubuğun sonundaki düğmeler ve menüler.
///   The buttons and menus at the end of the top bar.
public struct TureviaApp<Page: View, Logo: View, Tools: View>: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.accessibilityReduceMotion) private var still
    @State private var menuIsOpen = false
    @State private var typing = false
    /// Açılmış sayfalar; ekranda durmasalar da içlerindeki yazılar korunur.
    /// The pages that have been opened; what is written in them is kept even when they are not seen.
    @State private var visited: [String] = []
    @Binding private var current: String
    private let name: String
    private let items: [NavItem]
    private let pinned: [NavItem]
    private let icon: (String) -> TureviaIcon
    private let fixed: [String]
    private let page: (String) -> Page
    private let logo: Logo
    private let tools: Tools

    public init(
        _ name: String,
        items: [NavItem],
        current: Binding<String>,
        pinned: [NavItem] = [],
        icon: @escaping (String) -> TureviaIcon,
        fixed: [String] = [],
        @ViewBuilder page: @escaping (String) -> Page,
        @ViewBuilder logo: () -> Logo = { EmptyView() },
        @ViewBuilder tools: () -> Tools = { EmptyView() }
    ) {
        self.name = name
        self.items = items
        _current = current
        self.pinned = pinned
        self.icon = icon
        self.fixed = fixed
        self.page = page
        self.logo = logo()
        self.tools = tools()
    }

    public var body: some View {
        GeometryReader { room in
            let wide = room.size.width >= wideScreen
            let inBar = !wide && fitsBar(items: items + pinned)
            let inDrawer = !wide && !inBar
            ZStack(alignment: .leading) {
                BarFrame(name: name, top: room.safeAreaInsets.top, logo: logo, tools: tools) {
                    if inDrawer {
                        TureviaIconButton(.menu, label: turevia.words.menu) { turn(true) }
                    }
                } content: {
                    HStack(spacing: 0) {
                        if wide { menu.frame(width: menuWidth).background(turevia.colors.surface) }
                        pages
                    }
                    // Yazı yazılırken çubuk klavyenin üstünde yer kaplamaz.
                    // While typing, the bar does not take up room above the keyboard.
                    if inBar && !typing {
                        BottomBar(items: items + pinned, current: current, icon: icon, go: go)
                    }
                }
                .accessibilityHidden(menuIsOpen && inDrawer)
                if menuIsOpen && inDrawer {
                    scrim.transition(.opacity)
                    drawer.transition(.move(edge: .leading))
                }
            }
            .onChange(of: inDrawer) { _, now in if !now { menuIsOpen = false } }
        }
        .onReceive(NotificationCenter.default.publisher(for: UIResponder.keyboardWillShowNotification)) { _ in
            typing = true
        }
        .onReceive(NotificationCenter.default.publisher(for: UIResponder.keyboardWillHideNotification)) { _ in
            typing = false
        }
    }

    private var menu: some View {
        NavMenu(items: items, pinned: pinned, current: current, icon: icon, go: go)
    }

    /// Menünün dışındaki koyu bölüm; basınca menü kapanır.
    /// The dark part outside the menu; pressing it closes the menu.
    private var scrim: some View {
        Button { turn(false) } label: {
            Color.black.opacity(0.32).ignoresSafeArea()
        }
        .buttonStyle(.plain)
        .keyboardShortcut(.cancelAction)
        .accessibilityHidden(true)
    }

    private var drawer: some View {
        let toStart: CGFloat = turevia.language.rightToLeft ? 1 : -1
        return menu
            .frame(width: menuWidth)
            .background(turevia.colors.surface)
            // Telefonun saati menünün üstünde de çubuğun renginde okunur.
            // The clock of the phone can be read over the menu too, on the color of the bar.
            .overlay(alignment: .top) {
                Color.clear.frame(height: 0).background(turevia.barGround, ignoresSafeAreaEdges: .top)
            }
            .simultaneousGesture(
                DragGesture(minimumDistance: 24).onEnded { move in
                    if move.translation.width * toStart > 60 { turn(false) }
                }
            )
            .accessibilityElement(children: .contain)
            .accessibilityLabel(turevia.words.menu)
            .accessibilityAddTraits(.isModal)
            .accessibilityAction(.escape) { turn(false) }
            // Ekran okuyucu açılan menüye geçer.
            // The screen reader moves to the opened menu.
            .onAppear { AccessibilityNotification.ScreenChanged().post() }
    }

    private var pages: some View {
        ZStack {
            ForEach(visited.contains(current) ? visited : visited + [current], id: \.self) { id in
                let here = id == current
                shown(id)
                    .opacity(here ? 1 : 0)
                    .allowsHitTesting(here)
                    .disabled(!here)
                    .accessibilityHidden(!here)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .onChange(of: current, initial: true) { _, now in
            if !visited.contains(now) { visited.append(now) }
        }
    }

    @ViewBuilder
    private func shown(_ id: String) -> some View {
        let content = VStack(alignment: .leading, spacing: TureviaSize.gap * 2) { page(id) }.padding(pageEdge)
        if fixed.contains(id) {
            content.frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        } else {
            TureviaScroll(name, spacing: 0) { content }
        }
    }

    private func turn(_ open: Bool) {
        withAnimation(still ? nil : .easeOut(duration: 0.2)) { menuIsOpen = open }
    }

    private func go(_ id: String) {
        turn(false)
        current = id
    }
}

/// Uygulamanın ve giriş ekranının düzeni: üstte çubuk, altında içerik.
/// The layout of the app and of the sign-in screen: the bar on top, the content below.
///
/// Çubuğun zemini iki görünümde de koyudur. Saat ve pil simgelerinin rengini yalnız telefonun kendi
/// başlık çubuğu değiştirebilir; o çubuk bu yüzden boş hâliyle bizimkinin altında durur.
/// The ground of the bar is dark in both looks. Only the phone's own title bar can change the color of
/// the clock and battery icons; that is why that bar stands empty under ours.
///
/// `top`, telefonun üst kenarda ayırdığı boşluktur.
/// `top` is the space the phone sets aside at the top edge.
struct BarFrame<Logo: View, Tools: View, Lead: View, Content: View>: View {
    @Environment(\.turevia) private var turevia
    let name: String
    let top: CGFloat
    let logo: Logo
    let tools: Tools
    @ViewBuilder let lead: Lead
    @ViewBuilder let content: Content

    private let height = TureviaSize.touch + TureviaSize.gap

    var body: some View {
        let ground = turevia.barGround
        let ink = turevia.barInk
        NavigationStack {
            VStack(spacing: 0) {
                Color.clear.frame(height: top + height)
                content
            }
            .ignoresSafeArea(.container, edges: .top)
            .background(turevia.colors.background)
            .foregroundStyle(turevia.colors.text)
            .tint(turevia.colors.accent)
            .font(turevia.font())
            .navigationBarTitleDisplayMode(.inline)
            .toolbarBackground(ground, for: .navigationBar)
            .toolbarBackground(.visible, for: .navigationBar)
            .toolbarColorScheme(turevia.dark || turevia.theme.paintsBar ? .dark : .light, for: .navigationBar)
        }
        .overlay(alignment: .top) {
            HStack(spacing: TureviaSize.gap) {
                lead
                brand.frame(maxWidth: .infinity, alignment: .leading)
                if Tools.self != EmptyView.self { group }
            }
            .padding(.leading, TureviaSize.gap)
            .padding(.trailing, pageEdge)
            .frame(height: height)
            .background(ground, ignoresSafeAreaEdges: [.top, .horizontal])
            .environment(\.ink, ink)
            .foregroundStyle(ink)
            // Çubuğun boyu sabittir; yazısı ona sığacak kadar büyür.
            // The height of the bar is fixed; its text grows as much as fits in it.
            .dynamicTypeSize(...DynamicTypeSize.xxxLarge)
            .accessibilityElement(children: .contain)
        }
    }

    @ViewBuilder
    private var brand: some View {
        if Logo.self == EmptyView.self {
            Text(name).font(turevia.font(TureviaSize.title, strong: true)).lineLimit(1)
        } else {
            logo.accessibilityElement(children: .ignore).accessibilityLabel(name)
        }
    }

    private var group: some View {
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius + 2)
        // Boyasız çubukta düğmelerin zemini daha açıktır.
        // On a bar without paint the ground of the buttons is lighter.
        let tint = turevia.theme.paintsBar ? barTint : barTint / 2
        return HStack(spacing: 0) { tools }
            .background(turevia.barInk.opacity(tint), in: shape)
            .overlay(shape.strokeBorder(turevia.barInk.opacity(tint * 2)))
    }
}

extension TureviaScreen {
    /// Üst çubuğun yazısı: boyalı çubukta beyaz, boyasız çubukta ana yazı rengi.
    /// The text of the top bar: white on a painted bar, the main text color on one without paint.
    var barInk: Color { theme.paintsBar ? .white : colors.text }

    /// Üst çubuğun renkleri, okuma yönünde.
    /// The colors of the top bar, in the reading direction.
    var barGround: LinearGradient {
        let ends: (UnitPoint, UnitPoint) = language.rightToLeft ? (.trailing, .leading) : (.leading, .trailing)
        return LinearGradient(stops: dark ? theme.darkBar : theme.lightBar, startPoint: ends.0, endPoint: ends.1)
    }
}
