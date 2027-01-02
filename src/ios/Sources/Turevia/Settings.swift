import SwiftUI

/// Uygulamanın ayar ekranı: bölümlere ayrılmış ayarlar, her değerin nereden geldiği, kendi değerini
/// bırakma düğmesi ve sistem yöneticisi için sınır düğmesi. Değerler “Kaydet” ile birlikte gönderilir.
/// The settings screen of an app: settings in parts, where each value comes from, a button that lets go
/// of the own value and a limit button for the system administrator. The values are sent together with
/// “Save”.
///
/// - `parts`: uygulamanın Rust paketinden gelen, `setting_parts` ile hazırlanan bölümler.
///   The parts that come from the app's Rust package, prepared with `setting_parts`.
/// - `onBack`: kendi değerini bırakma düğmesine basılınca ayarın adını alır.
///   Takes the name of the setting when the button that lets go of the own value is pressed.
/// - `onLimit`: sınır düğmesine basılınca ayarın adını alır.
///   Takes the name of the setting when the limit button is pressed.
/// - `onSave`: bütün alanlar doğruysa çalışır; bitince `finish` çağrılır.
///   Runs if all the fields are right; `finish` is called when it ends.
public struct TureviaSettings: View {
    @Environment(\.turevia) private var turevia
    private let form: TureviaForm
    private let parts: [SettingPart]
    private let onBack: ((String) -> Void)?
    private let onLimit: ((String) -> Void)?
    private let onSave: () -> Void

    public init(
        _ form: TureviaForm,
        parts: [SettingPart],
        onBack: ((String) -> Void)? = nil,
        onLimit: ((String) -> Void)? = nil,
        onSave: @escaping () -> Void
    ) {
        self.form = form
        self.parts = parts
        self.onBack = onBack
        self.onLimit = onLimit
        self.onSave = onSave
    }

    public var body: some View {
        TureviaFormView(form, onSave: onSave) {
            ForEach(Array(parts.enumerated()), id: \.offset) { _, part in
                Text(part.title)
                    .font(turevia.font(TureviaSize.title, strong: true))
                    .accessibilityAddTraits(.isHeader)
                TureviaSettingsCard {
                    ForEach(part.settings, id: \.name) { line($0) }
                }
            }
            TureviaSubmit(turevia.words.save)
        }
    }

    private func line(_ row: SettingRow) -> some View {
        let box = form.read { $0.field(name: row.name) }.kind == .checkbox
        return VStack(alignment: .leading, spacing: 0) {
            VStack(alignment: .leading, spacing: TureviaSize.gap / 2) {
                TureviaField(
                    row.name, label: row.label, help: row.help,
                    options: row.options.map { ($0.id, $0.label) },
                    widget: box ? .switch : .auto, marked: false, emptyRow: false)
                Text(row.note)
                    .font(turevia.font(TureviaSize.smallText))
                    .foregroundStyle(turevia.colors.muted)
                TureviaWrap {
                    if let back = row.back, let onBack {
                        TureviaButton(back, kind: .quiet, icon: .undo) { onBack(row.name) }
                    }
                    if row.limited, let onLimit {
                        TureviaButton(turevia.words.tenantLimit, kind: .quiet, icon: .lock) { onLimit(row.name) }
                    }
                }
            }
            .padding(.vertical, TureviaSize.gap * 2)
            TureviaSeparator()
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
