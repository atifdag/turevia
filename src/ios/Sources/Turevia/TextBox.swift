import SwiftUI
import UIKit

/// Tek satırlık yazı kutusu.
/// Text box with a single line.
///
/// - `keyboard`: açılan ekran klavyesi.
///   The on-screen keyboard that opens.
/// - `number`: sayı kutusu mu? Sayı sona yaslanır.
///   Is it a number box? The number leans to the end.
/// - `sign`: paranın birimi; kutunun başında yazar.
///   The unit of money; it is written at the start of the box.
/// - `unit`: ölçü birimi; yazının yanında durur.
///   The unit of measure; it stands next to the text.
/// - `autofill`: telefonda kayıtlı bilgiden neyin önerileceği.
///   What is suggested from the information stored on the phone.
/// - `onSubmit`: takılı klavyede Enter'a basılınca çalışır.
///   Runs when Enter is pressed on an attached keyboard.
public struct TureviaTextBox: View {
    private let naming: TureviaNaming
    private let entry: Entry
    private let look: EntryLook
    private let onSubmit: (() -> Void)?

    public init(
        _ naming: TureviaNaming,
        text: Binding<String>,
        keyboard: FieldKeyboard = .text,
        leftToRight: Bool? = nil,
        number: Bool = false,
        sign: String? = nil,
        unit: String? = nil,
        autofill: UITextContentType? = nil,
        onSubmit: (() -> Void)? = nil
    ) {
        let look = EntryLook(
            keyboard: keyboard,
            leftToRight: leftToRight ?? (keyboard == .email || keyboard == .phone),
            number: number,
            sign: sign,
            unit: unit,
            autofill: autofill
        )
        self.init(naming, entry: Entry(text), look: look, onSubmit: onSubmit)
    }

    init(_ naming: TureviaNaming, entry: Entry, look: EntryLook, onSubmit: (() -> Void)?) {
        self.naming = naming
        self.entry = entry
        self.look = look
        self.onSubmit = onSubmit
    }

    public var body: some View {
        Noted(naming: naming) {
            EntryBox(naming: naming, entry: entry, look: look, onSubmit: onSubmit) {
                EmptyView()
            } trailing: {
                EmptyView()
            }
        }
    }
}

/// Parola kutusu; yanındaki düğme yazılanı gösterir ve gizler.
/// Password box; the button next to it shows and hides what was typed.
public struct TureviaPasswordBox: View {
    @Environment(\.turevia) private var turevia
    @State private var shown = false
    private let naming: TureviaNaming
    private let entry: Entry
    private let autofill: UITextContentType
    private let onSubmit: (() -> Void)?

    public init(
        _ naming: TureviaNaming,
        text: Binding<String>,
        autofill: UITextContentType = .password,
        onSubmit: (() -> Void)? = nil
    ) {
        self.init(naming, entry: Entry(text), autofill: autofill, onSubmit: onSubmit)
    }

    init(_ naming: TureviaNaming, entry: Entry, autofill: UITextContentType, onSubmit: (() -> Void)?) {
        self.naming = naming
        self.entry = entry
        self.autofill = autofill
        self.onSubmit = onSubmit
    }

    public var body: some View {
        let words = turevia.words
        let look = EntryLook(kind: shown ? .line : .secret, plain: true, leftToRight: true, autofill: autofill)
        Noted(naming: naming) {
            EntryBox(naming: naming, entry: entry, look: look, onSubmit: onSubmit) {
                EmptyView()
            } trailing: {
                TureviaIconButton(
                    shown ? .hide : .show,
                    label: shown ? words.hidePassword : words.showPassword
                ) { shown.toggle() }
            }
        }
    }
}

/// Çok satırlı yazı kutusu. Yazdıkça büyür, sonra kendi içinde kayar.
/// Text box with several lines. It grows while typing, then scrolls inside itself.
public struct TureviaLongText: View {
    private let naming: TureviaNaming
    private let entry: Entry

    public init(_ naming: TureviaNaming, text: Binding<String>) {
        self.init(naming, entry: Entry(text))
    }

    init(_ naming: TureviaNaming, entry: Entry) {
        self.naming = naming
        self.entry = entry
    }

    public var body: some View {
        Noted(naming: naming) {
            EntryBox(naming: naming, entry: entry, look: EntryLook(kind: .long), onSubmit: nil) {
                EmptyView()
            } trailing: {
                EmptyView()
            }
        }
    }
}

/// Kutudaki yazı ve onu değiştiren iş. İş, yazılanı ve imlecin yerini alır; kutuda duracak yazıyı ve
/// imlecin yeni yerini verir.
/// The text in the box and the action that changes it. The action takes what was typed and the place
/// of the caret; it gives the text to stay in the box and the new place of the caret.
struct Entry {
    let text: String
    let edit: (_ text: String, _ caret: Int) -> Typed

    init(text: String, edit: @escaping (_ text: String, _ caret: Int) -> Typed) {
        self.text = text
        self.edit = edit
    }

    init(_ text: Binding<String>) {
        self.init(text: text.wrappedValue) { typed, caret in
            text.wrappedValue = typed
            return Typed(text: typed, caret: Int32(caret))
        }
    }
}

/// Kutunun klavyesi ve yazının duruşu.
/// The keyboard of the box and how the text stands.
struct EntryLook {
    enum Kind { case line, secret, long }

    var kind = Kind.line
    /// Uzun yazının en az ve en çok görünen satırı.
    /// The fewest and the most lines of a long text that are seen.
    var lines = 3...8
    var keyboard = FieldKeyboard.text
    /// Telefon yazılanı düzeltmesin mi?
    /// Should the phone not correct what is typed?
    var plain = false
    var leftToRight = false
    var number = false
    var sign: String?
    var unit: String?
    var autofill: UITextContentType?

    var keys: UIKeyboardType {
        switch keyboard {
        case .text: return .default
        case .email: return .emailAddress
        case .phone: return .phonePad
        case .digits, .code: return .numberPad
        case .decimal: return .decimalPad
        case .capitals: return .asciiCapable
        }
    }

    var capitals: TextInputAutocapitalization {
        if keyboard == .capitals { return .characters }
        return isCorrected ? .sentences : .never
    }

    var isCorrected: Bool { keyboard == .text && !plain }
}

/// Yazılan bütün kutuların ortak yanı: her tuştan sonra kutuda kuralın verdiği yazı durur.
/// What all the boxes that are typed into share: after every key the box holds the text the rule
/// gives.
struct EntryBox<Leading: View, Trailing: View>: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.layoutDirection) private var direction
    @Environment(\.reach) private var reach
    @FocusState private var focused: Bool
    /// Tuş işlenirken düzeltilen yazıyı SwiftUI kutuya geri koymaz; yazılan önce burada durur.
    /// SwiftUI does not put a text corrected while a key is handled back into the box; what is typed
    /// is kept here first.
    @State private var typed = ""
    let naming: TureviaNaming
    let entry: Entry
    let look: EntryLook
    let onSubmit: (() -> Void)?
    @ViewBuilder let leading: Leading
    @ViewBuilder let trailing: Trailing

    var body: some View {
        let raised = focused || !typed.isEmpty
        EntryFrame(naming: naming, raised: raised, focused: focused) {
            leading
        } trailing: {
            trailing
        } box: {
            HStack(spacing: TureviaSize.gap) {
                if raised, let sign = look.sign { aside(sign) }
                field
                if raised, let unit = look.unit { aside(unit) }
            }
        }
        // Kutunun boş yerine dokununca da yazmaya başlanır.
        // Typing starts when the empty part of the box is touched too.
        .onTapGesture { focused = true }
        .onChange(of: typed) { _, now in take(now) }
        .onChange(of: entry.text, initial: true) { _, now in typed = now }
        .onChange(of: focused) { _, now in reach?.moved(now) }
        .onChange(of: look.kind == .secret) { _, _ in
            // Gösterilen ve gizlenen parola iki ayrı kutudur; odak yenisine geçer.
            // The shown and the hidden password are two separate boxes; the focus goes to the new
            // one.
            if focused { Task { focused = true } }
        }
        .onChange(of: reach?.wanted ?? false, initial: true) { _, wanted in
            guard wanted else { return }
            Task {
                focused = true
                reach?.taken()
            }
        }
    }

    private func aside(_ text: String) -> some View {
        Text(text).foregroundStyle(turevia.colors.muted).accessibilityHidden(true)
    }

    /// Yazılan her kutunun klavyesi, yönü ve odağı.
    /// The keyboard, direction and focus of every box that is typed into.
    private func keyed(_ box: some View) -> some View {
        // Sayının rakamları sayfanın yönünde de doğru sıralanır; öteki bilgi soldan sağa yazılır.
        // The digits of a number are in the right order in the direction of the page too; the other
        // information is written left to right.
        let turned = look.leftToRight && !look.number
        let atEnd = look.number || (turned && direction == .rightToLeft)
        return box
            .foregroundStyle(turevia.colors.text)
            .keyboardType(look.keys)
            .textContentType(look.autofill)
            .textInputAutocapitalization(look.capitals)
            .autocorrectionDisabled(!look.isCorrected)
            .multilineTextAlignment(atEnd ? .trailing : .leading)
            .environment(\.layoutDirection, turned ? .leftToRight : direction)
            .focused($focused)
            .submitLabel(.next)
            .onSubmit { reach?.next() }
            .onKeyPress(keys: [.return], phases: .down) { press in
                // Uzun yazıda Shift ile Enter alt satıra geçer.
                // In a long text Enter goes to the next line with Shift.
                let stays = look.kind == .long && press.modifiers.contains(.shift)
                guard let onSubmit, !stays else { return .ignored }
                onSubmit()
                return .handled
            }
            .onKeyPress(.tab) {
                // Uzun yazıda Tab yazıya girmez, odağı ilerletir.
                // In a long text Tab does not go into the text; it moves the focus.
                guard look.kind == .long, let reach else { return .ignored }
                reach.next()
                return .handled
            }
            .told(naming)
    }

    @ViewBuilder private var field: some View {
        let title = naming.label
        let empty = Text(verbatim: "")
        switch look.kind {
        case .line:
            keyed(TextField(title, text: $typed, prompt: empty))
        case .secret:
            keyed(SecureField(title, text: $typed, prompt: empty))
        case .long:
            // Kutunun boyunu görünmeyen yazı belirler. Sistemin kutusu, yazının çevresinde kendi
            // boşluğunu bırakır; o boşluk geri alınır.
            // An unseen text sets the height of the box. The system's box leaves its own space
            // around the text; that space is taken back.
            Text(typed + " ")
                .lineLimit(look.lines)
                .frame(maxWidth: .infinity, alignment: .leading)
                .hidden()
                .overlay {
                    keyed(TextEditor(text: $typed))
                        .scrollContentBackground(.hidden)
                        .padding(.horizontal, -5)
                        .padding(.vertical, -8)
                }
        }
    }

    @MainActor
    private func take(_ now: String) {
        guard now != entry.text else { return }
        let caret = Caret.current
        let fixed = entry.edit(now, caret?.place ?? now.utf16.count)
        typed = fixed.text
        guard fixed.text != now, let caret else { return }
        // Sistem, düzeltilen yazıyı koyarken imleci sona alır; yeri ondan sonra verilir.
        // The system moves the caret to the end while putting the corrected text; its place is given
        // after that.
        Task { caret.place = Int(fixed.caret) }
    }
}

/// O anda yazılan kutunun imleci. Yeri, UTF-16 birimiyle sayılır.
/// The caret of the box being typed into. Its place is counted in UTF-16 units.
@MainActor
final class Caret: NSObject {
    fileprivate var box: (any UITextInput)?

    /// Alıcısı belirtilmeyen işi sistem, yazılan kutuya götürür.
    /// The system takes an action without a receiver to the box being typed into.
    static var current: Caret? {
        let caret = Caret()
        UIApplication.shared.sendAction(
            #selector(UIResponder.tureviaCaret(_:)), to: nil, from: caret, for: nil)
        return caret.box == nil ? nil : caret
    }

    var place: Int? {
        get {
            guard let box, let end = box.selectedTextRange?.end else { return nil }
            return box.offset(from: box.beginningOfDocument, to: end)
        }
        set {
            guard let box, let newValue,
                let at = box.position(from: box.beginningOfDocument, offset: newValue)
            else { return }
            box.selectedTextRange = box.textRange(from: at, to: at)
        }
    }
}

extension UIResponder {
    @objc fileprivate func tureviaCaret(_ caret: Caret) {
        caret.box = self as? any UITextInput
    }
}

/// Basınca bir pencere açan kutu; içine yazı yazılmaz.
/// A box that opens a window when pressed; no text is typed into it.
struct PickBox: View {
    @Environment(\.turevia) private var turevia
    let naming: TureviaNaming
    let text: String
    let icon: TureviaIcon
    let open: () -> Void

    var body: some View {
        Button(action: open) { PickFace(naming: naming, text: text, icon: icon) }
            .buttonStyle(.plain)
            .told(naming)
            .accessibilityValue(text.isEmpty ? turevia.words.choose : text)
            .reached()
    }
}

/// Seçim kutusunun görünüşü.
/// How a choice box looks.
struct PickFace: View {
    @Environment(\.turevia) private var turevia
    let naming: TureviaNaming
    let text: String
    let icon: TureviaIcon
    /// Seçim yokken kutuda görünen metin; boşsa kutuda yalnız etiket durur.
    /// The text seen in the box while nothing is chosen; if it is empty only the label is there.
    var emptyText = ""

    var body: some View {
        let shown = text.isEmpty ? emptyText : text
        EntryFrame(naming: naming, raised: !shown.isEmpty) {
            EmptyView()
        } trailing: {
            TureviaSymbol(icon)
                .foregroundStyle(turevia.colors.muted)
                .padding(.trailing, TureviaSize.gap * 1.5)
        } box: {
            Text(shown.isEmpty ? " " : shown)
                .foregroundStyle(text.isEmpty ? turevia.colors.muted : turevia.colors.text)
                .multilineTextAlignment(.leading)
        }
    }
}
