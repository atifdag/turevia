import SwiftUI

/// Takvimden seçilen gün; `first` ve `last` seçilebilen ilk ve son gündür.
/// The day chosen from the calendar; `first` and `last` are the first and last days that can be
/// chosen.
public struct TureviaDayPick {
    let day: Day?
    let first: Day?
    let last: Day?
    let onPick: (Day) -> Void

    public init(_ day: Day?, first: Day? = nil, last: Day? = nil, onPick: @escaping (Day) -> Void) {
        self.day = day
        self.first = first
        self.last = last
        self.onPick = onPick
    }
}

/// Saat tekerleğinden seçilen saat.
/// The time chosen from the time wheel.
public struct TureviaTimePick {
    let time: Moment?
    let onPick: (Moment) -> Void

    public init(_ time: Moment?, onPick: @escaping (Moment) -> Void) {
        self.time = time
        self.onPick = onPick
    }
}

/// Tarih, saat veya ikisinin kutusu. Yazılır; yanındaki düğme telefonun takvimini ve saatini açar.
/// Box for a date, a time or both. It is typed into; the button next to it opens the phone's
/// calendar and time wheel.
///
/// `date` ve `time` birlikte verilirse ikisi aynı pencerede seçilir.
/// If `date` and `time` are both given, both are chosen in the same window.
public struct TureviaDateBox: View {
    @Environment(\.turevia) private var turevia
    @State private var open = false
    private let naming: TureviaNaming
    private let entry: Entry
    private let date: TureviaDayPick?
    private let time: TureviaTimePick?
    private let onSubmit: (() -> Void)?

    public init(
        _ naming: TureviaNaming,
        text: Binding<String>,
        date: TureviaDayPick? = nil,
        time: TureviaTimePick? = nil,
        onSubmit: (() -> Void)? = nil
    ) {
        self.init(naming, entry: Entry(text), date: date, time: time, onSubmit: onSubmit)
    }

    init(
        _ naming: TureviaNaming,
        entry: Entry,
        date: TureviaDayPick?,
        time: TureviaTimePick?,
        onSubmit: (() -> Void)?
    ) {
        self.naming = naming
        self.entry = entry
        self.date = date
        self.time = time
        self.onSubmit = onSubmit
    }

    public var body: some View {
        let words = turevia.words
        Noted(naming: naming) {
            // Rakam klavyesinde gün ile ay arasındaki nokta ve saatin iki noktası bulunmaz.
            // A digits keyboard has neither the dot between day and month nor the colon of the time.
            let look = EntryLook(plain: true, leftToRight: true)
            EntryBox(naming: naming, entry: entry, look: look, onSubmit: onSubmit) {
                EmptyView()
            } trailing: {
                let label = date == nil ? words.chooseTime : words.chooseDate
                TureviaIconButton(date == nil ? .clock : .calendar, label: "\(label): \(naming.label)") {
                    open = true
                }
            }
        }
        .sheet(isPresented: $open) {
            MomentWindow(title: naming.label, date: date, time: time) { _ = entry.edit("", 0) }
        }
    }
}

private struct MomentWindow: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.dismiss) private var dismiss
    @State private var chosen: Date
    private let title: String
    private let date: TureviaDayPick?
    private let time: TureviaTimePick?
    private let clear: () -> Void
    private let allowed: ClosedRange<Date>

    init(title: String, date: TureviaDayPick?, time: TureviaTimePick?, clear: @escaping () -> Void) {
        self.title = title
        self.date = date
        self.time = time
        self.clear = clear
        let first = moment(date?.first ?? Day(year: 1900, month: 1, day: 1), nil)
        let last = moment(
            date?.last ?? Day(year: 2100, month: 12, day: 31), Moment(hour: 23, minute: 59))
        allowed = first...last
        let now = Date()
        // Yalnız saat seçilirken gün sabittir; saatlerin ileri alındığı günde atlanan saat böyle de
        // seçilir.
        // The day is fixed while only a time is chosen; an hour skipped on the day the clocks go
        // forward can still be chosen this way.
        let day = date == nil ? Day(year: 2001, month: 1, day: 1) : date?.day ?? now.day
        _chosen = State(initialValue: min(max(moment(day, time?.time ?? now.time), first), last))
    }

    var body: some View {
        let words = turevia.words
        NavigationStack {
            ScrollView {
                VStack(spacing: TureviaSize.gap * 2) {
                    if date == nil {
                        DatePicker(title, selection: $chosen, displayedComponents: .hourAndMinute)
                            .datePickerStyle(.wheel)
                    } else {
                        let parts: DatePickerComponents = time == nil ? .date : [.date, .hourAndMinute]
                        DatePicker(title, selection: $chosen, in: allowed, displayedComponents: parts)
                            .datePickerStyle(.graphical)
                    }
                    HStack {
                        TureviaButton(words.clear, kind: .quiet) {
                            clear()
                            dismiss()
                        }
                        if date != nil {
                            TureviaButton(words.today, kind: .quiet) { chosen = Date() }
                                .disabled(!allowed.contains(Date()))
                        }
                        Spacer()
                        TureviaButton(words.ok, kind: .primary) {
                            date?.onPick(chosen.day)
                            time?.onPick(chosen.time)
                            dismiss()
                        }
                    }
                }
                .labelsHidden()
                .padding(TureviaSize.gap * 2)
            }
            .background(turevia.colors.surface)
            .sheetTitle(title) { dismiss() }
        }
        .presentationDetents(date == nil ? [.medium] : [.large])
    }
}

/// Günler miladi takvimle sayılır; telefon başka takvime ayarlı olsa da aynı gün kalır.
/// Days are counted with the Gregorian calendar; the day stays the same even if the phone is set to
/// another calendar.
private let gregorian = Calendar(identifier: .gregorian)

private func moment(_ day: Day, _ time: Moment?) -> Date {
    let parts = DateComponents(
        year: Int(day.year), month: Int(day.month), day: Int(day.day),
        hour: Int(time?.hour ?? 0), minute: Int(time?.minute ?? 0))
    return gregorian.date(from: parts) ?? Date()
}

extension Date {
    fileprivate var day: Day {
        let parts = gregorian.dateComponents([.year, .month, .day], from: self)
        return Day(year: Int32(parts.year ?? 1), month: Int32(parts.month ?? 1), day: Int32(parts.day ?? 1))
    }

    fileprivate var time: Moment {
        let parts = gregorian.dateComponents([.hour, .minute], from: self)
        return Moment(hour: Int32(parts.hour ?? 0), minute: Int32(parts.minute ?? 0))
    }
}

extension Language {
    /// Dilin telefondaki karşılığı: haftanın ilk günü, rakamlar ve saatin yazımı.
    /// The language on the phone: the first day of the week, the digits and how the time is written.
    var locale: Locale {
        // Ad olduğu gibi okunur: ICU yazımına çevrilince rakamların türü bozulur, sistemin takvimi de
        // uygulamayı kapatır.
        // The name is read as it is: turning it into the ICU form spoils the kind of digits, and the
        // system's calendar then crashes the app.
        var parts = Locale.Components(identifier: phoneId)
        parts.hourCycle = twelveHours ? .oneToTwelve : .zeroToTwentyThree
        return Locale(components: parts)
    }

    var calendar: Calendar {
        var calendar = Calendar(identifier: .gregorian)
        calendar.locale = locale
        calendar.firstWeekday = locale.firstDayOfWeek.position
        return calendar
    }
}

extension Locale.Weekday {
    /// Takvimin saydığı sıra; pazar birdir.
    /// The order the calendar counts in; Sunday is one.
    fileprivate var position: Int {
        switch self {
        case .sunday: return 1
        case .monday: return 2
        case .tuesday: return 3
        case .wednesday: return 4
        case .thursday: return 5
        case .friday: return 6
        case .saturday: return 7
        @unknown default: return 2
        }
    }
}
