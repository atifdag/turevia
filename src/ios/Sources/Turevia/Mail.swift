import SwiftUI
import UIKit

/// E-posta kutusu: klasörler, e-postalar ve açık olan. Bütün sayfayı kaplar ve kendi içinde kayar;
/// `TureviaApp` içinde `fixed` ile kullanılır.
/// Mailbox: the folders, the emails and the open one. It covers the whole page and scrolls inside
/// itself; in `TureviaApp` it is used with `fixed`.
///
/// - `today`: günlerin adı için bugün.
///   Today, for the names of the days.
/// - `onAct`: kullanıcının yaptığını alır. Açma, yıldızlama ve silme kutuya işlenmiştir; yazma,
///   yanıtlama ve iletme ekranı uygulamanındır.
///   Takes what the user did. Opening, starring and deleting are already in the box; the screens for
///   writing, replying and forwarding belong to the app.
public struct TureviaMail: View {
    @Environment(\.turevia) private var turevia
    private let mails: TureviaScreenData<PhoneMails>
    private let today: Day
    private let onAct: (MailWork) -> Void

    public init(_ mails: TureviaScreenData<PhoneMails>, today: Day, onAct: @escaping (MailWork) -> Void) {
        self.mails = mails
        self.today = today
        self.onAct = onAct
    }

    public var body: some View {
        let (words, language) = (turevia.words, turevia.language)
        let state = mails.read { $0.state(language: language, today: today) }
        let page = mails.read { $0.page(language: language) }
        InboxFrame(open: page != nil, back: close) {
            InboxList(
                lines: state.lines,
                empty: (.mail, words.noMessages),
                onSearch: { text in mails.change { $0.search(query: text) } },
                onOpen: { act(.open(id: $0)) }
            ) {
                TureviaIconButton(.edit, label: words.writeMail, kind: .primary) { act(.write) }
            } filters: {
                filters(state)
            }
        } page: { beside in
            if let page {
                OpenedMail(mail: page, back: beside ? nil : close, act: act).id(page.id)
            } else {
                InboxNone(text: words.chooseMail)
            }
        }
        .follows(mails)
    }

    @ViewBuilder
    private func filters(_ state: MailState) -> some View {
        let words = turevia.words
        let shows: [(value: MailFilter, name: String)] = [
            (value: .all, name: words.all), (value: .unread, name: words.unread),
            (value: .starred, name: words.starred),
        ]
        TureviaSegments(
            words.folders,
            options: state.folders.map { (value: $0.id, name: $0.label) },
            selection: Binding(get: { state.folder }, set: { id in mails.change { $0.go(folder: id) } })
        )
        TureviaSegments(
            words.filter,
            options: shows,
            selection: Binding(get: { state.filter }, set: { one in mails.change { $0.show(filter: one) } })
        )
    }

    private func close() { mails.change { $0.closeMail() } }

    private func act(_ work: MailWork) {
        mails.change { $0.apply(work: work) }
        onAct(work)
    }
}

private struct OpenedMail: View {
    @Environment(\.turevia) private var turevia
    @State private var asks = false
    let mail: MailPage
    let back: (() -> Void)?
    let act: (MailWork) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: TureviaSize.gap) {
            InboxHead(name: mail.person, note: mail.when, back: back)
            tools
            TureviaSeparator()
            TureviaScroll(mail.subject, spacing: TureviaSize.gap * 2) {
                Text(mail.subject)
                    .font(turevia.font(TureviaSize.title, strong: true))
                    .accessibilityAddTraits(.isHeader)
                Text(mail.text)
                    .textSelection(.enabled)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .ownDirection(of: mail.text)
                ForEach(Array(mail.files.enumerated()), id: \.offset) { _, file in
                    HStack(spacing: TureviaSize.gap) {
                        TureviaSymbol(.attach).foregroundStyle(turevia.colors.muted)
                        Text(file)
                    }
                }
            }
        }
        .tureviaConfirmDelete(mail.name, isPresented: $asks) {
            asks = false
            act(.delete(id: mail.id))
        }
    }

    private var tools: some View {
        let words = turevia.words
        return TureviaWrap(spacing: 0) {
            TureviaIconButton(.star, label: words.star, kind: mail.starred ? .secondary : .quiet) {
                act(.star(id: mail.id))
            }
            .accessibilityAddTraits(mail.starred ? .isSelected : [])
            TureviaIconButton(.copy, label: words.copy) { UIPasteboard.general.string = mail.text }
            TureviaIconButton(.reply, label: words.reply) { act(.reply(id: mail.id)) }
            TureviaIconButton(.forward, label: words.forward) { act(.forward(id: mail.id)) }
            TureviaIconButton(.delete, label: words.delete) {
                if mail.lastDelete { asks = true } else { act(.delete(id: mail.id)) }
            }
        }
    }
}
