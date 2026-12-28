import CoreText
import SwiftUI
import UIKit

/// Ekranın o anda kullandığı tema, renkler, dil ve hazır sözler.
public struct TureviaScreen {
    public let theme: TureviaTheme
    public let colors: TureviaColors
    public let language: Language
    /// “Kaydet” ve “Vazgeç” gibi ortak sözler, ekranın dilinde.
    public let words: Words

    init(theme: TureviaTheme, dark: Bool, language: Language?) {
        let phone = Locale.preferredLanguages.joined(separator: ",")
        let chosen = language ?? chooseLanguage(languages: phone)
        self.theme = theme
        self.language = chosen
        colors = dark ? theme.dark : theme.light
        words = Words(readyWords(language: chosen))
    }

    /// Temanın yazı tipi. Telefondaki yazı boyutu ayarıyla büyür.
    public func font(_ size: CGFloat = TureviaSize.textSize, strong: Bool = false) -> Font {
        _ = fontsAreReady
        guard let family = theme.font?.replacingOccurrences(of: " ", with: "") else {
            let scaled = UIFontMetrics(forTextStyle: .body).scaledValue(for: size)
            return .system(size: scaled, weight: strong ? .semibold : .regular)
        }
        return .custom("\(family)-\(strong ? "SemiBold" : "Regular")", size: size, relativeTo: .body)
    }
}

/// Paketteki yazı tiplerini bir kez tanıtır. Uygulamanın kendi yazı tipini uygulama tanıtır.
private let fontsAreReady: Bool = {
    let files = Bundle.module.urls(forResourcesWithExtension: "ttf", subdirectory: "fonts") ?? []
    for file in files {
        CTFontManagerRegisterFontsForURL(file as CFURL, .process, nil)
    }
    return true
}()

private struct ScreenKey: EnvironmentKey {
    static let defaultValue = TureviaScreen(theme: TureviaTheme.allCases[0], dark: false, language: nil)
}

extension EnvironmentValues {
    /// Ekranın renkleri, dili ve hazır sözleri: `@Environment(\.turevia) var turevia`.
    public internal(set) var turevia: TureviaScreen {
        get { self[ScreenKey.self] }
        set { self[ScreenKey.self] = newValue }
    }
}

/// Uygulamanın kökü: temayı, görünümü ve dili içindeki bütün parçalara verir, zemini boyar.
///
/// Tema verilmezse ilk tema, görünüm verilmezse telefonun açık veya koyu seçimi, dil verilmezse
/// telefonun dili kullanılır. SwiftUI parçaları da aynı renkleri ve yazı tipini alır.
public struct TureviaRoot<Content: View>: View {
    @Environment(\.colorScheme) private var phone
    private let theme: TureviaTheme
    private let look: TureviaLook
    private let language: Language?
    private let content: Content

    public init(
        theme: TureviaTheme = TureviaTheme.allCases[0],
        look: TureviaLook = .system,
        language: Language? = nil,
        @ViewBuilder content: () -> Content
    ) {
        self.theme = theme
        self.look = look
        self.language = language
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
        let screen = TureviaScreen(theme: theme, dark: scheme == .dark, language: language)
        content
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            .background(screen.colors.background)
            .foregroundStyle(screen.colors.text)
            .tint(screen.colors.accent)
            .font(screen.font())
            // Yazı olağan boyutun altına inmez.
            .dynamicTypeSize(DynamicTypeSize.large...)
            .environment(\.turevia, screen)
            .environment(\.locale, Locale(identifier: screen.language.id))
            .environment(\.layoutDirection, screen.language.rightToLeft ? .rightToLeft : .leftToRight)
            .environment(\.colorScheme, scheme)
            // Saat ve pil gibi simgeler, uygulamanın seçtiği görünümde de okunur kalır.
            .preferredColorScheme(chosen)
    }
}
