import SwiftUI
import UIKit

/// Ekrandaki form. Kuralları Rust'taki `core` taşır; `change` ile yapılan değişikliği ekran görür.
/// The form on the screen. Its rules are in `core`, in Rust; the screen sees a change made with
/// `change`.
@Observable
public final class TureviaForm {
    @ObservationIgnored private let make: (Language) -> PhoneForm
    /// Rust'taki form; ilk kullanılınca kurulur.
    /// The form in Rust; it is built when it is first used.
    @ObservationIgnored public private(set) lazy var core: PhoneForm = {
        let core = make(phoneLanguage())
        kept = draft.flatMap(store.readDraft)
        if let kept { core.offerDraft(text: kept) }
        return core
    }()
    @ObservationIgnored private let draft: String?
    @ObservationIgnored private let store: TureviaStore
    @ObservationIgnored private var kept: String?
    private var version = 0

    /// Odaklanacak alan.
    /// The field to be focused.
    var wanted: String?

    /// Klavyeyle yazılan alanlar, ekrandaki sırayla.
    /// The fields typed into with the keyboard, in the order on the screen.
    @ObservationIgnored var written: [String] = []

    /// `make`, uygulamanın Rust paketindeki, formu kuran işlevdir.
    /// `make` is the function in the app's Rust package that builds the form.
    ///
    /// `draft` verilirse yarım kalan form `store` içinde bu adla saklanır; saklanan taslak varsa
    /// `TureviaFormView` bunu kullanıcıya sorar. Parola, tek kullanımlık kod, kart numarası ve
    /// dosyalar saklanmaz. Kayıt düzenleyen formda ad, kaydın kısa adını da içermelidir.
    /// If `draft` is given, the unfinished form is kept in `store` under this name; if there is a
    /// kept draft, `TureviaFormView` asks the user about it. A password, a one-time code, a card
    /// number and files are not kept. In a form that edits a record the name must also have the
    /// short name of the record.
    public init(
        draft: String? = nil, store: TureviaStore = TureviaPhoneStore(),
        _ make: @escaping (Language) -> PhoneForm
    ) {
        self.draft = draft
        self.store = store
        self.make = make
    }

    /// Formdan bilgi okur; form değişince okuyan ekran yenilenir.
    /// Reads information from the form; the screen that reads it is refreshed when the form changes.
    public func read<T>(_ ask: (PhoneForm) -> T) -> T {
        _ = version
        return ask(core)
    }

    /// Formu değiştirir ve ekranı yeniler.
    /// Changes the form and refreshes the screen.
    @discardableResult
    public func change<T>(_ act: (PhoneForm) -> T) -> T {
        defer {
            version += 1
            keep()
        }
        return act(core)
    }

    private func keep() {
        guard let draft else { return }
        let now = core.draft()
        if now != kept { store.writeDraft(draft, now) }
        kept = now
    }

    /// Bulunulan adım; ilki sıfırdır.
    /// The current step; the first one is zero.
    public var step: Int { read { Int($0.step()) } }

    /// Kayıt sürüyor mu?
    /// Is saving in progress?
    public var isSending: Bool { read { $0.isSending() } }

    /// Kaydedilmemiş değişiklik var mı?
    /// Is there an unsaved change?
    public var isChanged: Bool { read { $0.isChanged() } }

    /// Kaydın sonucunu bildirir. Yazılanlar korunur.
    /// Reports the result of saving. What was written is kept.
    public func finish(_ saved: Bool) { change { $0.finish(saved: saved) } }

    /// Sunucunun yapamadığı kaydı bildirir; kabul edilmeyen alanların hatası altlarına yazılır.
    /// `false` dönerse cümle ayrıca gösterilir.
    /// Tells that the server could not save; the errors of the fields that were not accepted are
    /// written below them. If it returns `false` the sentence is shown as well.
    public func receive(_ fault: PhoneFault) -> Bool { change { $0.receive(fault: fault) } }

    fileprivate func next(after name: String) {
        guard let place = written.firstIndex(of: name) else { return }
        wanted = written.dropFirst(place + 1).first
    }

    /// Alanın görünen hatasını ekran okuyucuya söyletir.
    /// Makes the screen reader say the error the field shows.
    fileprivate func tell(_ name: String) {
        guard let error = core.field(name: name).error else { return }
        AccessibilityNotification.Announcement(error).post()
    }
}

private struct Shown {
    let form: TureviaForm
    let submit: () -> Void
    let onFiles: ([(id: Int64, place: URL)]) -> Void
    let onRetry: (Int64) -> Void
}

private struct ShownKey: EnvironmentKey {
    static let defaultValue: Shown? = nil
}

extension EnvironmentValues {
    fileprivate var shown: Shown? {
        get { self[ShownKey.self] }
        set { self[ShownKey.self] = newValue }
    }
}

/// Formun parçaları `TureviaFormView` içinde yazılır; dışında yazılan parça programı durdurur.
/// The parts of a form are written inside `TureviaFormView`; a part written outside stops the
/// program.
private func inside(_ shown: Shown?) -> Shown {
    guard let shown else { preconditionFailure("Form parçaları TureviaFormView içinde kullanılır.") }
    return shown
}

private struct Written: PreferenceKey {
    static let defaultValue: [String] = []
    static func reduce(value: inout [String], nextValue: () -> [String]) { value += nextValue() }
}

private struct FieldPlace: Hashable { let name: String }

/// Formu ekranda gösterir. İçine alanlar ve düğmeler yazılır; form, hatalı alana kayabilsin diye
/// `TureviaScroll` içine konur.
/// Shows the form on the screen. The fields and the buttons are written inside; the form is put in a
/// `TureviaScroll` so that it can scroll to a wrong field.
///
/// - `onFiles`: listeye giren dosyaların numarası ve yeri; dosyayı uygulama gönderir.
///   The number and the place of the files that enter the list; the app sends the file.
/// - `onRetry`: gönderilemeyen dosya yeniden denenince çalışır.
///   Runs when a file that could not be sent is tried again.
/// - `onSave`: bütün alanlar doğruysa çalışır; bitince `finish` çağrılır.
///   Runs if all the fields are right; `finish` is called when it ends.
public struct TureviaFormView<Content: View>: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.scrolling) private var scrolling
    private let form: TureviaForm
    private let onFiles: ([(id: Int64, place: URL)]) -> Void
    private let onRetry: (Int64) -> Void
    private let onSave: () -> Void
    private let content: Content

    public init(
        _ form: TureviaForm,
        onFiles: @escaping ([(id: Int64, place: URL)]) -> Void = { _ in },
        onRetry: @escaping (Int64) -> Void = { _ in },
        onSave: @escaping () -> Void,
        @ViewBuilder content: () -> Content
    ) {
        self.form = form
        self.onFiles = onFiles
        self.onRetry = onRetry
        self.onSave = onSave
        self.content = content()
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: TureviaSize.gap * 2) {
            if form.read({ $0.hasDraft() }) { draftFound }
            content
        }
            .frame(maxWidth: .infinity, alignment: .leading)
            .environment(\.shown, Shown(form: form, submit: submit, onFiles: onFiles, onRetry: onRetry))
            .onPreferenceChange(Written.self) { form.written = $0 }
            .onChange(of: turevia.language, initial: true) { _, now in
                form.change { $0.changeLanguage(language: now) }
            }
            .onChange(of: form.wanted) { _, name in
                if let name { scrolling?.scrollTo(FieldPlace(name: name), anchor: .center) }
            }
    }

    /// Önceki açılıştan kalan taslağı bildirir; kullanıcı sürdürür veya boş başlar.
    /// Tells of the draft left from the last time; the user continues it or starts empty.
    private var draftFound: some View {
        VStack(alignment: .leading, spacing: TureviaSize.gap) {
            TureviaAlert(turevia.words.draftFound, tone: .info)
            HStack(spacing: TureviaSize.gap) {
                TureviaButton(turevia.words.draftContinue, kind: .primary) { form.change { $0.continueDraft() } }
                TureviaButton(turevia.words.draftDrop) { form.change { $0.dropDraft() } }
            }
        }
    }

    @MainActor
    private func submit() {
        switch form.change({ $0.pressSubmit() }) {
        case .wrong(let name):
            form.wanted = name
        case .ready:
            // Kayıt başlarken ekran klavyesi kapanır.
            // The on-screen keyboard closes when saving starts.
            UIApplication.shared.sendAction(
                #selector(UIResponder.resignFirstResponder), to: nil, from: nil, for: nil)
            onSave()
        case .next, .busy:
            break
        }
    }
}

/// Seçim alanının görünüşü.
/// How a choice field looks.
public enum TureviaWidget {
    /// Tek seçimde açılan liste, çoklu seçimde onay kutuları.
    /// A list that opens for a single choice, checkboxes for a multiple choice.
    case auto
    /// Tek seçimde seçeneklerin hepsi görünür.
    /// All options of a single choice are visible.
    case radios
    /// Yazınca daralan liste.
    /// A list that narrows while typing.
    case search
    /// Çoklu seçimde iki liste arasında taşıma.
    /// Moving between two lists for a multiple choice.
    case transfer
    /// Onay kutusu yerine açma kapama.
    /// A switch instead of a checkbox.
    case `switch`
}

/// Forma bağlı alan. Türüne uyan kutuyu kendisi çizer.
/// A field tied to the form. It draws the box that fits its kind by itself.
///
/// - `unit`: yazının veya değerin yanındaki birim.
///   The unit next to the text or the value.
/// - `options`: seçeneklerin kısa adları ve yazıları.
///   The short names and texts of the options.
/// - `wide`: bütün satırı kaplasın mı? Verilmezse türü belirler.
///   Should it take the whole row? If not given, its kind decides.
/// - `marked`: zorunlu olmayan alanın adında “isteğe bağlı” yazsın mı? Yeterince açık bir onay
///   kutusunda gereksizdir.
///   Should the name of a field that is not required say “optional”? It is not needed on a checkbox
///   that is clear enough.
/// - `autofill`: telefonda kayıtlı bilgiden neyin önerileceği.
///   What is suggested from the information stored on the phone.
/// - `emptyRow`: açılan seçim listesinin başında seçimi kaldıran boş satır bulunsun mu? Verilmezse
///   yalnız zorunlu olmayan alanda bulunur.
///   Should the drop-down list start with an empty row that removes the choice? If not given, only a
///   field that is not required has it.
/// - `emptyText`: açılan seçim listesinde seçim yokken görünen metin. Verilmezse “Seçin” yazar.
///   The text shown in the drop-down list while nothing is chosen. “Choose” if not given.
public struct TureviaField: View {
    @Environment(\.shown) private var around
    private let name: String
    private let label: String
    private let help: String?
    private let unit: String?
    private let options: [(value: String, name: String)]
    private let widget: TureviaWidget
    private let wide: Bool?
    private let marked: Bool
    private let autofill: UITextContentType?
    private let emptyRow: Bool?
    private let emptyText: String?

    public init(
        _ name: String,
        label: String,
        help: String? = nil,
        unit: String? = nil,
        options: [(value: String, name: String)] = [],
        widget: TureviaWidget = .auto,
        wide: Bool? = nil,
        marked: Bool = true,
        autofill: UITextContentType? = nil,
        emptyRow: Bool? = nil,
        emptyText: String? = nil
    ) {
        self.name = name
        self.label = label
        self.help = help
        self.unit = unit
        self.options = options
        self.widget = widget
        self.wide = wide
        self.marked = marked
        self.autofill = autofill
        self.emptyRow = emptyRow
        self.emptyText = emptyText
    }

    public var body: some View {
        let shown = inside(around)
        let form = shown.form
        let state = form.read { $0.field(name: name) }
        let required = state.required || !marked || state.kind.isSlider
        let naming = TureviaNaming(label, help: help, error: state.error, required: required)
        part(shown, state, naming)
            .disabled(form.isSending)
            .environment(\.reach, reach(form))
            .preference(key: Written.self, value: state.kind.isWritten ? [name] : [])
            .id(FieldPlace(name: name))
            .layoutValue(key: Wide.self, value: wide ?? state.wide)
    }

    private func reach(_ form: TureviaForm) -> Reach {
        Reach(
            wanted: form.wanted == name,
            taken: { if form.wanted == name { form.wanted = nil } },
            moved: { came in
                form.change { came ? $0.enter(name: name) : $0.leave(name: name) }
                if !came { form.tell(name) }
            },
            next: { form.next(after: name) }
        )
    }

    @ViewBuilder
    private func part(_ shown: Shown, _ state: FieldState, _ naming: TureviaNaming) -> some View {
        let form = shown.form
        switch state.kind {
        case .checkbox:
            let on = Binding(get: { state.on }, set: { on in form.change { $0.tick(name: name, on: on) } })
            TureviaCheckbox(naming, isOn: on, isSwitch: widget == .switch)
        case .choice:
            single(form, state, naming)
        case .choices:
            several(form, state, naming)
        case .files(let many, let kinds):
            TureviaFilePicker(
                naming,
                files: state.files,
                many: many,
                kinds: kinds,
                onRetry: shown.onRetry,
                onRemove: { id in form.change { $0.removeFile(name: name, id: id) } },
                onPick: { take($0, shown) }
            )
        case .slider(let min, let max, let step):
            let value = Binding(
                get: { state.position },
                set: { value in form.change { $0.slide(name: name, value: value) } }
            )
            TureviaRange(naming, value: value, in: min...max, step: step, unit: unit)
        default:
            typed(shown, state, naming)
        }
    }

    @ViewBuilder
    private func single(_ form: TureviaForm, _ state: FieldState, _ naming: TureviaNaming) -> some View {
        let chosen = Binding(
            get: { state.chosen.first },
            set: { option in form.change { $0.choose(name: name, option: option) } }
        )
        switch widget {
        case .radios: TureviaRadios(naming, options: options, selection: chosen)
        case .search: TureviaSearchSelect(naming, options: options, selection: chosen)
        default:
            TureviaSelect(
                naming, options: options, selection: chosen, emptyRow: emptyRow, emptyText: emptyText)
        }
    }

    @ViewBuilder
    private func several(_ form: TureviaForm, _ state: FieldState, _ naming: TureviaNaming) -> some View {
        let chosen = Binding(
            get: { state.chosen },
            set: { all in form.change { $0.chooseAll(name: name, options: all) } }
        )
        switch widget {
        case .search:
            TureviaSearchChecks(naming, options: options, selection: chosen)
        case .transfer:
            TureviaTransfer(naming, options: options, selection: chosen)
        default:
            TureviaChecks(naming, options: options, selected: state.chosen) { option in
                form.change { $0.toggle(name: name, option: option) }
            }
        }
    }

    /// Yazılan alanlar. Kutuda duracak yazıyı ve imlecin yerini kural belirler.
    /// The fields that are typed into. The rule decides the text that stays in the box and the place
    /// of the caret.
    @ViewBuilder
    private func typed(_ shown: Shown, _ state: FieldState, _ naming: TureviaNaming) -> some View {
        let form = shown.form
        let entry = Entry(text: state.text) { text, caret in
            form.change { $0.edit(name: name, text: text, caret: Int32(caret)) }
        }
        switch state.kind {
        case .longText:
            TureviaLongText(naming, entry: entry)
        case .password:
            TureviaPasswordBox(naming, entry: entry, autofill: autofill ?? .password, onSubmit: shown.submit)
        case .color:
            TureviaColorBox(naming, entry: entry, color: state.color, onSubmit: shown.submit)
        case .moment(let hasDay, let hasTime, let first, let last):
            let day = TureviaDayPick(state.day, first: first, last: last) { day in
                form.change { $0.pickDay(name: name, day: day) }
            }
            let time = TureviaTimePick(state.time) { time in
                form.change { $0.pickTime(name: name, time: time) }
            }
            TureviaDateBox(
                naming,
                entry: entry,
                date: hasDay ? day : nil,
                time: hasTime ? time : nil,
                onSubmit: shown.submit
            )
        default:
            TureviaTextBox(naming, entry: entry, look: look(state), onSubmit: shown.submit)
        }
    }

    private func look(_ state: FieldState) -> EntryLook {
        var look = EntryLook(keyboard: state.keyboard, leftToRight: state.leftToRight, unit: unit)
        if case .number(let sign) = state.kind {
            look.number = true
            look.sign = sign
        }
        switch state.keyboard {
        case .email: look.autofill = autofill ?? .emailAddress
        case .phone: look.autofill = autofill ?? .telephoneNumber
        case .code: look.autofill = autofill ?? .oneTimeCode
        default: look.autofill = autofill
        }
        return look
    }

    private func take(_ picked: [TureviaPicked], _ shown: Shown) {
        let form = shown.form
        let taken: [(id: Int64, place: URL)] = form.change { core in
            core.clearRefused(name: name)
            return picked.compactMap { file in
                core.addFile(name: name, file: file.name, size: file.size).map { (id: $0, place: file.place) }
            }
        }
        form.tell(name)
        if !taken.isEmpty { shown.onFiles(taken) }
    }
}

extension FieldKind {
    fileprivate var isSlider: Bool {
        if case .slider = self { return true }
        return false
    }

    fileprivate var isWritten: Bool {
        switch self {
        case .text, .longText, .password, .number, .moment, .color: return true
        case .checkbox, .choice, .choices, .files, .slider: return false
        }
    }
}

private struct Wide: LayoutValueKey {
    static let defaultValue = false
}

/// Alanları genişliğe göre bir ile dört eşit sütuna dizer.
/// Places the fields in one to four equal columns by the width.
public struct TureviaFields: Layout {
    private let least: CGFloat = 240
    private let across = TureviaSize.gap * 2
    private let down = TureviaSize.gap

    public init() {}

    public func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.replacingUnspecifiedDimensions(by: CGSize(width: least, height: 0)).width
        let last = arrange(subviews, width: width).map(\.maxY).max() ?? 0
        return CGSize(width: width, height: last)
    }

    public func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        for (field, frame) in zip(subviews, arrange(subviews, width: bounds.width)) {
            let place = CGPoint(x: bounds.minX + frame.minX, y: bounds.minY + frame.minY)
            field.place(at: place, proposal: ProposedViewSize(width: frame.width, height: nil))
        }
    }

    private func arrange(_ fields: Subviews, width: CGFloat) -> [CGRect] {
        let fit = width.isFinite ? Int((width + across) / (least + across)) : 4
        let columns = min(max(fit, 1), 4)
        let cell = max((width - across * CGFloat(columns - 1)) / CGFloat(columns), 0)
        var frames: [CGRect] = []
        var (column, top, tall) = (0, CGFloat(0), CGFloat(0))
        for field in fields {
            let whole = field[Wide.self]
            if column > 0 && (whole || column == columns) {
                (column, top, tall) = (0, top + tall + down, 0)
            }
            let own = whole ? width : cell
            let height = field.sizeThatFits(ProposedViewSize(width: own, height: nil)).height
            frames.append(CGRect(x: CGFloat(column) * (cell + across), y: top, width: own, height: height))
            tall = max(tall, height)
            column = whole ? columns : column + 1
        }
        return frames
    }
}

/// Gönderme düğmesi. Son adıma kadar “İleri” yazar ve sonraki adıma geçer.
/// The submit button. Until the last step it says “Next” and goes to the next step.
public struct TureviaSubmit: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.shown) private var around
    private let label: String
    private let wide: Bool

    /// `wide` verilirse düğme formun enini doldurur.
    /// The button fills the width of the form if `wide` is given.
    public init(_ label: String, wide: Bool = false) {
        self.label = label
        self.wide = wide
    }

    public var body: some View {
        let shown = inside(around)
        let last = shown.form.read { $0.step() == $0.stepCount() - 1 }
        TureviaButton(
            last ? label : turevia.words.next,
            kind: .primary,
            busy: shown.form.isSending,
            wide: wide,
            action: shown.submit
        )
    }
}

/// Önceki adıma dönen düğme; ilk adımda görünmez.
/// The button that goes back to the previous step; it is not shown on the first step.
public struct TureviaBack: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.shown) private var around

    public init() {}

    public var body: some View {
        let form = inside(around).form
        if form.step > 0 {
            TureviaButton(turevia.words.back) { form.change { $0.back() } }.disabled(form.isSending)
        }
    }
}

/// Adımların adları. Bulunulan, biten ve kalan adım renkten başka numara ve işaretle de ayrılır.
/// The names of the steps. The current, finished and remaining steps are told apart by a number and
/// a mark too, not only by color.
public struct TureviaSteps: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.shown) private var around
    private let names: [String]

    public init(_ names: [String]) {
        self.names = names
    }

    public var body: some View {
        let now = inside(around).form.step
        TureviaWrap(spacing: TureviaSize.gap * 2) {
            ForEach(Array(names.enumerated()), id: \.offset) { index, name in
                StepName(number: index + 1, name: name, done: index < now, current: index == now)
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(told(now))
        .onChange(of: now) { _, now in AccessibilityNotification.Announcement(told(now)).post() }
    }

    private func told(_ now: Int) -> String {
        let values = [
            "step": TextValue.number(number: Int64(now + 1)),
            "count": TextValue.number(number: Int64(names.count)),
        ]
        return fillText(text: turevia.words.step, language: turevia.language, values: values)
    }
}

private struct StepName: View {
    @Environment(\.turevia) private var turevia
    let number: Int
    let name: String
    let done: Bool
    let current: Bool

    var body: some View {
        let colors = turevia.colors
        HStack(spacing: TureviaSize.gap) {
            ZStack {
                Circle().fill(current ? colors.accent : colors.background)
                Circle().strokeBorder(current ? colors.accent : colors.control)
                if done {
                    TureviaSymbol(.check).scaleEffect(0.8).foregroundStyle(colors.accent)
                } else {
                    Text("\(number)")
                        .foregroundStyle(current ? colors.onAccent : colors.muted)
                        .minimumScaleFactor(0.5)
                }
            }
            .frame(width: 28, height: 28)
            Text(name)
                .font(turevia.font(strong: current))
                .foregroundStyle(current ? colors.text : colors.muted)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(done ? "\(name), \(turevia.words.done)" : name)
        .accessibilityAddTraits(current ? .isSelected : [])
    }
}

/// Okunan bilgiler: etiketler ve değerleri. Boş değere “Boş” yazar.
/// Information to read: labels and their values. An empty value is written as “Empty”.
public struct TureviaDetails: View {
    @Environment(\.turevia) private var turevia
    private let rows: [(label: String, value: String)]

    public init(_ rows: [(label: String, value: String)]) {
        self.rows = rows
    }

    public var body: some View {
        let colors = turevia.colors
        VStack(alignment: .leading, spacing: TureviaSize.gap) {
            ForEach(Array(rows.enumerated()), id: \.offset) { _, row in
                let empty = row.value.allSatisfy(\.isWhitespace)
                LabeledContent {
                    Text(empty ? turevia.words.empty : row.value)
                        .foregroundStyle(empty ? colors.muted : colors.text)
                        .multilineTextAlignment(.trailing)
                } label: {
                    Text(row.label).foregroundStyle(colors.muted)
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
