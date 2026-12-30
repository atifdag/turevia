import SwiftUI
import UniformTypeIdentifiers

/// Sürüklenen kartın türü; başka uygulama onu alamaz.
/// The type of a dragged card; another app cannot take it.
private let cardType = UTType(importedAs: "io.github.atifdag.turevia.card")
private let space = "turevia.board"
private let gap = TureviaSize.gap * 1.5

/// Taşınan kartın bırakılacağı yer.
/// The place where the carried card will be dropped.
private struct Landing: Equatable {
    let column: String
    let at: Int
}

/// Sütunların ve kartların ekrandaki yerleri. Değişmeleri çizimi yenilemez.
/// The places of the columns and the cards on the screen. Their change does not redraw anything.
private final class Spots {
    var lanes: [String: CGRect] = [:]
    var cards: [String: CGRect] = [:]
    var width: CGFloat = 0
}

/// İş panosu. Kart basılı tutulup sürüklenir; menüsü ve ekran okuyucunun işleri aynı taşımayı
/// sürüklemeden yapar. Dar ekranda sütunlar yana kayar ve yarım durmaz.
/// Task board. A card is held and dragged; its menu and the actions of the screen reader do the same
/// move without dragging. On a narrow screen the columns scroll sideways and do not stop halfway.
///
/// - `label`: ekran okuyucuda okunan adı.
///   Its name read by the screen reader.
/// - `onAdd`: sütunun kısa adını alır; verilirse sütun başlığında ekleme düğmesi durur.
///   Takes the short name of the column; if given, there is an add button in the title of the column.
/// - `onOpen`: basılan kartın kısa adını alır.
///   Takes the short name of the pressed card.
/// - `onMove`: yeri değişen kartın kısa adını alır.
///   Takes the short name of the card whose place has changed.
public struct TureviaBoardView: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.accessibilityReduceMotion) private var still
    @State private var spots = Spots()
    @State private var carried: String?
    @State private var landing: Landing?
    @State private var shown: String?
    @State private var turn = 0
    private let label: String
    private let board: TureviaScreenData<PhoneBoard>
    private let onAdd: ((String) -> Void)?
    private let onOpen: ((String) -> Void)?
    private let onMove: (String) -> Void

    public init(
        _ label: String,
        board: TureviaScreenData<PhoneBoard>,
        onAdd: ((String) -> Void)? = nil,
        onOpen: ((String) -> Void)? = nil,
        onMove: @escaping (String) -> Void = { _ in }
    ) {
        self.label = label
        self.board = board
        self.onAdd = onAdd
        self.onOpen = onOpen
        self.onMove = onMove
    }

    public var body: some View {
        let columns = board.read { $0.columns(language: turevia.language) }
        ScrollView(.horizontal) {
            HStack(alignment: .top, spacing: gap) {
                ForEach(columns, id: \.id) { column in
                    lane(column, columns)
                        .containerRelativeFrame(.horizontal) { room, _ in laneWidth(room, columns.count) }
                        .placed(in: .named(space)) { spots.lanes[column.id] = $0 }
                }
            }
            .scrollTargetLayout()
        }
        .scrollTargetBehavior(.viewAligned)
        .scrollPosition(id: $shown)
        .scrollIndicators(.hidden)
        .coordinateSpace(.named(space))
        .placed(in: .local) { spots.width = $0.width }
        .onDrop(
            of: [cardType],
            delegate: CardDrop(aim: { aim($0, columns) }, leave: leave) { drop(columns) }
        )
        .task(id: turn) { await slide(columns) }
        .follows(board)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
    }

    /// Telefonda yandaki sütunun kenarı görünür; geniş ekranda sığan sütunlar yeri paylaşır.
    /// On a phone the edge of the next column is seen; on a wide screen the columns that fit share the
    /// room.
    private func laneWidth(_ room: CGFloat, _ count: Int) -> CGFloat {
        let count = CGFloat(max(count, 1))
        let share = (room - gap * (count - 1)) / count
        return share >= 240 ? share : min(room * 0.86, 320)
    }

    private func lane(_ column: BoardColumn, _ columns: [BoardColumn]) -> some View {
        let colors = turevia.colors
        let landing = landing?.column == column.id ? landing : nil
        let others = column.cards.filter { $0.id != carried }
        return VStack(alignment: .leading, spacing: TureviaSize.gap) {
            HStack(spacing: TureviaSize.gap) {
                Text(column.title).font(turevia.font(strong: true)).accessibilityAddTraits(.isHeader)
                Text(verbatim: "\(column.cards.count)").foregroundStyle(colors.muted)
                Spacer(minLength: 0)
                if let onAdd {
                    TureviaIconButton(.add, label: "\(column.title): \(turevia.words.add)") { onAdd(column.id) }
                }
            }
            .frame(minHeight: TureviaSize.touch)
            .padding(.leading, TureviaSize.gap)
            ForEach(Array(column.cards.enumerated()), id: \.element.id) { at, card in
                if let landing, landing.at < others.count, others[landing.at].id == card.id { mark }
                self.card(card, moves(card, at, column, columns))
            }
            if let landing, landing.at >= others.count { mark }
            // Boş sütun da kartı alacak kadar yer tutar.
            // An empty column takes enough room to receive a card too.
            if column.cards.isEmpty { Color.clear.frame(height: TureviaSize.touch) }
        }
        .padding(TureviaSize.gap)
        .background(
            colors.surface.blended(with: colors.text, 0.06),
            in: RoundedRectangle(cornerRadius: TureviaSize.panelRadius))
    }

    private var mark: some View {
        Capsule().fill(turevia.colors.accent).frame(height: 3).accessibilityHidden(true)
    }

    private func card(_ card: BoardCard, _ actions: [TureviaMenuItem]) -> some View {
        let open: (() -> Void)? = onOpen.map { act in { act(card.id) } }
        return TaskFace(card: card, actions: actions, onOpen: open)
            .opacity(landing != nil && carried == card.id ? 0.4 : 1)
            .placed(in: .named(space)) { spots.cards[card.id] = $0 }
            .onDrag {
                carried = card.id
                let load = NSItemProvider()
                load.registerDataRepresentation(
                    forTypeIdentifier: cardType.identifier, visibility: .ownProcess
                ) { done in
                    done(Data(), nil)
                    return nil
                }
                return load
            }
    }

    private func moves(
        _ card: BoardCard, _ at: Int, _ own: BoardColumn, _ columns: [BoardColumn]
    ) -> [TureviaMenuItem] {
        let words = turevia.words
        let steps = [
            TureviaMenuItem(words.moveUp, icon: .arrowUp, enabled: at > 0) {
                move(card) { $0.step(card: card.id, step: .up) }
            },
            TureviaMenuItem(words.moveDown, icon: .arrowDown, enabled: at < own.cards.count - 1) {
                move(card) { $0.step(card: card.id, step: .down) }
            },
        ]
        let others = columns.filter { $0.id != own.id }.enumerated().map { place, column in
            let name = turevia.filled(words.moveTo, ["name": .text(text: column.title)])
            return TureviaMenuItem(name, separated: place == 0) {
                move(card) { $0.moveTo(card: card.id, column: column.id, at: 0) }
            }
        }
        return steps + others
    }

    private func move(_ card: BoardCard, _ act: (PhoneBoard) -> Bool) {
        let moved = withAnimation(still ? nil : .snappy) { board.change(act) }
        guard moved else { return }
        say("\(card.title): \(board.core.placeText(card: card.id))")
        onMove(card.id)
    }

    /// Parmağın altındaki sütunu ve sırayı bulur.
    /// Finds the column and the place under the finger.
    private func aim(_ point: CGPoint, _ columns: [BoardColumn]) {
        guard carried != nil else { return }
        let far = { (column: BoardColumn) -> CGFloat in
            guard let lane = spots.lanes[column.id] else { return .infinity }
            return max(lane.minX - point.x, point.x - lane.maxX, 0)
        }
        guard let near = columns.min(by: { far($0) < far($1) }) else { return }
        let above = near.cards.filter { card in
            card.id != carried && (spots.cards[card.id].map { $0.midY < point.y } ?? false)
        }
        let next = Landing(column: near.id, at: above.count)
        if next != landing { landing = next }
        // Parmak kenarda dururken pano kaymayı sürdürür.
        // While the finger rests at the edge, the board keeps scrolling.
        let edge: CGFloat = 40
        let side = point.x < edge ? -1 : point.x > spots.width - edge ? 1 : 0
        turn = turevia.language.rightToLeft ? -side : side
    }

    private func leave() {
        turn = 0
        landing = nil
    }

    private func drop(_ columns: [BoardColumn]) -> Bool {
        let card = columns.flatMap(\.cards).first { $0.id == carried }
        let place = landing
        leave()
        carried = nil
        guard let card, let place else { return false }
        move(card) { $0.moveTo(card: card.id, column: place.column, at: Int32(place.at)) }
        return true
    }

    private func slide(_ columns: [BoardColumn]) async {
        while turn != 0 {
            try? await Task.sleep(for: .milliseconds(500))
            guard !Task.isCancelled else { return }
            let now = columns.firstIndex { $0.id == shown } ?? 0
            let next = min(max(now + turn, 0), columns.count - 1)
            withAnimation(still ? nil : .snappy) { shown = columns[next].id }
        }
    }
}

private struct CardDrop: DropDelegate {
    let aim: (CGPoint) -> Void
    let leave: () -> Void
    let drop: () -> Bool

    func validateDrop(info: DropInfo) -> Bool { info.hasItemsConforming(to: [cardType]) }

    func dropUpdated(info: DropInfo) -> DropProposal? {
        aim(info.location)
        return DropProposal(operation: .move)
    }

    func dropExited(info: DropInfo) { leave() }

    func performDrop(info: DropInfo) -> Bool { drop() }
}

private struct TaskFace: View {
    @Environment(\.turevia) private var turevia
    let card: BoardCard
    let actions: [TureviaMenuItem]
    let onOpen: (() -> Void)?

    var body: some View {
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius)
        let name = turevia.filled(turevia.words.optionsOf, ["name": .text(text: card.title)])
        ZStack(alignment: .topTrailing) {
            Group {
                if let onOpen {
                    Button(action: onOpen) { facts }.buttonStyle(.plain)
                } else {
                    facts.accessibilityElement(children: .ignore)
                }
            }
            .accessibilityLabel(card.told)
            .accessibilityActions {
                ForEach(Array(actions.filter(\.enabled).enumerated()), id: \.offset) { _, item in
                    Button(item.label, action: item.action)
                }
            }
            TureviaIconMenu(.more, label: name, items: actions)
        }
        .background(turevia.colors.surface, in: shape)
        .overlay(shape.strokeBorder(turevia.colors.line))
        .contentShape(.dragPreview, shape)
    }

    private var facts: some View {
        let colors = turevia.colors
        return VStack(alignment: .leading, spacing: TureviaSize.gap) {
            // Sondaki boşluk menü düğmesinin yeridir.
            // The space at the end is the place of the menu button.
            HStack(spacing: TureviaSize.gap) {
                if let priority = card.priority {
                    Circle().fill(markTone(priority.tone).color(colors)).frame(width: 8, height: 8)
                }
                if let code = card.code {
                    Text(code).font(turevia.font(TureviaSize.smallText)).foregroundStyle(colors.muted)
                }
            }
            .padding(.trailing, TureviaSize.touch)
            Text(card.title)
                .font(turevia.font(strong: true))
                .multilineTextAlignment(.leading)
                .padding(.trailing, TureviaSize.gap * 3)
            if !card.tags.isEmpty { TureviaTags(card.tags) }
            HStack(spacing: TureviaSize.gap) {
                TureviaWrap(spacing: TureviaSize.gap * 1.5) {
                    if let due = card.due { fact(.calendar, due, colors.muted) }
                    if let steps = card.steps { fact(.check, steps, card.complete ? colors.success : colors.muted) }
                    if let comments = card.comments { fact(.comment, comments, colors.muted) }
                }
                Spacer(minLength: 0)
                if !card.people.isEmpty { TureviaPeople(card.people) }
            }
        }
        .padding(TureviaSize.gap * 1.5)
        .frame(maxWidth: .infinity, alignment: .leading)
        .contentShape(Rectangle())
    }

    private func fact(_ icon: TureviaIcon, _ text: String, _ color: Color) -> some View {
        HStack(spacing: TureviaSize.gap / 2) {
            TureviaSymbol(icon, size: 16)
            Text(text).font(turevia.font(TureviaSize.smallText))
        }
        .foregroundStyle(color)
    }
}
