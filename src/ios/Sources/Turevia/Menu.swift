import SwiftUI
import UIKit

/// Menünün bir satırı.
/// A row of a menu.
///
/// - `checked`: biri seçili olan satırlarda, seçili olanda doğrudur; yanında işaret durur.
///   In rows of which one is chosen, true for the chosen one; it has a mark next to it.
/// - `danger`: silen iş; kırmızı yazılır.
///   An action that deletes; it is written in red.
/// - `separated`: öncekilerden çizgiyle ayrılsın mı?
///   Should it be separated from the previous ones with a line?
/// - `enabled`: basılamayan satır yine görünür.
///   A row that cannot be pressed is still seen.
/// - `detail`: yazının altındaki küçük satır.
///   The small line below the text.
public struct TureviaMenuItem {
    let label: String
    let icon: TureviaIcon?
    let checked: Bool?
    let danger: Bool
    let separated: Bool
    let enabled: Bool
    let detail: String?
    /// Basılamayan başlık mı?
    /// Is it a heading that cannot be pressed?
    private(set) var heading = false
    /// Simgenin yerinde duran renk noktası.
    /// The dot of color that stands in place of the icon.
    var swatch: Color?
    let action: () -> Void

    public init(
        _ label: String,
        icon: TureviaIcon? = nil,
        checked: Bool? = nil,
        danger: Bool = false,
        separated: Bool = false,
        enabled: Bool = true,
        detail: String? = nil,
        action: @escaping () -> Void
    ) {
        self.label = label
        self.detail = detail
        self.icon = icon
        self.checked = checked
        self.danger = danger
        self.separated = separated
        self.enabled = enabled
        self.action = action
    }

    /// Basılamayan başlık; ardındaki satırlar onun bölümüdür. Hesap menüsünün üstündeki ad için
    /// kullanılır.
    /// A heading that cannot be pressed; the rows after it are its section. It is used for the name
    /// at the top of an account menu.
    public static func heading(
        _ label: String, detail: String? = nil, separated: Bool = false
    ) -> TureviaMenuItem {
        var item = TureviaMenuItem(label, separated: separated, enabled: false, detail: detail) {}
        item.heading = true
        return item
    }
}

/// Menünün satırları. Menüyü telefonun kendisi çizer.
/// The rows of a menu. The phone itself draws the menu.
private struct MenuRows: View {
    let items: [TureviaMenuItem]

    var body: some View {
        ForEach(Array(sections.enumerated()), id: \.offset) { _, section in
            if let first = section.first, first.heading {
                Section([first.label, first.detail].compactMap { $0 }.joined(separator: "\n")) {
                    rows(section.dropFirst())
                }
            } else {
                rows(section[...])
            }
        }
    }

    /// Her başlık yeni bir bölüm açar.
    /// Every heading opens a new section.
    private var sections: [[TureviaMenuItem]] {
        items.reduce(into: []) { all, item in
            if item.heading || all.isEmpty { all.append([]) }
            all[all.count - 1].append(item)
        }
    }

    private func rows(_ items: ArraySlice<TureviaMenuItem>) -> some View {
        ForEach(Array(items.enumerated()), id: \.offset) { _, item in
            if item.separated { Divider() }
            row(item).disabled(!item.enabled)
        }
    }

    @ViewBuilder
    private func row(_ item: TureviaMenuItem) -> some View {
        if let checked = item.checked {
            Toggle(isOn: Binding(get: { checked }, set: { _ in item.action() })) { text(item) }
        } else {
            Button(role: item.danger ? .destructive : nil, action: item.action) {
                text(item)
                if let detail = item.detail { Text(detail) }
            }
        }
    }

    @ViewBuilder
    private func text(_ item: TureviaMenuItem) -> some View {
        if let swatch = item.swatch {
            Label { Text(item.label) } icon: { Image(uiImage: dot(swatch)).renderingMode(.original) }
        } else if let icon = item.icon {
            Label { Text(item.label) } icon: { TureviaSymbol.image(icon) }
        } else {
            Text(item.label)
        }
    }
}

/// Menü yalnız hazır resim gösterir; renk noktası bu yüzden resme çizilir.
/// A menu shows only ready pictures; that is why the dot of color is drawn into a picture.
private func dot(_ color: Color) -> UIImage {
    UIGraphicsImageRenderer(size: CGSize(width: 16, height: 16)).image { room in
        UIColor(color).setFill()
        room.cgContext.fillEllipse(in: CGRect(x: 0, y: 0, width: 16, height: 16))
    }
}

/// Basınca menü açan yazılı düğme.
/// A button with a text that opens a menu when pressed.
public struct TureviaMenuButton: View {
    private let label: String
    private let items: [TureviaMenuItem]
    private let kind: TureviaButtonKind
    private let icon: TureviaIcon?

    public init(
        _ label: String,
        items: [TureviaMenuItem],
        kind: TureviaButtonKind = .secondary,
        icon: TureviaIcon? = nil
    ) {
        self.label = label
        self.items = items
        self.kind = kind
        self.icon = icon
    }

    public var body: some View {
        Menu { MenuRows(items: items) } label: {
            ButtonFace(kind: kind, side: TureviaSize.gap * 2) {
                HStack(spacing: TureviaSize.gap) {
                    if let icon { TureviaSymbol(icon) }
                    Text(label)
                    TureviaSymbol(.chevronDown, size: 16)
                }
            }
        }
        .accessibilityLabel(label)
    }
}

/// Basınca menü açan, yalnız simge taşıyan düğme.
/// A button that opens a menu when pressed and carries only an icon.
public struct TureviaIconMenu: View {
    private let icon: TureviaIcon
    private let label: String
    private let items: [TureviaMenuItem]
    private let kind: TureviaButtonKind

    public init(
        _ icon: TureviaIcon,
        label: String,
        items: [TureviaMenuItem],
        kind: TureviaButtonKind = .quiet
    ) {
        self.icon = icon
        self.label = label
        self.items = items
        self.kind = kind
    }

    public var body: some View {
        Menu { MenuRows(items: items) } label: {
            ButtonFace(kind: kind, side: 0) { TureviaSymbol(icon) }
        }
        .accessibilityLabel(label)
    }
}

/// Kişinin resminden açılan menü; ayarlar ve çıkış gibi işler içindir. Resim verilmezse adın baş
/// harfleri yazar.
/// A menu that opens from the picture of a person; it is for work such as settings and signing out.
/// The initials of the name are written if no picture is given.
public struct TureviaPersonMenu<Picture: View>: View {
    private let name: String
    private let items: [TureviaMenuItem]
    private let picture: Picture

    public init(
        _ name: String,
        items: [TureviaMenuItem],
        @ViewBuilder picture: () -> Picture = { EmptyView() }
    ) {
        self.name = name
        self.items = items
        self.picture = picture()
    }

    public var body: some View {
        Menu { MenuRows(items: items) } label: {
            ButtonFace(kind: .quiet, side: 0) { Portrait(name: name, picture: picture) }
        }
        .accessibilityLabel(name)
    }
}

/// İkili düğme: başı asıl işi yapar, sonundaki ok öteki seçenekleri açar.
/// Split button: its start does the main work, the arrow at its end opens the other options.
///
/// `items`, okun açtığı işlerdir.
/// `items` are the actions the arrow opens.
public struct TureviaSplitButton: View {
    @Environment(\.turevia) private var turevia
    private let label: String
    private let items: [TureviaMenuItem]
    private let kind: TureviaButtonKind
    private let icon: TureviaIcon?
    private let busy: Bool
    private let action: () -> Void

    public init(
        _ label: String,
        items: [TureviaMenuItem],
        kind: TureviaButtonKind = .primary,
        icon: TureviaIcon? = nil,
        busy: Bool = false,
        action: @escaping () -> Void
    ) {
        self.label = label
        self.items = items
        self.kind = kind
        self.icon = icon
        self.busy = busy
        self.action = action
    }

    public var body: some View {
        HStack(spacing: 1) {
            ButtonPress(
                kind: kind, busy: busy, tip: nil, side: TureviaSize.gap * 2, part: .start, action: action
            ) {
                HStack(spacing: TureviaSize.gap) {
                    if busy || icon != nil { ButtonMark(icon: icon, busy: busy) }
                    Text(label)
                }
            }
            .accessibilityLabel(label)
            Menu { MenuRows(items: items) } label: {
                ButtonFace(kind: kind, side: 0, part: .end) { TureviaSymbol(.chevronDown) }
            }
            .accessibilityLabel("\(label), \(turevia.words.options)")
            .disabled(busy)
        }
        // Yarılar ayrı boyda durmaz.
        // The halves do not stand at different heights.
        .fixedSize(horizontal: false, vertical: true)
    }
}

/// Sağ tık menüsü. Basılı tutunca veya fareyle sağ tıklayınca açılır. Ekran okuyucu işleri öğenin
/// kendi işleri olarak sunar.
/// Right-click menu. It opens on a long press or on a right click with a mouse. The screen reader
/// offers the actions as the item's own actions.
///
/// Yalnız bu menüde duran iş olmaz; aynı işe görünen bir düğmeyle de ulaşılmalıdır.
/// No action stands only in this menu; it must be reached with a visible button too.
public struct TureviaContextMenu<Content: View>: View {
    private let items: [TureviaMenuItem]
    private let content: Content

    public init(_ items: [TureviaMenuItem], @ViewBuilder content: () -> Content) {
        self.items = items
        self.content = content()
    }

    public var body: some View {
        content
            .contextMenu { MenuRows(items: items) }
            .accessibilityElement(children: .combine)
            .accessibilityActions {
                ForEach(Array(items.enumerated()), id: \.offset) { _, item in
                    if item.enabled { Button(item.label, action: item.action) }
                }
            }
    }
}

/// Dil seçimi; seçili dilin adını düğmesi söyler.
/// The choice of language; its button tells the name of the chosen language.
///
/// - `languages`: dillerin kısa adları ve kendi dillerindeki adları.
///   The short names of the languages and their names in their own language.
/// - `short`: yalnız simge görünsün mü? Dar ekranın üst çubuğu içindir.
///   Should only the icon be seen? It is for the top bar of a narrow screen.
public struct TureviaLanguageMenu: View {
    @Environment(\.turevia) private var turevia
    private let languages: [(value: String, name: String)]
    private let short: Bool
    private let onLanguage: (String) -> Void

    public init(
        _ languages: [(value: String, name: String)],
        short: Bool = true,
        onLanguage: @escaping (String) -> Void
    ) {
        self.languages = languages
        self.short = short
        self.onLanguage = onLanguage
    }

    public var body: some View {
        let now = turevia.language.id
        let items = languages.map { one in
            TureviaMenuItem(one.name, checked: one.value == now) { onLanguage(one.value) }
        }
        let name = languages.first { $0.value == now }?.name ?? ""
        if short {
            TureviaIconMenu(.language, label: "\(turevia.words.language): \(name)", items: items)
        } else {
            TureviaMenuButton(name, items: items, kind: .quiet, icon: .language)
        }
    }
}

/// Görünüm ve tema seçimi: üstte Sistem, Açık ve Koyu, çizginin altında temalar durur.
/// The choice of look and theme: System, Light and Dark are at the top, the themes below the line.
///
/// `themes` temalar ve adlarıdır; boşsa yalnız görünüm seçilir.
/// `themes` are the themes and their names; if it is empty only the look is chosen.
public struct TureviaLookMenu: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.colorScheme) private var scheme
    @Binding private var look: TureviaLook
    @Binding private var theme: TureviaTheme
    private let themes: [(value: TureviaTheme, name: String)]

    public init(
        look: Binding<TureviaLook>,
        theme: Binding<TureviaTheme> = .constant(TureviaTheme.allCases[0]),
        themes: [(value: TureviaTheme, name: String)] = []
    ) {
        _look = look
        _theme = theme
        self.themes = themes
    }

    public var body: some View {
        let words = turevia.words
        let names: [TureviaLook: String] = [.system: words.system, .light: words.light, .dark: words.dark]
        let looks = TureviaLook.allCases.map { one in
            TureviaMenuItem(names[one] ?? "", icon: one.icon, checked: one == look) { look = one }
        }
        let rest = themes.enumerated().map { at, one in
            var item = TureviaMenuItem(one.name, checked: one.value == theme, separated: at == 0) {
                theme = one.value
            }
            item.swatch = (scheme == .dark ? one.value.dark : one.value.light).accent
            return item
        }
        TureviaIconMenu(look.icon, label: words.theme, items: looks + rest)
    }
}

extension TureviaLook {
    fileprivate var icon: TureviaIcon {
        switch self {
        case .system: return .computer
        case .light: return .sun
        case .dark: return .moon
        }
    }
}
