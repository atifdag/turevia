import SwiftUI
import Turevia

/// Kimin neyi ne zaman değiştirdiği.
/// Who changed what and when.
struct Changes: View {
    @Environment(\.turevia) private var turevia
    @State private var table = TureviaTable { changeHistory(language: $0) }

    var body: some View {
        TureviaHistory(table, today: sampleToday()) { turevia.notices.show($0) }
    }
}

/// Kurumun ayarları ve bir ayara kurumlar için sınır çizilen pencere.
/// The settings of the organization and the window where a limit is set for the tenants on a setting.
struct Rules: View {
    /// Sınırı çizilen ayar ve penceresinin formu.
    /// The setting whose limit is set and the form of its window.
    private struct Limited {
        let name: String
        let form: TureviaForm
    }

    @Environment(\.turevia) private var turevia
    @State private var rules: OrgRules
    @State private var form: TureviaForm
    @State private var version = 0
    @State private var limited: Limited?
    let texts: GalleryTexts

    init(texts: GalleryTexts) {
        let rules = OrgRules()
        _rules = State(initialValue: rules)
        _form = State(initialValue: TureviaForm { rules.form(language: $0) })
        self.texts = texts
    }

    var body: some View {
        // Sayaç değişince bölümler yeniden okunur.
        // The parts are read again when the counter changes.
        let _ = version
        let (words, language) = (turevia.words, turevia.language)
        let title = limited.map { rules.title(language: language, name: $0.name) } ?? ""
        TureviaSettings(
            form, parts: rules.parts(language: language),
            onBack: { name in
                form.change { rules.back(form: $0, name: name) }
                version += 1
            },
            onLimit: { limit($0) },
            onSave: {
                form.change { rules.save(form: $0) }
                form.finish(true)
                saved()
            }
        )
        .tureviaDialog(
            "\(words.tenantLimit): \(title)",
            isPresented: Binding(get: { limited != nil }, set: { if !$0 { limited = nil } })
        ) {
            if let limited { fields(limited) }
        }
    }

    private func limit(_ name: String) {
        let (rules, now) = (rules, turevia.language)
        // Düğme yalnız sınır çizilebilen ayarda görünür; form her zaman vardır.
        // The button is seen only in a setting that can have a limit; there is always a form.
        guard let first = rules.limitForm(language: now, name: name) else { return }
        limited = Limited(name: name, form: TureviaForm { _ in first })
    }

    private func fields(_ limited: Limited) -> some View {
        TureviaFormView(limited.form, onSave: {
            rules.limit(form: limited.form.core, name: limited.name)
            limited.form.finish(true)
            self.limited = nil
            saved()
        }) {
            TureviaFields {
                ForEach(rules.limitFields(language: turevia.language, name: limited.name), id: \.name) { field in
                    TureviaField(field.name, label: field.label, options: named(field.options), marked: false)
                }
            }
            TureviaSubmit(turevia.words.save)
        }
    }

    private func saved() {
        version += 1
        turevia.notices.show(texts.noticeSaved)
    }
}
