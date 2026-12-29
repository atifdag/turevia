import SwiftUI

/// Renk kutusu. Rengin kodu yazılır veya düğmeyle telefonun renk penceresinden seçilir.
/// Color box. The code of the color is typed or chosen in the phone's color window with the button.
///
/// `color`, okunabilen renktir ve `#1F6F5C` biçimindedir; yoksa örneği görünmez.
/// `color` is the color, if it can be read, in the form `#1F6F5C`; without it the sample is not
/// shown.
public struct TureviaColorBox: View {
    @Environment(\.turevia) private var turevia
    private let naming: TureviaNaming
    private let entry: Entry
    private let color: String?
    private let onSubmit: (() -> Void)?

    public init(
        _ naming: TureviaNaming,
        text: Binding<String>,
        color: String?,
        onSubmit: (() -> Void)? = nil
    ) {
        self.init(naming, entry: Entry(text), color: color, onSubmit: onSubmit)
    }

    init(_ naming: TureviaNaming, entry: Entry, color: String?, onSubmit: (() -> Void)?) {
        self.naming = naming
        self.entry = entry
        self.color = color
        self.onSubmit = onSubmit
    }

    public var body: some View {
        let look = EntryLook(plain: true, leftToRight: true)
        Noted(naming: naming) {
            EntryBox(naming: naming, entry: entry, look: look, onSubmit: onSubmit) {
                if let color { Sample(color: Color(code: color)) }
            } trailing: {
                let chosen = Binding(
                    get: { color.map(Color.init(code:)) ?? .clear },
                    set: { pick($0) }
                )
                ColorPicker(naming.label, selection: chosen, supportsOpacity: false)
                    .labelsHidden()
                    .accessibilityLabel("\(turevia.words.chooseColor): \(naming.label)")
                    .frame(width: TureviaSize.touch, height: TureviaSize.touch)
            }
        }
    }

    private func pick(_ color: Color) {
        let parts = color.resolve(in: EnvironmentValues())
        let shades = [parts.red, parts.green, parts.blue].map { Int((min(max($0, 0), 1) * 255).rounded()) }
        let code = String(format: "#%02X%02X%02X", shades[0], shades[1], shades[2])
        _ = entry.edit(code, code.utf16.count)
    }
}

/// Rengin yuvarlağı; zemine yakın renk ince kenarıyla belli olur.
/// The circle of the color; a color close to the ground is told apart by its thin edge.
private struct Sample: View {
    @Environment(\.turevia) private var turevia
    let color: Color

    var body: some View {
        Circle()
            .fill(color)
            .overlay { Circle().strokeBorder(turevia.colors.control) }
            .frame(width: TureviaSize.icon + 4, height: TureviaSize.icon + 4)
            .accessibilityHidden(true)
    }
}

extension Color {
    fileprivate init(code: String) {
        let value = UInt32(code.dropFirst(), radix: 16) ?? 0
        let part = { (shift: UInt32) in Double((value >> shift) & 0xFF) / 255 }
        self.init(.sRGB, red: part(16), green: part(8), blue: part(0), opacity: 1)
    }
}
