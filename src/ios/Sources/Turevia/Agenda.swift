import SwiftUI

private let lanes = 3
/// Olayların yazıyla çizildiği en dar yer.
/// The narrowest place where the events are drawn with their texts.
private let writtenFrom: CGFloat = 640

/// Olay takvimi. Yana kaydırmak ayı değiştirir. Dar ekranda olaylar çizgiye iner ve seçili günün
/// olayları takvimin altında yazar; geniş ekranda güne basınca pencerede açılır.
/// Event calendar. Swiping sideways changes the month. On a narrow screen the events shrink to lines
/// and those of the chosen day are written below the calendar; on a wide screen they open in a window
/// when the day is pressed.
///
/// - `onOpen`: basılan olayın kısa adını alır.
///   Takes the short name of the pressed event.
public struct TureviaAgendaView: View {
    @Environment(\.turevia) private var turevia
    @State private var width: CGFloat = 0
    @State private var open = false
    private let agenda: TureviaScreenData<PhoneAgenda>
    private let today: Day
    private let onOpen: ((String) -> Void)?

    public init(_ agenda: TureviaScreenData<PhoneAgenda>, today: Day, onOpen: ((String) -> Void)? = nil) {
        self.agenda = agenda
        self.today = today
        self.onOpen = onOpen
    }

    public var body: some View {
        let month = agenda.read { $0.month(language: turevia.language, today: today) }
        let written = width >= writtenFrom
        VStack(alignment: .leading, spacing: TureviaSize.gap) {
            head(month)
            grid(month, written)
            if !written {
                Text(month.day).font(turevia.font(16, strong: true)).accessibilityAddTraits(.isHeader)
                Events(events: month.events, onOpen: onOpen)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .placed(in: .local) { width = $0.width }
        .follows(agenda)
        .tureviaDialog(month.day, isPresented: $open) {
            Events(events: month.events, onOpen: opening)
        }
    }

    /// Pencerede basılan olay açılırken pencere kapanır.
    /// The window closes as an event pressed in it opens.
    private var opening: ((String) -> Void)? {
        guard let onOpen else { return nil }
        return { id in
            open = false
            onOpen(id)
        }
    }

    private func head(_ month: AgendaMonth) -> some View {
        let words = turevia.words
        return HStack(spacing: 0) {
            Text(month.title)
                .font(turevia.font(TureviaSize.title, strong: true))
                .frame(maxWidth: .infinity, alignment: .leading)
                .accessibilityAddTraits(.isHeader)
            TureviaIconButton(.chevronStart, label: words.previousMonth) { turn(-1) }
            TureviaButton(words.today, kind: .quiet) { agenda.change { $0.go(day: today) } }
            TureviaIconButton(.chevronEnd, label: words.nextMonth) { turn(1) }
        }
    }

    private func grid(_ month: AgendaMonth, _ written: Bool) -> some View {
        VStack(spacing: 0) {
            // Günün tam adını hücresi okur.
            // The full name of the day is read by its cell.
            HStack(spacing: 0) {
                ForEach(Array(month.weekdays.enumerated()), id: \.offset) { _, name in
                    Text(name)
                        .font(turevia.font(TureviaSize.smallText))
                        .foregroundStyle(turevia.colors.muted)
                        .frame(maxWidth: .infinity)
                }
            }
            .padding(.vertical, TureviaSize.gap)
            .accessibilityHidden(true)
            ForEach(Array(month.weeks.enumerated()), id: \.offset) { _, week in
                TureviaSeparator()
                WeekRow(week: week, written: written) { day in
                    agenda.change { $0.go(day: day) }
                    open = written
                }
            }
        }
        .panel()
        .simultaneousGesture(
            DragGesture(minimumDistance: 24).onEnded { move in
                let (across, down) = (move.translation.width, move.translation.height)
                guard abs(across) > TureviaSize.touch, abs(across) > abs(down) * 2 else { return }
                turn((across < 0) != turevia.language.rightToLeft ? 1 : -1)
            }
        )
    }

    private func turn(_ months: Int32) {
        agenda.change { $0.turn(months: months) }
        say(agenda.core.month(language: turevia.language, today: today).title)
    }
}

/// Haftanın günleri ve üstlerinden geçen olaylar.
/// The days of a week and the events that go over them.
private struct WeekRow: View {
    // Yazı büyüdükçe satırlar da büyür.
    // The rows grow as the text grows.
    @ScaledMetric private var grown: CGFloat = 1
    let week: AgendaWeek
    let written: Bool
    let choose: (Day) -> Void

    var body: some View {
        let lane = written ? 22 * grown : 6
        WeekLayout(head: 34 * grown, lane: lane, foot: written ? 20 * grown : TureviaSize.gap) {
            ForEach(Array(week.days.enumerated()), id: \.offset) { at, day in
                DayCell(day: day, written: written) { choose(day.day) }
                    .layoutValue(key: DaySpanKey.self, value: DaySpan(from: at, to: at, lane: nil))
            }
            ForEach(Array(week.strips.enumerated()), id: \.offset) { _, strip in
                Strip(strip: strip, written: written)
                    .layoutValue(
                        key: DaySpanKey.self,
                        value: DaySpan(from: Int(strip.from), to: Int(strip.to), lane: Int(strip.lane)))
                    .allowsHitTesting(false)
            }
        }
    }
}

/// Satırda kaplanan günler; `lane` olmayan hücre bütün boyu kaplar.
/// The days covered in the row; a cell without `lane` covers the whole height.
private struct DaySpan {
    let from: Int
    let to: Int
    let lane: Int?
}

private struct DaySpanKey: LayoutValueKey {
    static let defaultValue = DaySpan(from: 0, to: 0, lane: nil)
}

private struct WeekLayout: Layout {
    let head: CGFloat
    let lane: CGFloat
    let foot: CGFloat

    private var height: CGFloat { head + lane * CGFloat(lanes) + foot }

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        CGSize(width: proposal.replacingUnspecifiedDimensions().width, height: height)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        let day = bounds.width / 7
        for subview in subviews {
            let span = subview[DaySpanKey.self]
            let down = span.lane.map { head + lane * CGFloat($0) } ?? 0
            let size = CGSize(width: day * CGFloat(span.to - span.from + 1), height: span.lane == nil ? height : lane)
            subview.place(
                at: CGPoint(x: bounds.minX + day * CGFloat(span.from), y: bounds.minY + down),
                proposal: ProposedViewSize(size))
        }
    }
}

private struct DayCell: View {
    @Environment(\.turevia) private var turevia
    @ScaledMetric private var side: CGFloat = 28
    let day: AgendaDay
    let written: Bool
    let choose: () -> Void

    var body: some View {
        let colors = turevia.colors
        Button(action: choose) {
            VStack(spacing: 0) {
                Text(verbatim: "\(day.day.day)")
                    .font(turevia.font(strong: day.today || day.chosen))
                    .foregroundStyle(day.today ? colors.onAccent : day.inside ? colors.text : colors.muted)
                    .frame(width: side, height: side)
                    .background(day.today ? colors.accent : .clear, in: Circle())
                Spacer(minLength: 0)
                if written, let more = day.more {
                    Text(more).font(turevia.font(11)).foregroundStyle(colors.muted).lineLimit(1)
                }
            }
            .padding(.vertical, TureviaSize.gap / 2)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(day.chosen ? colors.selected : .clear)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(day.told)
        .accessibilityAddTraits(day.chosen ? .isSelected : [])
    }
}

/// Olayın haftadaki çizgisi. Günün hücresi olayını okuduğundan ekran okuyucu bunu atlar.
/// The line of an event in the week. The screen reader skips it because the cell of the day reads the
/// event.
private struct Strip: View {
    @Environment(\.turevia) private var turevia
    let strip: AgendaStrip
    let written: Bool

    var body: some View {
        let colors = turevia.colors
        let color = turevia.series[Int(strip.color)]
        let round = TureviaSize.smallRadius
        let (start, end) = (strip.starts ? round : 0, strip.ends ? round : 0)
        let corners = RectangleCornerRadii(
            topLeading: start, bottomLeading: start, bottomTrailing: end, topTrailing: end)
        HStack(spacing: 0) {
            if written {
                if strip.starts { color.frame(width: 3) }
                Text([strip.time, strip.title].compactMap { $0 }.joined(separator: " "))
                    .font(turevia.font(11))
                    .foregroundStyle(colors.text)
                    .lineLimit(1)
                    .padding(.horizontal, 3)
            }
            Spacer(minLength: 0)
        }
        .frame(maxHeight: .infinity)
        .background(written ? colors.surface.blended(with: color, tagTint) : color)
        .clipShape(UnevenRoundedRectangle(cornerRadii: corners))
        .padding(.leading, strip.starts ? 2 : 0)
        .padding(.trailing, strip.ends ? 2 : 0)
        .padding(.bottom, 2)
        .accessibilityHidden(true)
    }
}

private struct Events: View {
    @Environment(\.turevia) private var turevia
    let events: [AgendaEvent]
    let onOpen: ((String) -> Void)?

    var body: some View {
        if events.isEmpty { TureviaEmpty(turevia.words.noEvents, icon: .calendar) }
        ForEach(events, id: \.id) { event in
            if let onOpen {
                Button { onOpen(event.id) } label: { row(event) }.buttonStyle(.plain)
            } else {
                row(event).accessibilityElement(children: .combine)
            }
        }
    }

    private func row(_ event: AgendaEvent) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(event.title).font(turevia.font(strong: true)).multilineTextAlignment(.leading)
            Text(event.when).font(turevia.font(TureviaSize.smallText)).foregroundStyle(turevia.colors.muted)
        }
        .padding(.leading, 4 + TureviaSize.gap * 1.5)
        .overlay(alignment: .leading) { Capsule().fill(turevia.series[Int(event.color)]).frame(width: 4) }
        .padding(TureviaSize.gap * 1.5)
        .frame(maxWidth: .infinity, minHeight: TureviaSize.touch, alignment: .leading)
        .panel()
        .contentShape(Rectangle())
    }
}
