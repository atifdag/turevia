import SwiftUI

private let markSize: CGFloat = 40

/// Akış: kim, ne yaptı ve ne zaman. Günlere bölünür; yeni kayıt üsttedir.
/// Timeline: who did what and when. It is divided into days with the new record on top.
///
/// - `days`: uygulamanın Rust paketinden gelen, `stream_days` ile hazırlanan günler.
///   The days that come from the app's Rust package, prepared with `stream_days`.
/// - `busy`: eski kayıtlar geliyor mu?
///   Are the older records on their way?
/// - `onOpen`: basılan ilgili kaydın kısa adını alır.
///   Takes the short name of the pressed related record.
/// - `onMore`: verilirse sonda eski kayıtları getiren düğme durur.
///   If given, there is a button at the end that brings the older records.
public struct TureviaStream: View {
    @Environment(\.turevia) private var turevia
    private let days: [StreamDay]
    private let busy: Bool
    private let onOpen: ((String) -> Void)?
    private let onMore: (() -> Void)?

    public init(
        _ days: [StreamDay],
        busy: Bool = false,
        onOpen: ((String) -> Void)? = nil,
        onMore: (() -> Void)? = nil
    ) {
        self.days = days
        self.busy = busy
        self.onOpen = onOpen
        self.onMore = onMore
    }

    public var body: some View {
        let (words, colors) = (turevia.words, turevia.colors)
        VStack(alignment: .leading, spacing: 0) {
            if days.isEmpty { Text(words.noRecords).foregroundStyle(colors.muted) }
            ForEach(Array(days.enumerated()), id: \.offset) { _, day in
                Text(day.title)
                    .font(turevia.font(strong: true))
                    .foregroundStyle(colors.muted)
                    .padding(.bottom, TureviaSize.gap)
                    .accessibilityAddTraits(.isHeader)
                ForEach(Array(day.records.enumerated()), id: \.offset) { at, record in
                    RecordRow(record: record, last: at == day.records.count - 1, onOpen: onOpen)
                }
            }
            if let onMore { TureviaButton(words.showMore, busy: busy, action: onMore) }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

private struct RecordRow: View {
    @Environment(\.turevia) private var turevia
    let record: StreamRecord
    let last: Bool
    let onOpen: ((String) -> Void)?

    var body: some View {
        HStack(alignment: .top, spacing: TureviaSize.gap * 1.5) {
            RecordMark(record: record)
            VStack(alignment: .leading, spacing: TureviaSize.gap / 2) {
                VStack(alignment: .leading, spacing: TureviaSize.gap / 2) { told }
                    .accessibilityElement(children: .combine)
                if let title = record.recordTitle {
                    if let onOpen, let id = record.recordId {
                        TureviaButton(title, icon: .file) { onOpen(id) }
                    } else {
                        Text(title).font(turevia.font(strong: true))
                    }
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.bottom, TureviaSize.gap * 2)
        .background(alignment: .topLeading) {
            // Kayıtları bağlayan çizgi, işaretin ortasından iner.
            // The line that ties the records goes down from the middle of the mark.
            if !last {
                Rectangle()
                    .fill(turevia.colors.line)
                    .frame(width: 2)
                    .padding(.top, markSize + 4)
                    .padding(.bottom, 4)
                    .padding(.leading, markSize / 2 - 1)
            }
        }
    }

    @ViewBuilder
    private var told: some View {
        let colors = turevia.colors
        sentence
        Text(record.time).font(turevia.font(TureviaSize.smallText)).foregroundStyle(colors.muted)
        ForEach(Array(record.changes.enumerated()), id: \.offset) { _, change in
            changed(change).accessibilityLabel(change.told)
        }
        if let comment = record.comment {
            Text(comment)
                .padding(TureviaSize.gap * 1.5)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(colors.background, in: RoundedRectangle(cornerRadius: TureviaSize.controlRadius))
        }
    }

    private var sentence: Text {
        guard let person = record.person else { return Text(record.title) }
        return Text(person.name).font(turevia.font(strong: true)) + Text(verbatim: " \(record.title)")
    }

    private func changed(_ change: StreamChange) -> Text {
        let size = TureviaSize.smallText
        let label = Text(verbatim: "\(change.label): ").font(turevia.font(size))
        let after = Text(change.after).font(turevia.font(size, strong: true))
        guard !change.before.isEmpty else { return label + after }
        let before = Text(change.before).font(turevia.font(size)).foregroundColor(turevia.colors.muted)
        return label + before.strikethrough() + Text(verbatim: "  ") + after
    }
}

/// Kişinin resmi ve köşesinde işin simgesi; kişi yoksa yalnız simge. Söylediklerini yazı da söyler.
/// The picture of the person with the icon of the work in its corner; only the icon if there is no
/// person. The text says the same things.
private struct RecordMark: View {
    @Environment(\.turevia) private var turevia
    let record: StreamRecord

    var body: some View {
        ZStack(alignment: .bottomTrailing) {
            if let person = record.person {
                Face(name: person.name, address: person.picture)
                    .frame(width: markSize, height: markSize, alignment: .topLeading)
                badge(20, 12)
            } else {
                badge(markSize - 4, TureviaSize.icon)
            }
        }
        .frame(width: markSize, height: markSize)
        .accessibilityHidden(true)
    }

    private func badge(_ size: CGFloat, _ icon: CGFloat) -> some View {
        let colors = turevia.colors
        let tone = markTone(record.tone)
        return TureviaSymbol(iconOf(record.icon), size: icon)
            .foregroundStyle(tone == .plain ? colors.onAccent : colors.surface)
            .frame(width: size - 4, height: size - 4)
            .background(tone == .plain ? colors.accent : tone.color(colors), in: Circle())
            .padding(2)
            .background(colors.surface, in: Circle())
    }
}
