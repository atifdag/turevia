import SwiftUI

/// Giriş kartlarının ortak düzeni: başlık, açıklama, uyarı ve ortadaki bölüm.
/// The shared layout of the entry cards: the heading, the explanation, the warning and the part in the middle.
private struct EntryCard<Content: View>: View {
    @Environment(\.turevia) private var turevia
    let title: String
    var detail = ""
    var error: String?
    var sent: String?
    var onSignIn: (text: String, action: () -> Void)?
    @ViewBuilder let content: Content

    var body: some View {
        let (words, colors) = (turevia.words, turevia.colors)
        TureviaCard(spacing: TureviaSize.gap * 2) {
            VStack(alignment: .leading, spacing: 0) {
                Text(title)
                    .font(turevia.font(headingSize, strong: true))
                    .foregroundStyle(colors.accent)
                    .accessibilityAddTraits(.isHeader)
                if !detail.isEmpty { Text(detail).foregroundStyle(colors.muted) }
            }
            if let error {
                TureviaAlert(error, tone: .danger)
            } else if let sent {
                TureviaAlert(sent, tone: .info)
            }
            content
            if let onSignIn {
                TureviaWrap {
                    if !onSignIn.text.isEmpty { Text(onSignIn.text).foregroundStyle(colors.muted) }
                    TureviaButton(words.signIn, kind: .quiet, action: onSignIn.action)
                }
            }
        }
    }
}

/// Girişin ikinci adımı: doğrulama kodunu soran kart. Formu `TureviaForm { codeForm(language: $0) }` kurar; kod
/// `code` adıyla okunur. SMS ile gelen kodu telefon kendisi önerir.
/// The second step of signing in: the card that asks for the verification code.
/// `TureviaForm { codeForm(language: $0) }` builds the form; the code is read with the name `code`. The phone itself
/// suggests a code that came by SMS.
///
/// - `ways`: kişinin kullanabileceği yollar; ilki açık gelir.
///   The ways the person can use; the first one is open at the start.
/// - `sent`: kod gönderildi mi? Öyleyse kartta yazar.
///   Was the code sent? If so it is written on the card.
/// - `onSend`: kodun SMS veya e-postayla gönderilmesi isteğini alır; ilk yol böyleyse kart açılınca da çalışır.
///   Takes the request to send the code by SMS or email; if the first way is one of these it runs when the card
///   opens too.
/// - `onSubmit`: kod yazılınca çalışır ve yolu alır; sonuç `TureviaForm.finish` ile bildirilir.
///   Runs when the code is written and takes the way; the result is told with `TureviaForm.finish`.
public struct TureviaCodeCard: View {
    @Environment(\.turevia) private var turevia
    @State private var way: CodeWay
    @State private var asked = false
    private let form: TureviaForm
    private let ways: [CodeWay]
    private let sent: Bool
    private let error: String?
    private let onSignIn: (() -> Void)?
    private let onSend: (CodeWay) -> Void
    private let onSubmit: (CodeWay) -> Void

    public init(
        _ form: TureviaForm,
        ways: [CodeWay],
        sent: Bool = false,
        error: String? = nil,
        onSignIn: (() -> Void)? = nil,
        onSend: @escaping (CodeWay) -> Void,
        onSubmit: @escaping (CodeWay) -> Void
    ) {
        _way = State(initialValue: ways.first ?? .app)
        self.form = form
        self.ways = ways
        self.sent = sent
        self.error = error
        self.onSignIn = onSignIn
        self.onSend = onSend
        self.onSubmit = onSubmit
    }

    public var body: some View {
        let words = turevia.words
        let now = facts(way)
        EntryCard(
            title: words.secondStep, detail: now.detail, error: error,
            sent: sent && now.isSent ? words.codeSent : nil, onSignIn: onSignIn.map { ("", $0) }
        ) {
            TureviaFormView(form, onSave: { onSubmit(way) }) {
                TureviaField("code", label: words.oneTimeCode)
                TureviaSubmit(words.verify, wide: true)
            }
            TureviaWrap {
                if now.isSent {
                    TureviaButton(words.sendCodeAgain, kind: .quiet, icon: .refresh) { onSend(way) }
                }
                ForEach(ways.filter { $0 != way }, id: \.self) { other in
                    TureviaButton(facts(other).switch, kind: .quiet) {
                        way = other
                        if facts(other).isSent { onSend(other) }
                    }
                }
            }
        }
        .onAppear {
            // Ekran yeniden görünürse kod ikinci kez istenmez.
            // The code is not asked for a second time if the screen is seen again.
            if !asked && now.isSent { onSend(way) }
            asked = true
        }
    }

    private func facts(_ way: CodeWay) -> CodeWayFacts { codeWayFacts(language: turevia.language, way: way) }
}

/// Kişinin hangi kurumla devam edeceğini soran kart.
/// The card that asks which organization the person continues with.
///
/// - `onChoose`: seçilen kurumun numarasını alır.
///   Takes the number of the chosen organization.
public struct TureviaTenantChoice: View {
    @Environment(\.turevia) private var turevia
    private let tenants: [PhoneTenant]
    private let isSending: Bool
    private let error: String?
    private let onChoose: (String) -> Void

    public init(
        _ tenants: [PhoneTenant],
        isSending: Bool = false,
        error: String? = nil,
        onChoose: @escaping (String) -> Void
    ) {
        self.tenants = tenants
        self.isSending = isSending
        self.error = error
        self.onChoose = onChoose
    }

    public var body: some View {
        let words = turevia.words
        EntryCard(title: words.chooseTenant, detail: words.chooseTenantDetail, error: error) {
            VStack(spacing: TureviaSize.gap) {
                ForEach(tenants, id: \.id) { one in
                    TureviaButton(one.name, icon: .building, wide: true) { onChoose(one.id) }
                }
            }
            .disabled(isSending)
        }
    }
}

/// Yazının karekodu. Zemini her temada beyazdır; telefonlar koyu zemindeki kodu okuyamayabilir.
/// The QR code of a text. Its ground is white in every theme; phones may not read a code on a dark ground.
///
/// - `label`: ekran okuyucunun söylediği ad.
///   The name a screen reader says.
public struct TureviaQrCode: View {
    private let squares: QrSquares?
    private let label: String

    public init(_ text: String, label: String) {
        squares = qrSquares(text: text)
        self.label = label
    }

    public var body: some View {
        Canvas { canvas, size in
            guard let squares else { return }
            let count = Int(squares.size)
            let side = size.width / CGFloat(count + 8)
            var path = Path()
            for (at, dark) in squares.dark.enumerated() where dark {
                let (x, y) = (CGFloat(at % count + 4), CGFloat(at / count + 4))
                path.addRect(CGRect(x: x * side, y: y * side, width: side, height: side))
            }
            // Kenarlar yumuşatılırsa kareler arasında açık çizgiler kalır.
            // If the edges were smoothed, light lines would stay between the squares.
            canvas.fill(path, with: .color(.black), style: FillStyle(antialiased: false))
        }
        .frame(width: 208, height: 208)
        .background(.white)
        .environment(\.layoutDirection, .leftToRight)
        .accessibilityElement()
        .accessibilityAddTraits(.isImage)
        .accessibilityLabel(label)
    }
}

/// Doğrulama uygulamasını kuran kart: karekod, kopyalanacak anahtar ve ilk kod. Formu
/// `TureviaForm { codeForm(language: $0) }` kurar.
/// The card that sets up the authenticator app: the QR code, the key to be copied and the first code.
/// `TureviaForm { codeForm(language: $0) }` builds the form.
///
/// - `link`, `key`: sunucunun verdiği kurulum bağlantısı ve anahtarı.
///   The setup link and the key given by the server.
public struct TureviaAuthenticatorSetup: View {
    @Environment(\.turevia) private var turevia
    private let form: TureviaForm
    private let link: String
    private let key: String
    private let error: String?
    private let onSubmit: () -> Void

    public init(
        _ form: TureviaForm,
        link: String,
        key: String,
        error: String? = nil,
        onSubmit: @escaping () -> Void
    ) {
        self.form = form
        self.link = link
        self.key = key
        self.error = error
        self.onSubmit = onSubmit
    }

    public var body: some View {
        let words = turevia.words
        EntryCard(title: words.setUpApp, detail: words.setUpAppDetail, error: error) {
            TureviaQrCode(link, label: words.qrCode).frame(maxWidth: .infinity)
            HStack(spacing: TureviaSize.gap) {
                VStack(alignment: .leading, spacing: 0) {
                    Text(words.setupKey)
                        .font(turevia.font(TureviaSize.smallText))
                        .foregroundStyle(turevia.colors.muted)
                    Text(spacedKey(key: key))
                        .font(.system(.callout, design: .monospaced))
                        .environment(\.layoutDirection, .leftToRight)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                TureviaIconButton(.copy, label: words.copy) { UIPasteboard.general.string = key }
            }
            TureviaFormView(form, onSave: onSubmit) {
                TureviaField("code", label: words.oneTimeCode)
                TureviaSubmit(words.verify, wide: true)
            }
        }
    }
}

/// Parola yenileme bağlantısı isteyen kart. Formu `TureviaForm { resetForm(language: $0) }` kurar; adres `email`
/// adıyla okunur.
/// The card that asks for a link to reset the password. `TureviaForm { resetForm(language: $0) }` builds the form;
/// the address is read with the name `email`.
///
/// - `sent`: istek gönderildiyse formun yerine bunu söyleyen yazı gelir. Adres kayıtlı olmasa da aynı yazı görünür.
///   If the request was sent, a text that says so takes the place of the form. The same text is seen even if the
///   address is not known.
public struct TureviaResetCard: View {
    @Environment(\.turevia) private var turevia
    private let form: TureviaForm
    private let sent: Bool
    private let error: String?
    private let onSignIn: () -> Void
    private let onSubmit: () -> Void

    public init(
        _ form: TureviaForm,
        sent: Bool = false,
        error: String? = nil,
        onSignIn: @escaping () -> Void,
        onSubmit: @escaping () -> Void
    ) {
        self.form = form
        self.sent = sent
        self.error = error
        self.onSignIn = onSignIn
        self.onSubmit = onSubmit
    }

    public var body: some View {
        let words = turevia.words
        EntryCard(
            title: words.resetPassword, detail: sent ? "" : words.resetDetail, error: error,
            sent: sent ? words.resetSent : nil, onSignIn: (words.rememberedPassword, onSignIn)
        ) {
            if !sent {
                TureviaFormView(form, onSave: onSubmit) {
                    TureviaField("email", label: words.email, autofill: .username)
                    TureviaSubmit(words.sendLink, wide: true)
                }
            }
        }
    }
}

/// E-postadaki bağlantıdan gelen kişinin yeni parolasını yazdığı kart. Formu
/// `TureviaForm { newPasswordForm(language: $0) }` kurar; parola `password` adıyla okunur.
/// The card where a person who came from the link in an email writes the new password.
/// `TureviaForm { newPasswordForm(language: $0) }` builds the form; the password is read with the name `password`.
public struct TureviaNewPasswordCard: View {
    @Environment(\.turevia) private var turevia
    private let form: TureviaForm
    private let error: String?
    private let onSignIn: () -> Void
    private let onSubmit: () -> Void

    public init(
        _ form: TureviaForm,
        error: String? = nil,
        onSignIn: @escaping () -> Void,
        onSubmit: @escaping () -> Void
    ) {
        self.form = form
        self.error = error
        self.onSignIn = onSignIn
        self.onSubmit = onSubmit
    }

    public var body: some View {
        let words = turevia.words
        EntryCard(
            title: words.newPassword, detail: words.newPasswordDetail, error: error,
            onSignIn: (words.rememberedPassword, onSignIn)
        ) {
            TureviaFormView(form, onSave: onSubmit) {
                TureviaField(
                    "password", label: words.newPassword, help: passwordHelp(language: turevia.language),
                    autofill: .newPassword)
                TureviaSubmit(words.save, wide: true)
            }
        }
    }
}

/// Davet bağlantısından gelen kişinin kartı. Formu
/// `TureviaForm { invitationForm(language: $0, hasAccount: …) }` kurar; hesabı olan yalnız kabul eder, olmayanın
/// yazdıkları `name` ve `password` adlarıyla okunur.
/// The card of a person who came from an invitation link.
/// `TureviaForm { invitationForm(language: $0, hasAccount: …) }` builds the form; a person who has an account only
/// accepts, and what the others wrote is read with the names `name` and `password`.
public struct TureviaInvitationCard: View {
    @Environment(\.turevia) private var turevia
    private let form: TureviaForm
    private let email: String
    private let tenant: String?
    private let hasAccount: Bool
    private let error: String?
    private let onSubmit: () -> Void

    public init(
        _ form: TureviaForm,
        email: String,
        tenant: String? = nil,
        hasAccount: Bool = false,
        error: String? = nil,
        onSubmit: @escaping () -> Void
    ) {
        self.form = form
        self.email = email
        self.tenant = tenant
        self.hasAccount = hasAccount
        self.error = error
        self.onSubmit = onSubmit
    }

    public var body: some View {
        let (words, language) = (turevia.words, turevia.language)
        let detail = invitationDetail(language: language, tenant: tenant, hasAccount: hasAccount)
        EntryCard(title: words.acceptInvite, detail: detail, error: error) {
            HStack(spacing: TureviaSize.gap) {
                TureviaSymbol(.mail).foregroundStyle(turevia.colors.muted)
                Text(email)
            }
            .accessibilityElement(children: .combine)
            TureviaFormView(form, onSave: onSubmit) {
                if !hasAccount {
                    TureviaField("name", label: words.fullName, autofill: .name)
                    TureviaField(
                        "password", label: words.password, help: passwordHelp(language: language),
                        autofill: .newPassword)
                }
                TureviaSubmit(words.acceptInvite, wide: true)
            }
        }
    }
}

/// Kişinin girdiği cihazlar. Tanımadığı cihazı tek tek veya hepsini birden çıkarır.
/// The devices the person is signed in on. One that is not recognized is signed out alone, or all at once.
///
/// - `sessions`: sunucunun `/account/sessions` yanıtı, `readOpenSessions` ile okunur.
///   The response of the server to `/account/sessions`, read with `readOpenSessions`.
/// - `onClose`: kapatılacak oturumun numarasını alır.
///   Takes the number of the session to close.
public struct TureviaDevices: View {
    @Environment(\.turevia) private var turevia
    private let sessions: [PhoneSession]
    private let isSending: Bool
    private let onClose: (String) -> Void
    private let onCloseOthers: () -> Void

    public init(
        _ sessions: [PhoneSession],
        isSending: Bool = false,
        onClose: @escaping (String) -> Void,
        onCloseOthers: @escaping () -> Void
    ) {
        self.sessions = sessions
        self.isSending = isSending
        self.onClose = onClose
        self.onCloseOthers = onCloseOthers
    }

    public var body: some View {
        let words = turevia.words
        TureviaCard {
            Text(words.openSessions)
                .font(turevia.font(TureviaSize.title, strong: true))
                .accessibilityAddTraits(.isHeader)
            ForEach(Array(sessions.enumerated()), id: \.element.id) { at, session in
                if at > 0 { TureviaSeparator() }
                line(session)
            }
            if sessions.contains(where: { !$0.isOwn }) {
                TureviaButton(words.closeOtherSessions, icon: .signOut, action: onCloseOthers)
            }
        }
        .disabled(isSending)
    }

    private func line(_ session: PhoneSession) -> some View {
        let at = Date(timeIntervalSince1970: Double(session.seen) / 1000)
        let offset = Int32(TimeZone.current.secondsFromGMT(for: at) / 60)
        let row = deviceRow(language: turevia.language, session: session, offset: offset)
        return HStack(spacing: TureviaSize.gap * 1.5) {
            TureviaSymbol(row.isPhone ? .phone : .computer).foregroundStyle(turevia.colors.muted)
            VStack(alignment: .leading, spacing: 0) {
                Text(row.title).fontWeight(.semibold)
                Group {
                    if !session.address.isEmpty { Text(session.address) }
                    if let lastUsed = row.lastUsed { Text(lastUsed) }
                }
                .font(turevia.font(TureviaSize.smallText))
                .foregroundStyle(turevia.colors.muted)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .accessibilityElement(children: .combine)
            if session.isOwn {
                TureviaBadge(turevia.words.thisDevice, active: true)
            } else {
                TureviaIconButton(.signOut, label: row.close) { onClose(session.id) }
            }
        }
    }
}
