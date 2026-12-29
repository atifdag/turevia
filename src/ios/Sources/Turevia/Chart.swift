import SwiftUI

/// Dokununca ve parmak yana kayınca değerleri okunan grafik. Düğmesi aynı değerleri tablo olarak
/// gösterir. `label` ekran okuyucuda okunan adıdır; grafiği uygulamanın Rust bölümü kurar.
/// A chart whose values are read when touched and while the finger slides sideways. Its button shows
/// the same values as a table. `label` is its name read by the screen reader; the Rust part of the
/// app builds the chart.
public struct TureviaChart: View {
    @Environment(\.turevia) private var turevia
    @State private var table = false
    private let label: String
    private let chart: PhoneChart

    public init(_ label: String, _ chart: PhoneChart) {
        self.label = label
        self.chart = chart
    }

    public var body: some View {
        let words = turevia.words
        if chart.empty {
            TureviaEmpty(words.noRecords)
        } else {
            VStack(alignment: .leading, spacing: TureviaSize.gap) {
                HStack(spacing: TureviaSize.gap) {
                    TureviaWrap(spacing: TureviaSize.gap * 2) {
                        ForEach(Array(chart.legend.enumerated()), id: \.offset) { ChartKey(entry: $1) }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    TureviaIconButton(table ? .chart : .table, label: table ? words.showChart : words.showTable) {
                        table.toggle()
                    }
                }
                if table {
                    ChartValues(label: label, chart: chart)
                } else {
                    // Çok büyük yazı eksenlere sığmaz; aynı değerleri tablo kullanıcının seçtiği
                    // boyda gösterir.
                    // Very large text does not fit on the axes; the table shows the same values in
                    // the size the user has chosen.
                    ChartPlot(label: label, chart: chart).dynamicTypeSize(...DynamicTypeSize.xxxLarge)
                }
            }
        }
    }
}

/// Serinin renkli karesi, adı ve varsa değeri.
/// The colored square of the series, its name and its value if there is one.
private struct ChartKey: View {
    @Environment(\.turevia) private var turevia
    let entry: ChartEntry

    var body: some View {
        HStack(spacing: TureviaSize.gap * 0.75) {
            RoundedRectangle(cornerRadius: 3).fill(turevia.series[Int(entry.color)]).frame(width: 12, height: 12)
            Text(entry.name).foregroundStyle(turevia.colors.muted)
            if !entry.value.isEmpty { Text(entry.value).fontWeight(.semibold) }
        }
        .accessibilityElement(children: .combine)
    }
}

/// Aynı değerlerin tablosu.
/// The table of the same values.
private struct ChartValues: View {
    let label: String
    let chart: PhoneChart

    var body: some View {
        VStack(spacing: 0) {
            if chart.kind != .ring {
                line("", chart.spots[0].entries.map(\.name)).fontWeight(.semibold).accessibilityHidden(true)
            }
            ForEach(Array(chart.spots.enumerated()), id: \.offset) { at, spot in
                if at > 0 || chart.kind != .ring { TureviaSeparator() }
                line(spot.label.isEmpty ? spot.entries[0].name : spot.label, spot.entries.map(\.value))
                    .accessibilityElement(children: .ignore)
                    .accessibilityLabel(spot.said)
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
    }

    private func line(_ name: String, _ values: [String]) -> some View {
        HStack(spacing: TureviaSize.gap) {
            Text(name).frame(maxWidth: .infinity, alignment: .leading)
            ForEach(Array(values.enumerated()), id: \.offset) { _, value in
                Text(value).monospacedDigit().frame(maxWidth: .infinity, alignment: .trailing)
            }
        }
        .padding(.vertical, TureviaSize.gap)
    }
}

/// Çizim alanı ve üstünde okunan değerler.
/// The drawing area and the values read on it.
private struct ChartPlot: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.layoutDirection) private var direction
    @ScaledMetric(relativeTo: .body) private var scale = 1.0
    @State private var active: Int?
    let label: String
    let chart: PhoneChart

    private var height: CGFloat {
        switch chart.kind {
        case .ring: return 224
        case .bars: return 40 * CGFloat(chart.spots.count) + 24
        default: return 248
        }
    }

    var body: some View {
        let last = chart.spots.count - 1
        let now = active.flatMap { $0 <= last ? $0 : nil }
        GeometryReader { room in
            let font = { turevia.fixedFont(TureviaSize.smallText * scale, strong: $0) }
            let plan = ChartPlan(chart: chart, size: room.size, rtl: direction == .rightToLeft) { text, strong in
                let size = (text as NSString).size(withAttributes: [.font: font(strong)])
                return CGSize(width: size.width.rounded(.up), height: size.height.rounded(.up))
            }
            Canvas { context, _ in
                ChartInk(plan: plan, active: now, colors: turevia.colors, series: turevia.series).draw(&context)
                for text in plan.texts {
                    let ink = text.strong ? turevia.colors.text : turevia.colors.muted
                    let own = Text(text.words).font(Font(font(text.strong) as CTFont)).foregroundColor(ink)
                    context.draw(own, in: text.place)
                }
            }
            .contentShape(Rectangle())
            .onTapGesture { point in
                // Okunan yere bir daha dokununca değerler kapanır.
                // Touching the place being read once more closes the values.
                let at = plan.spot(at: point)
                active = at == now ? nil : at
            }
            .simultaneousGesture(
                // Yukarı aşağı kaydırma sayfanındır.
                // Sliding up and down belongs to the page.
                DragGesture(minimumDistance: 12).onChanged { drag in
                    let across = abs(drag.translation.width) > abs(drag.translation.height)
                    if across, let at = plan.spot(at: drag.location) { active = at }
                }
            )
            .overlay(alignment: .center) { if chart.kind == .ring { middle(now) } }
            .overlay(alignment: .top) {
                if let now, chart.kind != .ring, !(chart.kind == .bars && chart.slots == 1) {
                    reading(chart.spots[now])
                        .frame(maxWidth: .infinity, alignment: chart.spots[now].middle > 0.5 ? .leading : .trailing)
                        .padding(.horizontal, TureviaSize.gap)
                        .allowsHitTesting(false)
                }
            }
        }
        .frame(height: height * max(scale, 1))
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(label)
        .accessibilityValue(now.map { chart.spots[$0].said } ?? "")
        .accessibilityAdjustableAction { way in
            switch way {
            case .increment: active = min((now ?? -1) + 1, last)
            case .decrement: active = max((now ?? 0) - 1, 0)
            @unknown default: break
            }
        }
    }

    /// Halkanın ortası: toplam, okunurken dilimin değeri ve adı.
    /// The middle of the ring: the total, and the value and name of the slice while reading.
    private func middle(_ now: Int?) -> some View {
        let own = now.map { chart.spots[$0].entries[0] }
        return VStack(spacing: 0) {
            Text(own?.value ?? chart.total).font(turevia.font(20, strong: true))
            if let own {
                Text(own.name).font(turevia.font(TureviaSize.smallText)).foregroundStyle(turevia.colors.muted)
            }
        }
        .allowsHitTesting(false)
    }

    /// Okunan yerin başlığı ve bütün değerleri.
    /// The label and all the values of the place being read.
    private func reading(_ spot: ChartSpot) -> some View {
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius)
        return VStack(alignment: .leading, spacing: TureviaSize.gap / 4) {
            Text(spot.label).fontWeight(.semibold)
            ForEach(Array(spot.entries.enumerated()), id: \.offset) { ChartKey(entry: $1) }
        }
        .padding(.horizontal, TureviaSize.gap * 1.5)
        .padding(.vertical, TureviaSize.gap)
        .background(turevia.colors.surface, in: shape)
        .overlay(shape.strokeBorder(turevia.colors.line))
        .shadow(color: .black.opacity(0.16), radius: 8, y: 4)
    }
}

/// Grafiğin üstündeki yazı ve yeri.
/// A text on the chart and its place.
private struct ChartText {
    let words: String
    let strong: Bool
    let place: CGRect
}

/// Yazıların ölçülerine göre çizim alanı ve yazıların yeri.
/// The drawing area by the sizes of the texts, and the places of the texts.
private struct ChartPlan {
    let chart: PhoneChart
    let rtl: Bool
    let area: CGRect
    private(set) var texts: [ChartText] = []

    var across: Bool { chart.kind == .bars }

    /// Tek serili yatay çubuğun değeri ucunda yazar, eksene gerek kalmaz.
    /// The value of a horizontal bar with one series is written at its end, no axis is needed.
    var told: Bool { across && chart.slots == 1 }

    init(chart: PhoneChart, size: CGSize, rtl: Bool, measure: (String, Bool) -> CGSize) {
        self.chart = chart
        self.rtl = rtl
        let gap = TureviaSize.gap
        if chart.kind == .ring {
            let side = min(size.width, size.height)
            area = CGRect(x: (size.width - side) / 2, y: 0, width: side, height: side)
            return
        }
        let across = chart.kind == .bars
        let told = across && chart.slots == 1
        let ticks = told ? [] : chart.ticks.map { ($0, measure($0.text, false)) }
        let labels = chart.spots.map { ($0.label, measure($0.label, false)) }
        let ends = told ? chart.spots.map { ($0.entries[0].value, measure($0.entries[0].value, true)) } : []
        let widest = { (all: [CGSize]) in all.map(\.width).max() ?? 0 }
        let row = labels.map(\.1.height).max() ?? 0
        let start = gap + (across ? min(widest(labels.map(\.1)), size.width * 0.4) : widest(ticks.map(\.1)))
        let end = told ? widest(ends.map(\.1)) + gap : gap / 2
        let top = across ? 0 : gap * 1.25
        let bottom = size.height - (told ? 0 : row + gap / 2)
        let width = max(size.width - start - end, 1)
        area = CGRect(x: rtl ? end : start, y: top, width: width, height: max(bottom - top, 1))

        let box = area
        let side = { (own: CGSize) in rtl ? box.maxX + gap : box.minX - gap - own.width }
        let add = { (into: inout [ChartText], words: String, strong: Bool, origin: CGPoint, own: CGSize) in
            into.append(ChartText(words: words, strong: strong, place: CGRect(origin: origin, size: own)))
        }
        for (tick, own) in ticks {
            let place = CGFloat(tick.place)
            let x = across ? self.x(place) - own.width / 2 : side(own)
            let y = across ? area.maxY + gap / 2 : self.y(place) - own.height / 2
            add(&texts, tick.text, false, CGPoint(x: min(max(x, 0), size.width - own.width), y: y), own)
        }
        // Yan yana sığmayan başlıklardan birkaçta biri yazılır.
        // Of labels that do not fit side by side, one in a few is written.
        let needed = (widest(labels.map(\.1)) + gap * 1.5) * CGFloat(labels.count) / area.width
        let step = across ? 1 : max(Int(needed.rounded(.up)), 1)
        for (at, (text, full)) in labels.enumerated() {
            // Uzun ad yatay çubukta genişliğin beşte ikisinde kısalır.
            // A long name is shortened at two fifths of the width in horizontal bars.
            let own = across ? CGSize(width: min(full.width, size.width * 0.4), height: full.height) : full
            let middle = CGFloat(chart.spots[at].middle)
            if across {
                let y = area.minY + area.height * middle - own.height / 2
                add(&texts, text, false, CGPoint(x: side(own), y: y), own)
            } else if at % step == 0, step == 1 || at + (step + 1) / 2 <= labels.count {
                add(&texts, text, false, CGPoint(x: self.x(middle) - own.width / 2, y: area.maxY + gap / 2), own)
            }
        }
        for (at, (text, own)) in ends.enumerated() {
            let bar = chart.bars.first { $0.label == at }
            let tip = self.x(CGFloat(bar.map { max($0.start, $0.end) } ?? 0))
            let y = area.minY + area.height * CGFloat(chart.spots[at].middle) - own.height / 2
            add(&texts, text, true, CGPoint(x: rtl ? tip - gap - own.width : tip + gap, y: y), own)
        }
    }

    /// Baştan uzaklığın yatay yeri; sağdan sola dilde sağdan sayılır.
    /// The horizontal place of a distance from the start; counted from the right in a right to left
    /// language.
    func x(_ part: CGFloat) -> CGFloat { area.minX + area.width * (rtl ? 1 - part : part) }

    func y(_ part: CGFloat) -> CGFloat { area.maxY - area.height * part }

    /// Parmağın altındaki yer.
    /// The place under the finger.
    func spot(at point: CGPoint) -> Int? {
        if chart.kind == .ring {
            let (x, y) = (point.x - area.midX, point.y - area.midY)
            guard (0.25...0.55).contains(hypot(x, y) / area.width) else { return nil }
            let turn = atan2(x, -y) / (2 * .pi)
            let own = Float(turn < 0 ? turn + 1 : turn)
            return chart.slices.first { own >= $0.start && own < $0.end }.map { Int($0.spot) }
        }
        let part: CGFloat
        if across {
            part = (point.y - area.minY) / area.height
        } else {
            part = (rtl ? area.maxX - point.x : point.x - area.minX) / area.width
        }
        return min(max(Int(part * CGFloat(chart.spots.count)), 0), chart.spots.count - 1)
    }
}

/// Grafiği tuvale çizer.
/// Draws the chart on the canvas.
private struct ChartInk {
    let plan: ChartPlan
    let active: Int?
    let colors: TureviaColors
    let series: [Color]

    private var chart: PhoneChart { plan.chart }
    private var area: CGRect { plan.area }

    func draw(_ context: inout GraphicsContext) {
        switch chart.kind {
        case .ring: ring(&context)
        case .lines, .areas: lines(&context)
        default:
            shade(&context)
            grid(&context)
            bars(&context)
        }
    }

    /// Okunan yerin zemini.
    /// The ground of the place being read.
    private func shade(_ context: inout GraphicsContext) {
        guard let active else { return }
        let middle = CGFloat(chart.spots[active].middle)
        let band = (plan.across ? area.height : area.width) / CGFloat(chart.spots.count)
        let own = plan.across
            ? CGRect(x: area.minX, y: area.minY + area.height * middle - band / 2, width: area.width, height: band)
            : CGRect(x: plan.x(middle) - band / 2, y: area.minY, width: band, height: area.height)
        context.fill(Path(own), with: .color(colors.text.opacity(0.06)))
    }

    private func straight(_ context: inout GraphicsContext, _ from: CGPoint, _ to: CGPoint, _ color: Color) {
        let path = Path { line in
            line.move(to: from)
            line.addLine(to: to)
        }
        context.stroke(path, with: .color(color), lineWidth: 1)
    }

    private func grid(_ context: inout GraphicsContext) {
        for tick in chart.ticks where !plan.told || tick.zero {
            let color = tick.zero ? colors.control : colors.line
            let (x, y) = (plan.x(CGFloat(tick.place)), plan.y(CGFloat(tick.place)))
            if plan.across {
                straight(&context, CGPoint(x: x, y: area.minY), CGPoint(x: x, y: area.maxY), color)
            } else {
                straight(&context, CGPoint(x: area.minX, y: y), CGPoint(x: area.maxX, y: y), color)
            }
        }
    }

    private func bars(_ context: inout GraphicsContext) {
        let (between, slots): (CGFloat, CGFloat) = (2, CGFloat(chart.slots))
        let band = (plan.across ? area.height : area.width) / CGFloat(chart.spots.count)
        let inner = plan.across ? band - TureviaSize.gap : band * 0.72
        let thick = min(max((inner - between * (slots - 1)) / slots, 1), 24)
        let used = thick * slots + between * (slots - 1)
        for bar in chart.bars {
            let side = band * CGFloat(bar.label) + (band - used) / 2 + CGFloat(bar.slot) * (thick + between)
            let up = bar.end > bar.start
            let round: CGFloat = bar.outer ? 4 : 0
            let shape: CGRect
            let corners: RectangleCornerRadii
            if plan.across {
                let (from, to) = (plan.x(CGFloat(bar.start)), plan.x(CGFloat(bar.end)))
                shape = CGRect(x: min(from, to), y: area.minY + side, width: max(abs(to - from), 1), height: thick)
                corners = to > from
                    ? RectangleCornerRadii(bottomTrailing: round, topTrailing: round)
                    : RectangleCornerRadii(topLeading: round, bottomLeading: round)
            } else {
                let (from, to) = (plan.y(CGFloat(bar.start)), plan.y(CGFloat(bar.end)))
                // Üst üste duran parçaları ince bir aralık ayırır.
                // A thin gap parts the pieces on top of each other.
                let gap = bar.outer || abs(to - from) <= 3 ? 0 : between
                let left = plan.rtl ? area.maxX - side - thick : area.minX + side
                let top = min(from, to) + (up ? gap : 0)
                shape = CGRect(x: left, y: top, width: thick, height: max(abs(to - from) - gap, 1))
                corners = up
                    ? RectangleCornerRadii(topLeading: round, topTrailing: round)
                    : RectangleCornerRadii(bottomLeading: round, bottomTrailing: round)
            }
            let path = Path(roundedRect: shape, cornerRadii: corners)
            context.fill(path, with: .color(series[Int(bar.color)]))
        }
    }

    private func place(_ point: ChartPoint) -> CGPoint {
        CGPoint(x: plan.x(CGFloat(point.x)), y: plan.y(CGFloat(point.y)))
    }

    private func dot(_ context: inout GraphicsContext, _ color: Int32, _ point: ChartPoint) {
        let center = place(point)
        // Kart rengindeki halka noktayı altındaki çizgiden ayırır.
        // The ring in the color of the card parts the dot from the line under it.
        for (radius, ink) in [(6.0, colors.surface), (4.0, series[Int(color)])] {
            let box = CGRect(x: center.x - radius, y: center.y - radius, width: radius * 2, height: radius * 2)
            context.fill(Path(ellipseIn: box), with: .color(ink))
        }
    }

    private func lines(_ context: inout GraphicsContext) {
        let path = { (run: ChartRun) in Path { $0.addLines(run.points.map(place)) } }
        if chart.kind == .areas {
            let zero = plan.y(CGFloat(chart.ticks.first { $0.zero }?.place ?? 0))
            for run in chart.runs {
                guard let first = run.points.first, let last = run.points.last else { continue }
                var wash = path(run)
                wash.addLine(to: CGPoint(x: plan.x(CGFloat(last.x)), y: zero))
                wash.addLine(to: CGPoint(x: plan.x(CGFloat(first.x)), y: zero))
                wash.closeSubpath()
                context.fill(wash, with: .color(series[Int(run.color)].opacity(0.1)))
            }
        }
        grid(&context)
        let style = StrokeStyle(lineWidth: 2, lineCap: .round, lineJoin: .round)
        for run in chart.runs { context.stroke(path(run), with: .color(series[Int(run.color)]), style: style) }
        for run in chart.runs where run.points.count == 1 { dot(&context, run.color, run.points[0]) }
        if let active {
            let x = plan.x(CGFloat(chart.spots[active].middle))
            straight(&context, CGPoint(x: x, y: area.minY), CGPoint(x: x, y: area.maxY), colors.control)
            for own in chart.spots[active].dots { dot(&context, own.color, own.points[0]) }
        } else {
            // Okunmuyorken her serinin son noktası görünür.
            // While not reading, the last point of each series is seen.
            let ends = Dictionary(chart.runs.map { ($0.color, $0.points[$0.points.count - 1]) }) { $1 }
            for (color, point) in ends { dot(&context, color, point) }
        }
    }

    private func ring(_ context: inout GraphicsContext) {
        let center = CGPoint(x: area.midX, y: area.midY)
        for slice in chart.slices {
            let angle = { (turn: Float) in Angle(degrees: Double(turn) * 360 - 90) }
            let path = Path { path in
                let (outer, inner) = (area.width * 0.49, area.width * 0.33)
                let (start, end) = (angle(slice.start), angle(slice.end))
                path.addArc(center: center, radius: outer, startAngle: start, endAngle: end, clockwise: false)
                path.addArc(center: center, radius: inner, startAngle: end, endAngle: start, clockwise: true)
                path.closeSubpath()
            }
            let faded = active != nil && active != Int(slice.spot)
            context.fill(path, with: .color(series[Int(slice.color)].opacity(faded ? 0.4 : 1)))
            context.stroke(path, with: .color(colors.surface), lineWidth: 2)
        }
    }
}

/// Özet kartı: değerin adı, kendisi, öncekine göre değişimi ve eğilimi. Değişimin yönünü ok, iyi veya
/// kötü olduğunu renk anlatır. `values` eğilim çizgisinin değerleridir, eskiden yeniye.
/// Summary card: the name of the value, the value itself, its change compared with the one before and
/// its trend. The arrow tells the direction of the change and the color whether it is good or bad.
/// `values` are the values of the trend line, from old to new.
public struct TureviaSummary: View {
    @Environment(\.turevia) private var turevia
    private let label: String
    private let value: String
    private let change: PhoneChange?
    private let values: [Int64]

    public init(_ label: String, value: String, change: PhoneChange? = nil, values: [Int64] = []) {
        self.label = label
        self.value = value
        self.change = change
        self.values = values
    }

    public var body: some View {
        TureviaCard {
            Text(label).font(turevia.font(16, strong: true)).foregroundStyle(turevia.colors.accent)
            HStack(spacing: TureviaSize.gap * 3) {
                VStack(alignment: .leading, spacing: 0) {
                    Text(value).font(turevia.font(TureviaSize.title, strong: true))
                    if let change { line(change) }
                }
                .layoutPriority(1)
                if values.count > 1 {
                    Trend(points: trendPoints(values: values)).frame(maxWidth: .infinity).frame(height: 40)
                }
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(said)
    }

    private var said: String {
        guard let change else { return "\(label): \(value)" }
        let words = turevia.words
        let way = change.percent == 0 ? "" : (change.percent > 0 ? words.increase : words.decrease) + " "
        return "\(label): \(value), \(way)\(written(change)) \(change.about)"
    }

    private func written(_ change: PhoneChange) -> String {
        let value = ["value": TextValue.number(number: abs(change.percent))]
        return fillText(text: turevia.words.percent, language: turevia.language, values: value)
    }

    private func line(_ change: PhoneChange) -> some View {
        let colors = turevia.colors
        let ink = change.percent == 0 ? colors.muted : (change.good ? colors.success : colors.danger)
        return HStack(spacing: TureviaSize.gap / 2) {
            if change.percent != 0 { TureviaSymbol(change.percent > 0 ? .arrowUp : .arrowDown, size: 16) }
            Text(written(change)).fontWeight(.semibold)
            Text(change.about).foregroundStyle(colors.muted)
        }
        .foregroundStyle(ink)
    }
}

private struct Trend: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.layoutDirection) private var direction
    let points: [ChartPoint]

    var body: some View {
        Canvas { context, size in
            let places = points.map { point in
                let x = CGFloat(direction == .rightToLeft ? 1 - point.x : point.x)
                return CGPoint(x: size.width * x, y: 1 + (size.height - 2) * CGFloat(1 - point.y))
            }
            let style = StrokeStyle(lineWidth: 2, lineCap: .round, lineJoin: .round)
            context.stroke(Path { $0.addLines(places) }, with: .color(turevia.colors.accent), style: style)
        }
    }
}
