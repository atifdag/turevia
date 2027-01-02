import SwiftUI

private let crashesName = "turevia-reports"
private let lastName = "turevia-last-crash"

/// Yapılamayan işin ekrandaki anlatımı: sade cümlesi, hata kodu ve “Yeniden dene” düğmesi. Sayfa
/// yüklenemediğinde içeriğin yerinde durur.
/// How work that could not be done is told on the screen: its plain sentence, the error code and a
/// “Retry” button. It stands in place of the content when a page could not be loaded.
///
/// - `text`: hazır cümlenin yerine geçer; uygulamanın kendi türünde verilir.
///   Takes the place of the ready sentence; it is given for the app's own kind.
/// - `onRetry`: işi yeniden yapar; verilmezse düğme görünmez.
///   Does the work again; if it is not given the button is not seen.
/// - `action`: başka bir düğme, örneğin “Giriş yap”.
///   Another button, for example “Sign in”.
public struct TureviaFault<Action: View>: View {
    @Environment(\.turevia) private var turevia
    private let fault: PhoneFault
    private let text: String?
    private let onRetry: (() -> Void)?
    private let action: Action

    public init(
        _ fault: PhoneFault,
        text: String? = nil,
        onRetry: (() -> Void)? = nil,
        @ViewBuilder action: () -> Action = { EmptyView() }
    ) {
        self.fault = fault
        self.text = text
        self.onRetry = onRetry
        self.action = action()
    }

    private var icon: TureviaIcon {
        switch fault.kind() {
        case "sign_in_required", "not_allowed": .lock
        case "not_found": .search
        default: .warning
        }
    }

    private var title: String { text ?? fault.text(language: turevia.language) }

    public var body: some View {
        TureviaEmpty(title, text: fault.codeLine(language: turevia.language), icon: icon) {
            if let onRetry { TureviaButton(turevia.words.retry, icon: .refresh, action: onRetry) }
            action
        }
        .onAppear { AccessibilityNotification.Announcement(title).post() }
    }
}

extension TureviaNotices {
    /// Yapılamayan işin bildirimini, hata koduyla gösterir; kullanıcı kapatana kadar kalır.
    /// Shows the notice of work that could not be done, with its error code; it stays until the user
    /// closes it.
    public func show(_ fault: PhoneFault, language: Language) {
        let lines = [fault.text(language: language), fault.codeLine(language: language)]
        show(lines.compactMap { $0 }.joined(separator: " "), tone: .danger)
    }
}

/// Telefonda oluşan hataları saklar; uygulama bekleyenleri sunucuya gönderir. Uygulamanın başında bir
/// kez kurulur.
/// Keeps the errors on the phone; the app sends the waiting ones to the server. It is set up once at
/// the start of the app.
public final class TureviaCrashes {
    private static var watching: TureviaCrashes?
    private let store: TureviaStore
    private let app: String

    /// Önceki çalışmada uygulamayı kapatan hatanın kodu; yoksa `nil`. Ekran açılınca kullanıcıya
    /// söylenebilir.
    /// The code of the error that closed the app the last time it ran; `nil` if there is none. The
    /// user can be told when the screen opens.
    public let last: String?

    /// `app`, uygulamanın adı ve sürümüdür: `shop 1.2 ios`.
    /// `app` is the name and version of the app: `shop 1.2 ios`.
    public init(app: String, store: TureviaStore = TureviaPhoneStore()) {
        self.app = app
        self.store = store
        last = store.read(lastName)
        store.write(lastName, nil)
    }

    /// Sistem kütüphanelerinin uygulamayı kapatacak hatasını, kapanmadan önce saklar. Swift'in kendi
    /// durdurmaları (`fatalError`, sınır dışı dizin) uygulamaya haber verilmeden olur; onlar telefonun
    /// çökme kayıtlarında kalır.
    /// Keeps an error of the system libraries that will close the app before it closes. Swift's own
    /// stops (`fatalError`, an index out of range) happen without telling the app; they stay in the
    /// crash records of the phone.
    public func watch() {
        Self.watching = self
        NSSetUncaughtExceptionHandler { error in
            guard let own = TureviaCrashes.watching else { return }
            let text = ([error.name.rawValue, error.reason ?? ""] + error.callStackSymbols).joined(separator: "\n")
            own.store.write(lastName, own.keep(text, place: error.callStackSymbols.first ?? ""))
        }
    }

    /// Uygulamanın yakaladığı hatayı saklar ve kullanıcıya gösterilecek kodu verir.
    /// Keeps an error the app caught and gives the code to show the user.
    public func keep(_ error: Error, file: String = #fileID, line: Int = #line) -> String {
        keep(String(reflecting: error), place: "\(file):\(line)")
    }

    private func keep(_ text: String, place: String) -> String {
        let kept = keepCrash(kept: store.read(crashesName), app: app, text: text, place: place)
        store.write(crashesName, kept.text)
        return kept.code
    }

    /// Sunucuya gönderilecek yazı; bekleyen hata yoksa `nil`.
    /// The text to send to the server; `nil` if no error is waiting.
    public func waiting() -> String? { store.read(crashesName) }

    /// Gönderilen hataları siler; bu sırada eklenenler kalır.
    /// Deletes the errors that were sent; the ones added meanwhile stay.
    public func sent(_ text: String) {
        store.write(crashesName, store.read(crashesName).flatMap { dropCrashes(kept: $0, sent: text) })
    }
}
