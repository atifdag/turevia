import SwiftUI

/// Hazır bir ekranın verisi. Kurallarını Rust'taki `core` taşır; `change` ile yapılan değişikliği
/// ekran görür.
/// The data of a ready screen. Its rules are in `core`, in Rust; the screen sees a change made with
/// `change`.
@Observable
public final class TureviaScreenData<Core> {
    @ObservationIgnored private let make: (Language) -> Core
    @ObservationIgnored private let rewrite: (Core, Language) -> Void
    @ObservationIgnored private var written = phoneLanguage()
    /// Rust'taki veri.
    /// The data in Rust.
    @ObservationIgnored public private(set) lazy var core: Core = make(written)
    private var version = 0

    /// - `make`: uygulamanın Rust paketindeki, veriyi kuran işlev; telefonun dilini alır.
    ///   The function in the app's Rust package that builds the data; it takes the language of the
    ///   phone.
    /// - `rewrite`: ekranın dili başkaysa veya değişirse uygulamanın yazılarını yeniden yazar.
    ///   Writes the app's texts again when the language of the screen is another one or changes.
    public init(_ make: @escaping (Language) -> Core, rewrite: @escaping (Core, Language) -> Void = { _, _ in }) {
        self.make = make
        self.rewrite = rewrite
    }

    /// Veriyi okur; veri değişince okuyan yer yenilenir.
    /// Reads the data; the place that reads is refreshed when the data changes.
    public func read<T>(_ ask: (Core) -> T) -> T {
        _ = version
        return ask(core)
    }

    /// Veriyi değiştirir ve ekranı yeniler.
    /// Changes the data and refreshes the screen.
    @discardableResult
    public func change<T>(_ act: (Core) -> T) -> T {
        defer { version += 1 }
        return act(core)
    }

    fileprivate func follow(_ language: Language) {
        guard language != written else { return }
        // Veri daha kurulmadıysa önce eski dilde kurulur, sonra yazıları değişir.
        // If the data is not built yet, it is built in the old language first and then its texts change.
        let core = core
        written = language
        change { _ in rewrite(core, language) }
    }
}

extension TureviaScreen {
    /// Metnin yerlerini sayı ve yazıyla doldurur.
    /// Fills the places in the text with numbers and texts.
    func filled(_ text: String, _ values: [String: TextValue]) -> String {
        fillText(text: text, language: language, values: values)
    }
}

extension View {
    /// Verinin yazılarını ekranın dilinde tutar.
    /// Keeps the texts of the data in the language of the screen.
    func follows<Core>(_ data: TureviaScreenData<Core>) -> some View { modifier(Follows(data: data)) }

    /// Görünümün yerini, değiştikçe bildirir.
    /// Tells the place of the view as it changes.
    func placed(in space: some CoordinateSpaceProtocol, _ tell: @escaping (CGRect) -> Void) -> some View {
        background(
            GeometryReader { room in
                Color.clear.onChange(of: room.frame(in: space), initial: true) { _, now in tell(now) }
            }
        )
    }

    /// Kullanıcının yazdığını, ekranın değil kendi dilinin yönünde yazar.
    /// Writes what a user wrote in the direction of its own language, not of the screen.
    func ownDirection(of text: String) -> some View { modifier(OwnDirection(text: text)) }

    /// Çerçeveli, opak zemin.
    /// An opaque ground with a border.
    func panel() -> some View { modifier(PanelGround()) }
}

private struct Follows<Core>: ViewModifier {
    @Environment(\.turevia) private var turevia
    let data: TureviaScreenData<Core>

    func body(content: Content) -> some View {
        content.onChange(of: turevia.language, initial: true) { _, now in data.follow(now) }
    }
}

private struct OwnDirection: ViewModifier {
    @Environment(\.layoutDirection) private var direction
    let text: String

    func body(content: Content) -> some View {
        content.environment(\.layoutDirection, written ?? direction)
    }

    /// Yönü ilk harf belirler; rakam ve noktalama belirlemez.
    /// The first letter sets the direction; digits and punctuation do not.
    private var written: LayoutDirection? {
        guard let letter = text.unicodeScalars.first(where: \.properties.isAlphabetic) else { return nil }
        switch letter.value {
        case 0x0590...0x08FF, 0xFB1D...0xFDFF, 0xFE70...0xFEFF: return .rightToLeft
        default: return .leftToRight
        }
    }
}

private struct PanelGround: ViewModifier {
    @Environment(\.turevia) private var turevia

    func body(content: Content) -> some View {
        let shape = RoundedRectangle(cornerRadius: TureviaSize.panelRadius)
        content
            .background(turevia.colors.surface)
            .clipShape(shape)
            .overlay(shape.strokeBorder(turevia.colors.line))
    }
}

func iconOf(_ id: String) -> TureviaIcon { TureviaIcon(rawValue: id) ?? .info }

func markTone(_ id: String) -> TureviaTone { TureviaTone(rawValue: id) ?? .plain }

/// İşin sonucunu ekran okuyucuya söyler.
/// Tells the result of the work to the screen reader.
func say(_ text: String) { AccessibilityNotification.Announcement(text).post() }
