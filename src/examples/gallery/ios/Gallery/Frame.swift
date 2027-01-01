import SwiftUI
import Turevia

/// Örnek uygulamanın logosu.
/// The logo of the example app.
struct Logo: View {
    @Environment(\.turevia) private var turevia
    var side: CGFloat = 32

    var body: some View {
        let (ground, ink) = (turevia.colors.accent, turevia.colors.onAccent)
        let shape = RoundedRectangle(cornerRadius: side / 4)
        let one = side / 32
        shape
            .fill(ground)
            .strokeBorder(ink.opacity(0.35), lineWidth: one)
            .overlay {
                Path { letter in
                    letter.move(to: CGPoint(x: 9 * one, y: 11 * one))
                    letter.addLine(to: CGPoint(x: 23 * one, y: 11 * one))
                    letter.move(to: CGPoint(x: 16 * one, y: 11 * one))
                    letter.addLine(to: CGPoint(x: 16 * one, y: 22 * one))
                }
                .stroke(ink, style: StrokeStyle(lineWidth: 3.5 * one, lineCap: .round))
            }
            .frame(width: side, height: side)
    }
}

/// Dil, görünüm ve tema menüleri.
/// The menus of the language, the look and the theme.
struct ChoiceMenus: View {
    @Environment(\.turevia) private var turevia
    let choices: Choices

    var body: some View {
        TureviaLanguageMenu(named(languageChoices())) { choices.language = $0 }
        TureviaLookMenu(look: choices.$look, theme: choices.$theme, themes: themes(turevia.language))
    }
}

private func themes(_ language: Language) -> [(value: TureviaTheme, name: String)] {
    themeChoices(language: language).compactMap { one in
        TureviaTheme(rawValue: one.id).map { (value: $0, name: one.name) }
    }
}

/// Menüler, ikili düğme, basılı tutunca açılan menü ve açılıp kapanan bölüm.
/// The menus, the split button, the menu that opens on a long press and the section that opens and
/// closes.
struct Menus: View {
    @Environment(\.turevia) private var turevia
    @State private var chosen = ""
    let texts: GalleryTexts

    var body: some View {
        let (words, colors) = (turevia.words, turevia.colors)
        let items = [
            TureviaMenuItem(words.open, icon: .folder) { chosen = words.open },
            TureviaMenuItem(words.edit, icon: .edit) { chosen = words.edit },
            TureviaMenuItem(words.copy, icon: .copy) { chosen = words.copy },
            TureviaMenuItem(words.upload, icon: .upload, enabled: false) {},
            TureviaMenuItem(words.delete, icon: .delete, danger: true, separated: true) { chosen = words.delete },
        ]
        TureviaWrap {
            TureviaMenuButton(words.options, items: items, icon: .more)
            TureviaSplitButton(words.save, items: items, icon: .save) { chosen = words.save }
            Text(chosen).foregroundStyle(colors.muted)
        }
        TureviaContextMenu(items) {
            TureviaCard {
                Text(texts.rightClick)
                    .foregroundStyle(colors.muted)
                    .padding(.vertical, TureviaSize.gap * 6)
                    .frame(maxWidth: .infinity)
            }
        }
        TureviaCollapse(texts.moreAbout) { Text(texts.about) }
    }
}

/// Seçilir seçilmez uygulanan ayarlar ve uygulama hakkında bilgi.
/// Settings that are applied as soon as they are chosen, and information about the app.
struct Settings: View {
    @Environment(\.turevia) private var turevia
    @State private var tab = 0
    let texts: GalleryTexts
    let choices: Choices

    var body: some View {
        let words = turevia.words
        let tabs = [(value: 0, name: words.general), (value: 1, name: words.about)]
        TureviaTabs(words.settings, tabs: tabs, selection: $tab) {
            if tab == 0 { general(words, turevia.language) } else { about }
        }
    }

    private func general(_ words: Words, _ now: Language) -> some View {
        TureviaSettingsCard {
            TureviaSetting(words.look, help: texts.lookHelp) {
                TureviaSegments(
                    words.look,
                    options: named(lookChoices(language: now)),
                    selection: Binding(
                        get: { choices.look.id },
                        set: { choices.look = TureviaLook(rawValue: $0) ?? choices.look }
                    )
                )
            }
            TureviaSetting(words.theme, help: texts.themeHelp) {
                TureviaSegments(words.theme, options: themes(now), selection: choices.$theme)
            }
            TureviaSetting(words.language, help: texts.languageHelp) {
                TureviaSegments(
                    words.language,
                    options: named(languageChoices()),
                    selection: Binding(get: { now.id }, set: { choices.language = $0 })
                )
            }
        }
    }

    private var about: some View {
        TureviaAbout(
            texts.title,
            copyright: "© 2026 Atıf DAĞ",
            licenses: [(title: "Turevia, MIT", text: licenseText())]
        ) { Logo(side: 72) }
    }
}

/// Giriş ekranı. Sunucunun yanıtı taklittir; “yanlış” parolası girişi durdurur.
/// The sign-in screen. The answer of the server is imitated; the Turkish word for “wrong” as the
/// password stops the sign-in.
struct SignIn: View {
    @State private var form = TureviaForm { signInForm(language: $0) }
    @State private var wrong = false
    let texts: GalleryTexts
    let choices: Choices
    let enter: () -> Void

    var body: some View {
        TureviaEntryScreen(texts.title, aside: (title: texts.slogan, text: texts.sloganDetail)) {
            TureviaSignIn(form, error: wrong ? texts.signInFailed : nil, onSignIn: send) {
                TureviaButton(texts.companyAccount, icon: .user, action: enter)
            }
        } logo: {
            Logo()
        } tools: {
            ChoiceMenus(choices: choices)
        }
    }

    private func send() {
        wrong = false
        Task { @MainActor in
            try? await Task.sleep(for: .milliseconds(800))
            wrong = form.read { $0.field(name: "password").text } == "yanlış"
            form.finish(!wrong)
            if !wrong { enter() }
        }
    }
}

/// Açılış ekranı. İlk deneme bağlanamaz, “Yeniden dene” uygulamayı açar.
/// The starting screen. The first try cannot connect, “Try again” opens the app.
struct Splash: View {
    @State private var failed = false
    let texts: GalleryTexts
    let enter: () -> Void

    var body: some View {
        TureviaSplash(
            texts.title, error: failed ? texts.splashFailed : nil, note: "0.1.1", onRetry: enter
        ) { Logo(side: 72) }
        .task {
            try? await Task.sleep(for: .milliseconds(1500))
            failed = true
        }
    }
}
