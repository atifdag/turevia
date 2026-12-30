import SwiftUI
import Turevia

@main
struct GalleryApp: App {
    // Kullanıcı seçene kadar telefonun dili kullanılır.
    // The phone's language is used until the user chooses one.
    @State private var language: String?
    @State private var theme = TureviaTheme.turevia
    @State private var look = TureviaLook.system

    var body: some Scene {
        WindowGroup {
            TureviaRoot(
                theme: theme,
                look: look,
                language: language.map { chooseLanguage(languages: $0) }
            ) {
                GalleryScreen(language: $language, theme: $theme, look: $look)
            }
        }
    }
}

struct GalleryScreen: View {
    @Environment(\.turevia) private var turevia
    @Binding var language: String?
    @Binding var theme: TureviaTheme
    @Binding var look: TureviaLook

    var body: some View {
        let now = turevia.language
        let words = turevia.words
        let texts = GalleryTexts(galleryTexts(language: now))
        TureviaScroll(texts.title, spacing: TureviaSize.gap * 2) {
            Group {
                Heading(texts.title, size: TureviaSize.title)
                TureviaCard(spacing: TureviaSize.gap * 2) {
                    TureviaSegments(
                        words.language,
                        options: named(languageChoices()),
                        selection: Binding(get: { now.id }, set: { language = $0 })
                    )
                    TureviaSegments(
                        words.theme,
                        options: named(themeChoices(language: now)),
                        selection: Binding(
                            get: { theme.id },
                            set: { theme = TureviaTheme(rawValue: $0) ?? theme }
                        )
                    )
                    TureviaSegments(
                        words.look,
                        options: named(lookChoices(language: now)),
                        selection: Binding(
                            get: { look.id },
                            set: { look = TureviaLook(rawValue: $0) ?? look }
                        )
                    )
                }
                Buttons(texts: texts)
                TureviaCard {
                    Heading(texts.icons)
                    TureviaWrap {
                        ForEach(TureviaIcon.allCases) { TureviaSymbol($0) }
                    }
                }
                SampleForm(texts: texts)
                Feedback(texts: texts)
                Charts()
                Customers(texts: texts)
                Prices(texts: texts)
                Documents(texts: texts)
                People(texts: texts)
            }
            .padding(.horizontal, TureviaSize.gap * 2)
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
        TureviaCard {
            Heading(texts.buttons)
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
        TureviaCard {
            Heading(texts.people)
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
