import CoreText
import SwiftUI
import UIKit

/// Ekranın o anda kullandığı tema, renkler, dil ve hazır sözler.
/// The theme, colors, language and ready words the screen is using at the moment.
public struct TureviaScreen {
    public let theme: TureviaTheme
    public let colors: TureviaColors
    /// Grafikteki serilerin renkleri, sırasıyla. Bütün temalarda aynıdır.
    /// The colors of the series in a chart, in order. They are the same in all themes.
    public let series: [Color]
    public let language: Language
    /// “Kaydet” ve “Vazgeç” gibi ortak sözler, ekranın dilinde.
    /// Common words such as “Save” and “Cancel”, in the language of the screen.
    public let words: Words
    /// Biten işi ve hatayı ekranın altında gösterir.
    /// Shows finished work and errors at the bottom of the screen.
    public let notices: TureviaNotices
    /// Koyu görünümde mi?
    /// Is it in the dark look?
    let dark: Bool

    init(theme: TureviaTheme, dark: Bool, language: Language?, notices: TureviaNotices) {
        let chosen = language ?? phoneLanguage()
        self.theme = theme
        self.notices = notices
        self.dark = dark
        self.language = chosen
        colors = dark ? theme.dark : theme.light
        series = dark ? seriesDark : seriesLight
        words = Words(readyWords(language: chosen))
    }

    /// Temanın yazı tipi. Telefondaki yazı boyutu ayarıyla büyür.
    /// The font of the theme. It grows with the text size setting of the phone.
    public func font(_ size: CGFloat = TureviaSize.textSize, strong: Bool = false) -> Font {
        _ = fontsAreReady
        guard let family = theme.font?.replacingOccurrences(of: " ", with: "") else {
            let scaled = UIFontMetrics(forTextStyle: .body).scaledValue(for: size)
            return .system(size: scaled, weight: strong ? .semibold : .regular)
        }
        return .custom("\(family)-\(strong ? "SemiBold" : "Regular")", size: size, relativeTo: .body)
    }

    /// Verilen boyda duran yazı tipi; yazının yeri çizilmeden önce onunla ölçülür.
    /// The font that stays at the given size; the place of a text is measured with it before drawing.
    func fixedFont(_ size: CGFloat, strong: Bool) -> UIFont {
        _ = fontsAreReady
        let family = theme.font?.replacingOccurrences(of: " ", with: "")
        let own = family.flatMap { UIFont(name: "\($0)-\(strong ? "SemiBold" : "Regular")", size: size) }
        return own ?? .systemFont(ofSize: size, weight: strong ? .semibold : .regular)
    }
}

/// Telefonun dili; hazır değilse İngilizce.
/// The language of the phone; English if it is not ready.
func phoneLanguage() -> Language {
    chooseLanguage(languages: Locale.preferredLanguages.joined(separator: ","))
}

/// Paketteki yazı tiplerini bir kez tanıtır. Uygulamanın kendi yazı tipini uygulama tanıtır.
/// Registers the fonts in the package once. The app registers its own font itself.
private let fontsAreReady: Bool = {
    let files = Bundle.module.urls(forResourcesWithExtension: "ttf", subdirectory: "fonts") ?? []
    for file in files {
        CTFontManagerRegisterFontsForURL(file as CFURL, .process, nil)
    }
    return true
}()

private struct ScreenKey: EnvironmentKey {
    static let defaultValue = TureviaScreen(
        theme: TureviaTheme.allCases[0],
        dark: false,
        language: nil,
        notices: TureviaNotices()
    )
}

extension EnvironmentValues {
    /// Ekranın renkleri, dili ve hazır sözleri: `@Environment(\.turevia) var turevia`.
    /// The colors, language and ready words of the screen: `@Environment(\.turevia) var turevia`.
    public internal(set) var turevia: TureviaScreen {
        get { self[ScreenKey.self] }
        set { self[ScreenKey.self] = newValue }
    }
}

/// Uygulamanın kökü: temayı, görünümü ve dili içindeki bütün parçalara verir, zemini boyar.
/// The root of the app: gives the theme, look and language to every part inside and paints the
/// ground.
///
/// Tema verilmezse ilk tema, görünüm verilmezse telefonun açık veya koyu seçimi, dil verilmezse
/// telefonun dili kullanılır. SwiftUI parçaları da aynı renkleri ve yazı tipini alır.
/// Without a theme the first theme is used, without a look the phone's light or dark choice, and
/// without a language the phone's language. SwiftUI parts get the same colors and font too.
public struct TureviaRoot<Content: View>: View {
    @Environment(\.colorScheme) private var phone
    @State private var notices = TureviaNotices()
    private let ownTheme: TureviaTheme
    private let ownLook: TureviaLook
    private let ownLanguage: Language?
    private let preferences: TureviaPreferences?
    private let content: Content

    private var theme: TureviaTheme { preferences?.theme ?? ownTheme }
    private var look: TureviaLook { preferences?.look ?? ownLook }
    private var language: Language? { preferences.map(\.language) ?? ownLanguage }

    public init(
        theme: TureviaTheme = TureviaTheme.allCases[0],
        look: TureviaLook = .system,
        language: Language? = nil,
        @ViewBuilder content: () -> Content
    ) {
        ownTheme = theme
        ownLook = look
        ownLanguage = language
        preferences = nil
        self.content = content()
    }

    /// Temayı, görünümü ve dili `preferences` verir; kullanıcının seçimi sonraki açılışta da
    /// geçerlidir.
    /// `preferences` gives the theme, look and language; the user's choice is valid at the next
    /// start too.
    public init(_ preferences: TureviaPreferences, @ViewBuilder content: () -> Content) {
        ownTheme = preferences.theme
        ownLook = preferences.look
        ownLanguage = nil
        self.preferences = preferences
        self.content = content()
    }

    private var chosen: ColorScheme? {
        switch look {
        case .system: return nil
        case .light: return .light
        case .dark: return .dark
        }
    }

    public var body: some View {
        let scheme = chosen ?? phone
        let screen = TureviaScreen(theme: theme, dark: scheme == .dark, language: language, notices: notices)
        content
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            .background(screen.colors.background)
            .overlay { NoticeCorner() }
            .foregroundStyle(screen.colors.text)
            .tint(screen.colors.accent)
            .font(screen.font())
            // Yazı olağan boyutun altına inmez.
            // Text never gets smaller than its normal size.
            .dynamicTypeSize(DynamicTypeSize.large...)
            .environment(\.turevia, screen)
            .environment(\.locale, screen.language.locale)
            .environment(\.calendar, screen.language.calendar)
            .environment(\.layoutDirection, screen.language.rightToLeft ? .rightToLeft : .leftToRight)
            .environment(\.colorScheme, scheme)
            // Saat ve pil gibi simgeler, uygulamanın seçtiği görünümde de okunur kalır.
            // Icons such as the clock and the battery stay readable in the look the app has chosen
            // too.
            .preferredColorScheme(chosen)
    }
}
