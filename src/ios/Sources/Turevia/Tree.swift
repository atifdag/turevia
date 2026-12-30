import SwiftUI

/// Ekrandaki ağaç. Satırlarını ve kurallarını Rust'taki `core` taşır; `change` ile yapılan
/// değişikliği ekran görür.
/// The tree on the screen. Its rows and rules are in `core`, in Rust; the screen sees a change made
/// with `change`.
@Observable
public final class TureviaTree {
    @ObservationIgnored private let make: (Language) -> PhoneTree
    /// Rust'taki ağaç; ilk kullanılınca kurulur.
    /// The tree in Rust; it is built when it is first used.
    @ObservationIgnored public private(set) lazy var core: PhoneTree = make(phoneLanguage())
    private var version = 0

    /// `make`, uygulamanın Rust paketindeki, ağacı kuran işlevdir.
    /// `make` is the function in the app's Rust package that builds the tree.
    public init(_ make: @escaping (Language) -> PhoneTree) {
        self.make = make
    }

    /// Görünen satırlar.
    /// The rows that are seen.
    public var lines: [TreeLine] {
        _ = version
        return core.lines()
    }

    /// Ağacı veya satırlarını değiştirir ve ekranı yeniler.
    /// Changes the tree or its rows and refreshes the screen.
    @discardableResult
    public func change<T>(_ act: (PhoneTree) -> T) -> T {
        defer { version += 1 }
        return act(core)
    }

    func path(room: Double) -> [PathStep] {
        _ = version
        return core.path(room: room)
    }
}

/// Dalları açılıp kapanan ağaç. Satıra basmak seçer, dalın okuna basmak açar ve kapatır.
/// A tree whose branches open and close. Pressing a row chooses it, pressing the arrow of a branch
/// opens and closes it.
///
/// - `label`: ekran okuyucuda okunan adı.
///   Its name read by the screen reader.
/// - `icon`: satırın simgesi; verilmezse klasör veya dosyadır.
///   The icon of a row; if not given it is a folder or a file.
/// - `onLoad`: içeriği daha yüklenmemiş dal açılınca kısa adını alır.
///   Takes the short name of a branch when it is opened and its content is not loaded yet.
public struct TureviaTreeView: View {
    private let label: String
    private let tree: TureviaTree
    private let icon: (TreeLine) -> TureviaIcon
    private let onLoad: (String) -> Void

    public init(
        _ label: String,
        tree: TureviaTree,
        icon: @escaping (TreeLine) -> TureviaIcon = { $0.open == nil ? .file : .folder },
        onLoad: @escaping (String) -> Void = { _ in }
    ) {
        self.label = label
        self.tree = tree
        self.icon = icon
        self.onLoad = onLoad
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            ForEach(tree.lines, id: \.id) { line in
                Branch(line: line, icon: icon(line)) {
                    tree.change { $0.choose(id: line.id) }
                } toggle: {
                    if tree.change({ $0.toggle(id: line.id) }) { onLoad(line.id) }
                }
                if line.waiting {
                    TureviaLoading().padding(.leading, indent(line.level + 1) + TureviaSize.touch)
                }
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
    }
}

/// Derin dalda yazıya yer kalması için girinti altıncı düzeyden sonra artmaz.
/// The indent does not grow after the sixth level, so that room is left for the text in a deep
/// branch.
private func indent(_ level: Int32) -> CGFloat { TureviaSize.gap * 2 * CGFloat(min(level, 6) - 1) }

private struct Branch: View {
    @Environment(\.turevia) private var turevia
    let line: TreeLine
    let icon: TureviaIcon
    let choose: () -> Void
    let toggle: () -> Void

    var body: some View {
        let colors = turevia.colors
        HStack(spacing: 0) {
            Group {
                if let open = line.open {
                    Button(action: toggle) {
                        TureviaSymbol(open ? .chevronDown : .chevronEnd)
                            .foregroundStyle(colors.muted)
                            .frame(width: TureviaSize.touch, height: TureviaSize.touch)
                            .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(line.label)
                    .accessibilityValue(open ? turevia.words.expanded : turevia.words.collapsed)
                } else {
                    Color.clear.frame(width: TureviaSize.touch, height: TureviaSize.touch)
                }
            }
            Button(action: choose) {
                HStack(spacing: TureviaSize.gap) {
                    TureviaSymbol(icon).foregroundStyle(line.chosen ? colors.accent : colors.muted)
                    Text(line.label)
                        .font(turevia.font(strong: line.chosen))
                        .foregroundStyle(colors.text)
                        .multilineTextAlignment(.leading)
                }
                .frame(maxWidth: .infinity, minHeight: TureviaSize.touch, alignment: .leading)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityAddTraits(line.chosen ? .isSelected : [])
        }
        .padding(.leading, indent(line.level))
        .background(
            line.chosen ? colors.selected : .clear,
            in: RoundedRectangle(cornerRadius: TureviaSize.itemRadius))
    }
}

/// Ağaçta seçili satırın yeri: “Arşiv › 2026 › Aralık”. Sığmayınca ortadaki adımlar menüye girer.
/// The place of the row chosen in the tree: “Archive › 2026 › December”. When it does not fit, the
/// steps in the middle go into a menu.
public struct TureviaPath: View {
    @Environment(\.turevia) private var turevia
    /// Yazı büyütülünce satıra daha az harf sığar.
    /// Fewer letters fit on a line when the text is enlarged.
    @ScaledMetric private var letter = TureviaSize.textSize * 0.55
    @State private var width: CGFloat = 0
    private let tree: TureviaTree

    public init(_ tree: TureviaTree) {
        self.tree = tree
    }

    public var body: some View {
        let steps = tree.path(room: width / letter)
        let hidden = steps.filter(\.hidden)
        HStack(spacing: 0) {
            ForEach(Array(steps.enumerated()), id: \.element.id) { at, step in
                if !step.hidden || step.id == hidden.first?.id {
                    one(step, isLast: at == steps.count - 1, hidden: hidden)
                    if at < steps.count - 1 {
                        TureviaSymbol(.chevronEnd, size: 16).foregroundStyle(turevia.colors.muted)
                    }
                }
            }
        }
        .frame(maxWidth: .infinity, minHeight: TureviaSize.touch, alignment: .leading)
        .background(
            GeometryReader { room in
                Color.clear.onChange(of: room.size.width, initial: true) { _, now in width = now }
            }
        )
        .accessibilityElement(children: .contain)
        .accessibilityLabel(turevia.words.path)
    }

    @ViewBuilder
    private func one(_ step: PathStep, isLast: Bool, hidden: [PathStep]) -> some View {
        if step.hidden {
            Menu {
                ForEach(hidden, id: \.id) { step in
                    Button(step.label) { go(step.id) }
                }
            } label: {
                TureviaSymbol(.more)
                    .foregroundStyle(turevia.colors.text)
                    .frame(width: TureviaSize.touch, height: TureviaSize.touch)
                    .contentShape(Rectangle())
            }
            .accessibilityLabel(turevia.words.middleSteps)
        } else if isLast {
            Text(step.label).font(turevia.font(strong: true)).lineLimit(1).padding(.horizontal, TureviaSize.gap)
        } else {
            Button { go(step.id) } label: {
                Text(step.label)
                    .foregroundStyle(turevia.colors.accent)
                    .lineLimit(1)
                    .padding(.horizontal, TureviaSize.gap)
                    .frame(minHeight: TureviaSize.touch)
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
        }
    }

    private func go(_ id: String) { tree.change { $0.choose(id: id) } }
}
