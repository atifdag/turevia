import Foundation
import Security

/// Telefonun şifreli kasası, Anahtar Zinciri. Oturum anahtarları burada durur; `TureviaPhoneStore` yalnız tercihler
/// içindir. Kayıtlar başka telefona ve yedeğe taşınmaz. Uygulama silinse de kalabilirler; oturum kapanınca silin.
/// The encrypted vault of the phone, Keychain. Session keys are kept here; `TureviaPhoneStore` is only for
/// preferences. The records do not move to another phone or a backup. They may stay even if the app is removed;
/// delete them when the session closes.
public struct TureviaVault: Sendable {
    private let app: String

    /// `app`, kayıtların kasada altında durduğu addır ve sonradan değişmemelidir.
    /// `app` is the name the records stand under in the vault and must not change later.
    public init(_ app: String = Bundle.main.bundleIdentifier ?? "turevia") { self.app = app }

    private func query(_ name: String) -> [CFString: Any] {
        [
            kSecClass: kSecClassGenericPassword, kSecAttrService: app, kSecAttrAccount: name,
            kSecUseDataProtectionKeychain: true,
        ]
    }

    /// Kayıt yoksa veya kasa okunamazsa `nil`.
    /// `nil` if there is no such record or the vault cannot be read.
    public func read(_ name: String) -> String? {
        var found: CFTypeRef?
        let ask = query(name).merging([kSecReturnData: true]) { $1 }
        guard SecItemCopyMatching(ask as CFDictionary, &found) == errSecSuccess else { return nil }
        return (found as? Data).flatMap { String(data: $0, encoding: .utf8) }
    }

    /// Kaydı yazar, `nil` verilirse siler. Yapılamazsa `false` verir.
    /// Writes the record, or deletes it if `nil` is given. Gives `false` if it could not be done.
    @discardableResult
    public func write(_ name: String, _ text: String?) -> Bool {
        let own = query(name) as CFDictionary
        guard let text else {
            return [errSecSuccess, errSecItemNotFound].contains(SecItemDelete(own))
        }
        // Telefon açıldıktan sonra kilitliyken de okunur; arka plandaki iş oturumu yenileyebilir.
        // It can be read while the phone is locked once it has been unlocked; background work can renew the session.
        let facts: [CFString: Any] = [
            kSecValueData: Data(text.utf8),
            kSecAttrAccessible: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly,
        ]
        let changed = SecItemUpdate(own, facts as CFDictionary)
        if changed != errSecItemNotFound { return changed == errSecSuccess }
        return SecItemAdd(query(name).merging(facts) { $1 } as CFDictionary, nil) == errSecSuccess
    }
}

/// Açık oturum: anahtarları şifreli kasada tutar ve giriş anahtarını süresi dolmadan yeniler. Yenileme anahtarı bir
/// kez geçtiği için aynı anda gelen istekler tek yenilemeyi bekler. Uygulamada tek `TureviaSession` bulunur.
/// The open session: it keeps the keys in the encrypted vault and renews the access key before it ends. Since a
/// renewal key is accepted once, requests that come together wait for a single renewal. An app has one
/// `TureviaSession`.
///
/// ```swift
/// let session = TureviaSession { renewal in
///     // `/account/renew` istenir; başlıkta `x-turevia-keys` bulunur.
///     // `/account/renew` is asked for with the `x-turevia-keys` header.
///     try await server.renew(renewal)
/// }
///
/// // Girişten sonra.
/// // After signing in.
/// await session.open(keys)
///
/// // Her istekten önce; `nil` ise giriş ekranı açılır.
/// // Before every request; if it is `nil` the sign-in screen opens.
/// guard let access = try await session.access() else { return }
/// request.setValue("Bearer \(access)", forHTTPHeaderField: "Authorization")
/// ```
public actor TureviaSession {
    private let vault: TureviaVault
    private let name: String
    private let renew: @Sendable (String) async throws -> PhoneKeys?
    private var held: (access: String, due: Date, end: Date)?
    private var work: Task<String?, Error>?
    /// Giriş ve çıkış sayılır; önceki oturumun geç gelen yanıtı yenisinin yerine geçmez.
    /// Signing in and out are counted; a late answer for the session before does not replace the new one.
    private var turn = 0

    /// - `renew`: yenileme anahtarını sunucuya gönderir ve yeni anahtarları verir. Sunucu “giriş gerekli” derse
    ///   `nil` verir, sunucuya ulaşılamazsa hata atar.
    ///   Sends the renewal key to the server and gives the new keys. It gives `nil` if the server says “sign-in
    ///   required” and throws if the server cannot be reached.
    public init(
        vault: TureviaVault = TureviaVault(),
        name: String = "turevia-session",
        renew: @escaping @Sendable (String) async throws -> PhoneKeys?
    ) {
        self.vault = vault
        self.name = name
        self.renew = renew
    }

    /// Kasada bir oturum var mı? Uygulama açılırken hangi ekranın geleceğini söyler.
    /// Is there a session in the vault? It tells which screen comes when the app opens.
    public var isOpen: Bool { vault.read(name) != nil }

    /// Girişten sonra anahtarları saklar.
    /// Keeps the keys after signing in.
    public func open(_ keys: PhoneKeys) {
        turn += 1
        work = nil
        keep(keys)
    }

    /// Çıkıştan sonra anahtarları siler.
    /// Deletes the keys after signing out.
    public func close() {
        turn += 1
        work = nil
        held = nil
        vault.write(name, nil)
    }

    /// Geçerli giriş anahtarı; gerekirse önce yeniler. Oturum kapandıysa `nil`. Sunucuya ulaşılamıyorsa ve
    /// eldeki anahtarın süresi dolduysa hata atar; oturum durur.
    /// The valid access key; it is renewed first if needed. `nil` if the session was closed. It throws if the server
    /// cannot be reached and the key at hand has ended; the session stays.
    public func access() async throws -> String? {
        if let held, Date() < held.due { return held.access }
        do {
            return try await renewed()
        } catch {
            if let held, Date() < held.end { return held.access }
            throw error
        }
    }

    private func renewed() async throws -> String? {
        if let work { return try await work.value }
        guard let renewal = vault.read(name) else { return nil }
        let now = turn
        // Ayrı iş olarak sürer; isteyen ekran kapansa da yeni anahtar kaybolmaz.
        // It goes on as work of its own; the new key is not lost even if the screen that asked closes.
        let started = Task { () -> String? in
            let result: Result<PhoneKeys?, Error>
            do { result = .success(try await renew(renewal)) } catch { result = .failure(error) }
            guard now == turn else { return held?.access }
            work = nil
            guard let keys = try result.get() else {
                close()
                return nil
            }
            keep(keys)
            return keys.access
        }
        work = started
        return try await started.value
    }

    private func keep(_ keys: PhoneKeys) {
        vault.write(name, keys.renewal)
        let now = Date()
        held = (
            keys.access, now.addingTimeInterval(Double(renewAfter(left: keys.left))),
            now.addingTimeInterval(Double(keys.left))
        )
    }
}
