import SwiftUI
import Turevia

@main
struct GalleryApp: App {
    // Seçilenler telefonda saklanır; kullanıcı seçene kadar telefonun dili kullanılır.
    // The choices are kept on the phone; the phone's language is used until the user chooses one.
    @State private var chosen = TureviaPreferences(first: .plain)

    var body: some Scene {
        WindowGroup {
            TureviaRoot(chosen) {
                GalleryScreen(
                    language: Binding(
                        get: { chosen.language?.id },
                        set: { chosen.language = $0.map { chooseLanguage(languages: $0) } }
                    ),
                    theme: $chosen.theme,
                    look: $chosen.look
                )
            }
        }
    }
}

/// Kullanıcının seçtikleri.
/// What the user has chosen.
struct Choices {
    @Binding var language: String?
    @Binding var theme: TureviaTheme
    @Binding var look: TureviaLook
}

struct GalleryScreen: View {
    @Environment(\.turevia) private var turevia
    @State private var page = "overview"
    @Binding var language: String?
    @Binding var theme: TureviaTheme
    @Binding var look: TureviaLook

    var body: some View {
        let texts = GalleryTexts(galleryTexts(language: turevia.language))
        let choices = Choices(language: $language, theme: $theme, look: $look)
        switch page {
        case "sign-in": SignIn(texts: texts, choices: choices) { page = "overview" }
        case "splash": Splash(texts: texts) { page = "overview" }
        default: framed(texts, choices)
        }
    }

    private func framed(_ texts: GalleryTexts, _ choices: Choices) -> some View {
        let words = turevia.words
        let items = [
            NavItem(id: "overview", label: texts.board),
            NavItem(
                id: "components", label: texts.components,
                items: [
                    NavItem(id: "parts", label: texts.parts),
                    NavItem(id: "form", label: texts.form),
                    NavItem(id: "data", label: texts.data),
                    NavItem(id: "frame", label: texts.frame),
                ]),
            NavItem(
                id: "screens", label: texts.screens,
                items: [
                    NavItem(id: "work", label: texts.work),
                    NavItem(id: "calendar", label: texts.calendar),
                    NavItem(id: "stream", label: texts.stream),
                    NavItem(id: "flows", label: texts.flows),
                    NavItem(id: "chat", label: texts.chat),
                    NavItem(id: "mail", label: texts.mail),
                    NavItem(id: "notes", label: words.notes),
                    NavItem(id: "cards", label: texts.cards),
                    NavItem(id: "sign-in", label: words.signIn),
                    NavItem(id: "splash", label: texts.splash),
                ]),
        ]
        let settings = NavItem(id: "settings", label: words.settings)
        let icons: [String: TureviaIcon] = [
            "overview": .home, "components": .columns, "screens": .file, "settings": .settings,
        ]
        let places = items.flatMap { [$0] + $0.items } + [settings]
        return TureviaApp(
            texts.title, items: items, current: $page, pinned: [settings], icon: { icons[$0] ?? .home },
            fixed: ["chat", "mail"]
        ) { id in
            TureviaPageHeader(places.first { $0.id == id }?.label ?? "")
            switch id {
            case "parts": Parts(texts: texts)
            case "form": SampleForm(texts: texts)
            case "data": Records(texts: texts)
            case "frame": Menus(texts: texts)
            case "work", "calendar", "stream", "flows", "chat", "mail", "notes", "cards":
                Screens(id: id, texts: texts)
            case "settings": Settings(texts: texts, choices: choices)
            default: Charts()
            }
        } logo: {
            Logo()
        } tools: {
            ChoiceMenus(choices: choices)
            TureviaPersonMenu(
                "Ada Brook",
                items: [
                    .heading("Ada Brook", detail: "ada@example.com"),
                    TureviaMenuItem(words.settings, icon: .settings) { page = "settings" },
                    TureviaMenuItem(words.signOut, icon: .signOut, separated: true) { page = "sign-in" },
                ])
        }
    }
}

private struct Parts: View {
    @State private var tab = 0
    let texts: GalleryTexts

    var body: some View {
        let tabs = [(0, texts.buttons), (1, texts.feedback), (2, texts.icons), (3, texts.people)]
        TureviaTabs(texts.parts, tabs: tabs.map { (value: $0.0, name: $0.1) }, selection: $tab) {
            switch tab {
            case 0: Buttons(texts: texts)
            case 1: Feedback(texts: texts)
            case 2: TureviaWrap { ForEach(TureviaIcon.allCases) { TureviaSymbol($0) } }
            default: People(texts: texts)
            }
        }
    }
}

private struct Records: View {
    @State private var tab = 0
    let texts: GalleryTexts

    var body: some View {
        let tabs = [
            (0, texts.customers), (1, texts.prices), (2, texts.documents), (3, texts.largeList),
            (4, texts.streamChanges), (5, texts.orgSettings), (6, texts.entrySteps),
        ]
        TureviaTabs(texts.data, tabs: tabs.map { (value: $0.0, name: $0.1) }, selection: $tab) {
            switch tab {
            case 0: Customers(texts: texts)
            case 1: Prices(texts: texts)
            case 2: Documents(texts: texts)
            case 3: LargeList(texts: texts)
            case 4: Changes()
            case 5: Rules(texts: texts)
            default: Steps(texts: texts)
            }
        }
    }
}

func named(_ choices: [Choice]) -> [(value: String, name: String)] {
    choices.map { (value: $0.id, name: $0.name) }
}

private struct Buttons: View {
    @Environment(\.turevia) private var turevia
    @State private var busy = false
    @State private var count: Int64 = 0
    let texts: GalleryTexts

    var body: some View {
        let words = turevia.words
        VStack(alignment: .leading, spacing: TureviaSize.gap) {
            TureviaWrap {
                TureviaButton(words.save, kind: .primary, icon: .save, busy: busy) { count += 1 }
                TureviaButton(words.cancel) { count += 1 }
                TureviaButton(words.details, kind: .quiet, tip: texts.detailsTip) { count += 1 }
                TureviaButton(words.delete, kind: .danger, icon: .delete) { count += 1 }
                TureviaButton(texts.disabled) { count += 1 }.disabled(true)
                TureviaIconButton(.refresh, label: texts.wait) { busy.toggle() }
            }
            let values = ["count": TextValue.number(number: count)]
            Text(fillText(text: texts.pressed, language: turevia.language, values: values))
                .foregroundStyle(turevia.colors.muted)
        }
    }
}

private struct People: View {
    @Environment(\.turevia) private var turevia
    let texts: GalleryTexts

    var body: some View {
        VStack(alignment: .leading, spacing: TureviaSize.gap) {
            ForEach(people(language: turevia.language), id: \.name) { person in
                HStack {
                    Text(person.name)
                    Spacer()
                    Text(person.amount)
                }
            }
            TureviaSeparator()
            Text(texts.about).foregroundStyle(turevia.colors.muted)
        }
    }
}

struct Heading: View {
    @Environment(\.turevia) private var turevia
    private let text: String
    private let size: CGFloat

    init(_ text: String, size: CGFloat = TureviaSize.textSize) {
        self.text = text
        self.size = size
    }

    var body: some View {
        Text(text)
            .font(turevia.font(size, strong: true))
            .accessibilityAddTraits(.isHeader)
    }
}
