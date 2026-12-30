import SwiftUI
import UIKit

/// Yazışma: sohbetler ve açık sohbetin iletileri. Bütün sayfayı kaplar ve kendi içinde kayar;
/// `TureviaApp` içinde `fixed` ile kullanılır.
/// Chat: the conversations and the messages of the open one. It covers the whole page and scrolls
/// inside itself; in `TureviaApp` it is used with `fixed`.
///
/// - `today`: günlerin adı için bugün.
///   Today, for the names of the days.
/// - `onRetry`: sohbetin ve gönderilemeyen iletinin kısa adını alır.
///   Takes the short names of the chat and of the message that could not be sent.
/// - `onSend`: sohbetin kısa adını ve yazılanı alır; iletiyi eklemek ve göndermek uygulamanındır.
///   Takes the short name of the chat and what was written; adding and sending the message belong to
///   the app.
public struct TureviaChat: View {
    @Environment(\.turevia) private var turevia
    // Yarım kalan yazı, başka sohbete geçip dönünce durur.
    // Unfinished text stays after going to another chat and coming back.
    @State private var drafts: [String: String] = [:]
    private let chats: TureviaScreenData<PhoneChats>
    private let today: Day
    private let onRetry: (_ chat: String, _ message: String) -> Void
    private let onSend: (_ chat: String, _ text: String) -> Void

    public init(
        _ chats: TureviaScreenData<PhoneChats>,
        today: Day,
        onRetry: @escaping (_ chat: String, _ message: String) -> Void = { _, _ in },
        onSend: @escaping (_ chat: String, _ text: String) -> Void
    ) {
        self.chats = chats
        self.today = today
        self.onRetry = onRetry
        self.onSend = onSend
    }

    public var body: some View {
        let (words, language) = (turevia.words, turevia.language)
        let page = chats.read { $0.page(language: language, today: today) }
        InboxFrame(open: page != nil, back: close) {
            InboxList(
                lines: chats.read { $0.lines(language: language, today: today) },
                empty: (.search, words.noResults),
                onSearch: { text in chats.change { $0.search(query: text) } },
                onOpen: { id in chats.change { $0.open(id: id) } }
            ) {
                EmptyView()
            } filters: {
                TureviaSegments(
                    words.filter,
                    options: [(value: false, name: words.all), (value: true, name: words.unread)],
                    selection: Binding(
                        get: { chats.read { $0.showsUnread() } },
                        set: { unread in chats.change { $0.showUnread(unread: unread) } }
                    )
                )
            }
        } page: { beside in
            if let page {
                VStack(spacing: TureviaSize.gap) {
                    InboxHead(name: page.name, back: beside ? nil : close)
                    TureviaSeparator()
                    Messages(page: page) { onRetry(page.id, $0) }.id(page.id)
                    Composer(draft: draft(page.id)) { onSend(page.id, $0) }.id(page.id)
                }
            } else {
                InboxNone(text: words.chooseChat)
            }
        }
        .follows(chats)
    }

    private func close() { chats.change { $0.open(id: nil) } }

    private func draft(_ id: String) -> Binding<String> {
        Binding(get: { drafts[id] ?? "" }, set: { drafts[id] = $0 })
    }
}

private struct Messages: View {
    @Environment(\.accessibilityReduceMotion) private var still
    @State private var atEnd = true
    let page: ChatPage
    let onRetry: (String) -> Void
    private let end = "turevia.end"

    var body: some View {
        let last = page.groups.last
        ScrollViewReader { scrolling in
            ScrollView {
                LazyVStack(spacing: 0) {
                    ForEach(page.groups, id: \.messages.first?.id) { run in
                        Run(run: run, onRetry: onRetry)
                    }
                    Color.clear
                        .frame(height: 1)
                        .id(end)
                        .onAppear { atEnd = true }
                        .onDisappear { atEnd = false }
                }
            }
            .defaultScrollAnchor(.bottom)
            .scrollDismissesKeyboard(.interactively)
            .accessibilityElement(children: .contain)
            .accessibilityLabel(page.name)
            .onChange(of: last?.messages.last?.id) {
                if let from = last?.from, let text = last?.messages.last?.text { say("\(from): \(text)") }
                // En sondaki veya kendi yazan yeni iletiyi görür; yukarıda okuyanın yeri değişmez.
                // Someone at the end, or the one who writes, sees the new message; the place of someone
                // reading above does not change.
                guard atEnd || last?.from == nil else { return }
                withAnimation(still ? nil : .easeOut(duration: 0.2)) { scrolling.scrollTo(end, anchor: .bottom) }
            }
        }
    }
}

/// Aynı kişinin art arda yazdıkları; günün ilkiyse günü de gösterir.
/// What the same person wrote in a row; it also shows the day if it is the first of the day.
private struct Run: View {
    @Environment(\.turevia) private var turevia
    let run: ChatRun
    let onRetry: (String) -> Void

    var body: some View {
        let own = run.from == nil
        VStack(alignment: own ? .trailing : .leading, spacing: TureviaSize.gap / 2) {
            if let day = run.day {
                Text(day)
                    .foregroundStyle(turevia.colors.muted)
                    .frame(maxWidth: .infinity)
                    .accessibilityAddTraits(.isHeader)
            }
            if let from = run.from { Text(from).font(turevia.font(TureviaSize.smallText, strong: true)) }
            ForEach(run.messages, id: \.id) { message in
                bubble(message, own)
                if message.failed {
                    TureviaButton(turevia.words.retry, kind: .quiet, icon: .refresh) { onRetry(message.id) }
                }
            }
        }
        .font(turevia.font(TureviaSize.smallText))
        .frame(maxWidth: .infinity, alignment: own ? .trailing : .leading)
        .padding(.top, TureviaSize.gap * 2)
    }

    private func bubble(_ message: ChatLine, _ own: Bool) -> some View {
        let colors = turevia.colors
        let copy = TureviaMenuItem(turevia.words.copy, icon: .copy) { UIPasteboard.general.string = message.text }
        return TureviaContextMenu([copy]) {
            VStack(alignment: own ? .trailing : .leading, spacing: 2) {
                Text(message.text)
                    .font(turevia.font())
                    .ownDirection(of: message.text)
                    .foregroundStyle(own ? colors.onAccent : colors.text)
                    .padding(.horizontal, TureviaSize.gap * 1.5)
                    .padding(.vertical, TureviaSize.gap)
                    .background(
                        own ? colors.accent : colors.selected,
                        in: RoundedRectangle(cornerRadius: TureviaSize.panelRadius))
                Text(message.note).foregroundStyle(message.failed ? colors.danger : colors.muted)
            }
        }
        .frame(maxWidth: 320, alignment: own ? .trailing : .leading)
    }
}

/// İleti kutusu. Takılı klavyede Enter gönderir, Shift ile alt satıra geçer.
/// The message box. On an attached keyboard Enter sends and goes to the next line with Shift.
private struct Composer: View {
    @Environment(\.turevia) private var turevia
    @Binding var draft: String
    let onSend: (String) -> Void

    var body: some View {
        HStack(alignment: .bottom, spacing: TureviaSize.gap) {
            EntryBox(
                naming: TureviaNaming(turevia.words.writeMessage),
                entry: Entry($draft),
                look: EntryLook(kind: .long, lines: 1...5),
                onSubmit: send
            ) {
                EmptyView()
            } trailing: {
                EmptyView()
            }
            TureviaIconButton(.send, label: turevia.words.send, kind: .primary, action: send)
                .disabled(written.isEmpty)
        }
    }

    private var written: String { draft.trimmingCharacters(in: .whitespacesAndNewlines) }

    private func send() {
        guard !written.isEmpty else { return }
        onSend(written)
        draft = ""
    }
}
