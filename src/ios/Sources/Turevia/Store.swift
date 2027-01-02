import SwiftUI

private let languageName = "turevia-language"
private let themeName = "turevia-theme"
private let lookName = "turevia-look"
private let draftName = "turevia-draft-"

/// Kısa adla yazı saklayan yer; tercihler, düzenler ve yarım kalan formlar burada durur. Hazırı
/// `TureviaPhoneStore`; uygulama kendininkini de verebilir. Çağrılar hemen döner; sunucuya yazan
/// bir yer, kayıtları önceden elinde tutar ve değişikliği arkada gönderir.
/// A place that keeps text under a short name; preferences, layouts and unfinished forms are here.
/// The ready one is `TureviaPhoneStore`; the app can also give its own. The calls return at once; a
/// place that writes to a server holds the records beforehand and sends a change in the background.
public protocol TureviaStore {
    /// Bu adla saklanan yazı; yoksa `nil`.
    /// The text kept under this name; `nil` if there is none.
    func read(_ name: String) -> String?

    /// Yazıyı bu adla saklar; `nil` kaydı siler.
    /// Keeps the text under this name; `nil` deletes the record.
    func write(_ name: String, _ text: String?)

    /// Saklanan bütün kayıtların adları.
    /// The names of all the records kept.
    func names() -> [String]
}

extension TureviaStore {
    /// Yarım kalan bütün formları siler. Uygulama, kullanıcı oturumu kapatınca çağırır.
    /// Deletes all the unfinished forms. The app calls it when the user signs out.
    public func removeDrafts() {
        for name in names() where name.hasPrefix(draftName) { write(name, nil) }
    }

    func readDraft(_ form: String) -> String? { read(draftName + form) }

    func writeDraft(_ form: String, _ text: String?) { write(draftName + form, text) }
}

/// Uygulamanın telefondaki ayar deposu. Kayıtlar uygulama silinene kadar kalır.
/// The settings store of the app on the phone. The records stay until the app is removed.
public struct TureviaPhoneStore: TureviaStore {
    private let settings: UserDefaults

    public init(_ settings: UserDefaults = .standard) { self.settings = settings }

    public func read(_ name: String) -> String? { settings.object(forKey: name) as? String }

    public func write(_ name: String, _ text: String?) { settings.set(text, forKey: name) }

    public func names() -> [String] { Array(settings.dictionaryRepresentation().keys) }
}

/// Kullanıcının dili, teması ve görünümü. Saklananla başlar, değişince kendiliğinden saklanır;
/// `TureviaRoot(preferences)` ile ekrana verilir.
/// The user's language, theme and look. It starts with what was kept and is kept by itself when it
/// changes; it is given to the screen with `TureviaRoot(preferences)`.
@Observable
public final class TureviaPreferences {
    @ObservationIgnored public let store: TureviaStore

    /// Seçilen tema.
    /// The chosen theme.
    public var theme: TureviaTheme { didSet { store.write(themeName, theme.id) } }

    /// Açık, koyu veya telefonun seçimi.
    /// Light, dark or the phone's choice.
    public var look: TureviaLook { didSet { store.write(lookName, look.id) } }

    /// Seçilen dil; `nil` ise telefonun dili kullanılır.
    /// The chosen language; if it is `nil` the phone's language is used.
    public var language: Language? { didSet { store.write(languageName, language?.id) } }

    /// `first`, seçim yapılmamışsa kullanılan temadır.
    /// `first` is the theme used when no choice was made.
    public init(first: TureviaTheme = TureviaTheme.allCases[0], store: TureviaStore = TureviaPhoneStore()) {
        self.store = store
        theme = store.read(themeName).flatMap(TureviaTheme.init(rawValue:)) ?? first
        look = store.read(lookName).flatMap(TureviaLook.init(rawValue:)) ?? .system
        let kept = store.read(languageName)
        language = languages().first { $0.id == kept }
    }
}
