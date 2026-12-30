import SwiftUI

/// Uygulamanın dışındaki ekranların düzeni: üstte çubuk, ortada kart, geniş ekranda yanda tanıtım
/// yazısı.
/// The layout of the screens outside the app: a bar on top, a card in the middle and, on a wide
/// screen, an introduction beside it.
///
/// - `aside`: tanıtımın başlığı ve cümlesi.
///   The heading and the sentence of the introduction.
/// - `content`: ortadaki bölüm, örneğin `TureviaSignIn`.
///   The part in the middle, for example `TureviaSignIn`.
public struct TureviaEntryScreen<Content: View, Logo: View, Tools: View>: View {
    @Environment(\.turevia) private var turevia
    private let name: String
    private let aside: (title: String, text: String)?
    private let content: Content
    private let logo: Logo
    private let tools: Tools

    public init(
        _ name: String,
        aside: (title: String, text: String)? = nil,
        @ViewBuilder content: () -> Content,
        @ViewBuilder logo: () -> Logo = { EmptyView() },
        @ViewBuilder tools: () -> Tools = { EmptyView() }
    ) {
        self.name = name
        self.aside = aside
        self.content = content()
        self.logo = logo()
        self.tools = tools()
    }

    public var body: some View {
        GeometryReader { room in
            BarFrame(name: name, top: room.safeAreaInsets.top, logo: logo, tools: tools) {
                EmptyView()
            } content: {
                HStack(spacing: 0) {
                    card
                    if let aside, room.size.width >= wideScreen {
                        introduction(aside).frame(width: room.size.width * 0.44)
                    }
                }
            }
        }
    }

    private var card: some View {
        GeometryReader { room in
            ScrollView {
                content
                    .frame(maxWidth: 416)
                    .padding(TureviaSize.gap * 2)
                    .frame(maxWidth: .infinity, minHeight: room.size.height)
            }
            .scrollBounceBehavior(.basedOnSize)
            .scrollDismissesKeyboard(.interactively)
        }
    }

    private func introduction(_ aside: (title: String, text: String)) -> some View {
        VStack(alignment: .leading, spacing: TureviaSize.gap * 2) {
            Text(aside.title)
                .font(turevia.font(headingSize, strong: true))
                .foregroundStyle(turevia.colors.accent)
            Text(aside.text)
        }
        .padding(TureviaSize.gap * 6)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
        .background(turevia.colors.selected)
    }
}

/// Giriş kartı. Formu `TureviaForm { signInForm(language: $0) }` kurar; yazılanlar `email`, `password`
/// ve `stay` adlarıyla okunur. Telefonun parola yöneticisi kutuları doldurur.
/// The sign-in card. `TureviaForm { signInForm(language: $0) }` builds the form; what was written is
/// read with the names `email`, `password` and `stay`. The password manager of the phone fills the
/// boxes.
///
/// - `error`: girişin neden olmadığı. Adresin kayıtlı olup olmadığını belli etmeyen bir cümle yazın.
///   Why signing in failed. Write a sentence that does not reveal whether the address is known.
/// - `onForgot`: verilirse “Parolamı unuttum” düğmesi çıkar.
///   If given, the “I forgot my password” button appears.
/// - `onSignUp`: verilirse kartın altında kayıt düğmesi çıkar.
///   If given, the sign-up button appears below the card.
/// - `onSignIn`: alanlar doluysa çalışır; sonuç `TureviaForm.finish` ile bildirilir.
///   Runs if the fields are filled; the result is told with `TureviaForm.finish`.
/// - `others`: başka giriş yollarının düğmeleri, örneğin kurum hesabı.
///   The buttons of other ways to sign in, for example a company account.
public struct TureviaSignIn<Others: View>: View {
    @Environment(\.turevia) private var turevia
    private let form: TureviaForm
    private let error: String?
    private let onForgot: (() -> Void)?
    private let onSignUp: (() -> Void)?
    private let onSignIn: () -> Void
    private let others: Others

    public init(
        _ form: TureviaForm,
        error: String? = nil,
        onForgot: (() -> Void)? = nil,
        onSignUp: (() -> Void)? = nil,
        onSignIn: @escaping () -> Void,
        @ViewBuilder others: () -> Others = { EmptyView() }
    ) {
        self.form = form
        self.error = error
        self.onForgot = onForgot
        self.onSignUp = onSignUp
        self.onSignIn = onSignIn
        self.others = others()
    }

    public var body: some View {
        let (words, colors) = (turevia.words, turevia.colors)
        TureviaCard(spacing: TureviaSize.gap * 2) {
            VStack(alignment: .leading, spacing: 0) {
                Text(words.signIn)
                    .font(turevia.font(headingSize, strong: true))
                    .foregroundStyle(colors.accent)
                    .accessibilityAddTraits(.isHeader)
                Text(words.signInDetail).foregroundStyle(colors.muted)
            }
            if let error { TureviaAlert(error, tone: .danger) }
            TureviaFormView(form, onSave: onSignIn) {
                TureviaField("email", label: words.email, autofill: .username)
                TureviaField("password", label: words.password)
                TureviaWrap {
                    TureviaField("stay", label: words.staySignedIn, wide: false, marked: false)
                    if let onForgot {
                        TureviaButton(words.forgotPassword, kind: .quiet, action: onForgot)
                    }
                }
                TureviaSubmit(words.signIn, wide: true)
            }
            if Others.self != EmptyView.self {
                HStack(spacing: TureviaSize.gap) {
                    TureviaSeparator()
                    Text(words.or)
                        .font(turevia.font(TureviaSize.smallText))
                        .foregroundStyle(colors.muted)
                    TureviaSeparator()
                }
                VStack(spacing: TureviaSize.gap) { others }.frame(maxWidth: .infinity)
            }
            if let onSignUp {
                TureviaWrap {
                    Text(words.noAccount).foregroundStyle(colors.muted)
                    TureviaButton(words.signUp, kind: .quiet, action: onSignUp)
                }
            }
        }
    }
}

/// Uygulama hazırlanırken görünen ekran: logo, ad ve ilerleme. Hazırlanamazsa nedeni ve “Yeniden dene”
/// düğmesi çıkar.
/// The screen seen while the app gets ready: the logo, the name and the progress. If it cannot get
/// ready, the reason and the “Try again” button appear.
///
/// - `percent`: bilinmiyorsa verilmez; çizgi hareket eder.
///   It is not given if unknown; the line moves.
/// - `error`: hazırlanamamanın nedeni.
///   The reason it could not get ready.
/// - `note`: en altta duran yazı, örneğin sürüm.
///   The text at the very bottom, for example the version.
public struct TureviaSplash<Logo: View>: View {
    @Environment(\.turevia) private var turevia
    private let name: String
    private let percent: Int?
    private let error: String?
    private let note: String?
    private let onRetry: () -> Void
    private let logo: Logo

    public init(
        _ name: String,
        percent: Int? = nil,
        error: String? = nil,
        note: String? = nil,
        onRetry: @escaping () -> Void = {},
        @ViewBuilder logo: () -> Logo = { EmptyView() }
    ) {
        self.name = name
        self.percent = percent
        self.error = error
        self.note = note
        self.onRetry = onRetry
        self.logo = logo()
    }

    public var body: some View {
        let (words, colors) = (turevia.words, turevia.colors)
        VStack(spacing: 0) {
            GeometryReader { room in
                ScrollView {
                    VStack(spacing: TureviaSize.gap * 2) {
                        logo
                        Text(name)
                            .font(turevia.font(headingSize, strong: true))
                            .foregroundStyle(colors.accent)
                            .multilineTextAlignment(.center)
                            .accessibilityAddTraits(.isHeader)
                        if let error {
                            TureviaAlert(error, tone: .danger)
                            TureviaButton(words.retry, action: onRetry)
                        } else {
                            TureviaProgress(words.loading, percent: percent)
                        }
                    }
                    .frame(maxWidth: 320)
                    .frame(maxWidth: .infinity, minHeight: room.size.height)
                }
                .scrollBounceBehavior(.basedOnSize)
            }
            if let note {
                Text(note)
                    .font(turevia.font(TureviaSize.smallText))
                    .foregroundStyle(colors.muted)
            }
        }
        .padding(TureviaSize.gap * 3)
    }
}
