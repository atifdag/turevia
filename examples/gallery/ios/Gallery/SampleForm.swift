import SwiftUI
import Turevia

/// Bütün alan türlerini gösteren üç adımlı form.
/// The form with three steps that shows every kind of field.
struct SampleForm: View {
    @Environment(\.turevia) private var turevia
    @State private var form = TureviaForm(sampleForm)
    @State private var sent: [Detail] = []
    let texts: GalleryTexts

    var body: some View {
        TureviaCard {
            Heading(texts.form)
            TureviaFormView(
                form,
                onFiles: { files in files.forEach { imitate($0.id, .failed) } },
                onRetry: { imitate($0, .done) },
                onSave: save
            ) {
                TureviaSteps([texts.stepPerson, texts.stepWork, texts.stepSend])
                TureviaFields {
                    let fields = sampleFields(step: Int32(form.step), language: turevia.language)
                    ForEach(fields, id: \.name) { field in
                        TureviaField(
                            field.name,
                            label: field.label,
                            help: field.help,
                            unit: field.name == "level" ? "%" : nil,
                            options: named(field.options),
                            widget: widget(field.name)
                        )
                    }
                }
                HStack {
                    TureviaBack()
                    TureviaSubmit(turevia.words.save)
                }
            }
            if !sent.isEmpty {
                Text(texts.saved).foregroundStyle(turevia.colors.muted)
                TureviaSeparator()
                Heading(texts.summary)
                TureviaDetails(sent.map { (label: $0.label, value: $0.value) })
            }
        }
    }

    private func save() {
        Task { @MainActor in
            try? await Task.sleep(for: .milliseconds(800))
            form.finish(true)
            sent = sampleSummary(form: form.core, language: turevia.language)
        }
    }

    /// Sunucu yoktur; gönderme taklit edilir. İlk deneme yarıda kesilir, yeniden deneme düğmesi böyle
    /// görünür.
    /// There is no server; sending is imitated. The first try stops halfway; this is how the retry
    /// button can be seen.
    private func imitate(_ id: Int64, _ end: Sending) {
        form.change { $0.setFile(name: "papers", id: id, state: .going(percent: 40)) }
        Task { @MainActor in
            try? await Task.sleep(for: .milliseconds(800))
            form.change { $0.setFile(name: "papers", id: id, state: end) }
        }
    }

    /// Seçim alanlarının görünüşü.
    /// How the choice fields look.
    private func widget(_ name: String) -> TureviaWidget {
        switch name {
        case "contact": return .radios
        case "city", "languages": return .search
        case "teams": return .transfer
        case "news": return .switch
        default: return .auto
        }
    }
}
