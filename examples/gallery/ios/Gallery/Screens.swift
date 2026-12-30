import SwiftUI
import Turevia

struct Screens: View {
    let id: String
    let texts: GalleryTexts

    var body: some View {
        switch id {
        case "work": Work(texts: texts)
        case "calendar": Agenda()
        case "stream": Activity(texts: texts)
        case "flows": Approval(texts: texts)
        case "chat": Chatting()
        case "mail": Mailing()
        case "notes": Notebook()
        default: Cards(texts: texts)
        }
    }
}

/// İş panosu; kişi resimleri kartları süzer.
/// The task board; the pictures of people filter the cards.
struct Work: View {
    @Environment(\.turevia) private var turevia
    @State private var board = TureviaScreenData { taskBoard(language: $0) } rewrite: {
        fillTasks(board: $0, language: $1)
    }
    let texts: GalleryTexts

    var body: some View {
        let shown = Binding(
            get: { board.read { $0.shownPeople() } },
            set: { people in board.change { $0.showPeople(people: people) } }
        )
        TureviaPeopleFilter(texts.assignees, people: sampleTeam(), selection: shown)
        TureviaBoardView(texts.work, board: board, onOpen: { id in
            let cards = board.read { $0.columns(language: turevia.language) }.flatMap(\.cards)
            if let card = cards.first(where: { $0.id == id }) { turevia.notices.show(card.title) }
        })
    }
}

struct Agenda: View {
    @Environment(\.turevia) private var turevia
    @State private var agenda = TureviaScreenData { eventAgenda(language: $0) } rewrite: {
        fillEvents(agenda: $0, language: $1)
    }

    var body: some View {
        let today = sampleToday()
        TureviaAgendaView(agenda, today: today) { id in
            let events = agenda.read { $0.month(language: turevia.language, today: today) }.events
            if let event = events.first(where: { $0.id == id }) { turevia.notices.show(event.title) }
        }
    }
}

struct Activity: View {
    @Environment(\.turevia) private var turevia
    @State private var writers: [String] = []
    @State private var older = false
    let texts: GalleryTexts

    var body: some View {
        TureviaPeopleFilter(texts.persons, people: sampleTeam(), selection: $writers)
        TureviaCard {
            TureviaStream(
                recentWork(language: turevia.language, older: older, people: writers),
                onOpen: { turevia.notices.show($0) },
                onMore: older ? nil : { older = true }
            )
        }
    }
}

/// Hazır akışlar; akış başlatılır ve sıradaki nokta onaylanır.
/// The ready flows; a flow is started and the step in turn is approved.
struct Approval: View {
    @State private var kind = "offer"
    let texts: GalleryTexts

    var body: some View {
        let kinds = [
            (value: "offer", name: texts.flowOffer), (value: "contract", name: texts.flowContract),
            (value: "invoice", name: texts.flowInvoice),
        ]
        TureviaSegments(texts.flowReady, options: kinds, selection: $kind)
        OneFlow(kind: kind, texts: texts).id(kind)
    }
}

private struct OneFlow: View {
    @Environment(\.turevia) private var turevia
    @State private var flow: TureviaScreenData<PhoneFlow>
    private let texts: GalleryTexts

    init(kind: String, texts: GalleryTexts) {
        self.texts = texts
        _flow = State(initialValue: TureviaScreenData { _ in sampleFlow(kind: kind) })
    }

    var body: some View {
        let me = sampleMe()
        if !flow.read({ $0.isStarted() }) {
            TureviaButton(texts.flowBegin, kind: .primary, icon: .send) {
                let started = flow.change { $0.start() }
                turevia.notices.show(started ? texts.didStart : texts.flowEmptyStep)
            }
        } else if flow.read({ $0.waitsFor(person: me) }) {
            TureviaButton(texts.approve, kind: .primary, icon: .check) {
                if flow.change({ $0.approve(person: me) }) { turevia.notices.show(texts.flowApproved) }
            }
        }
        TureviaFlowEditor(texts.flows, flow: flow, locked: flow.read { $0.isFinished() })
    }
}

/// Yazışma; sunucunun yanıtı taklittir.
/// Chat; the answer of the server is imitated.
struct Chatting: View {
    @State private var chats = TureviaScreenData { officeChats(language: $0) }

    var body: some View {
        TureviaChat(chats, today: sampleToday()) { chat, message in
            chats.change { retryMessage(chats: $0, chat: chat, message: message) }
            deliver(chat, message, again: true)
        } onSend: { chat, text in
            deliver(chat, chats.change { sendMessage(chats: $0, chat: chat, text: text) }, again: false)
        }
    }

    private func deliver(_ chat: String, _ message: String, again: Bool) {
        Task { @MainActor in
            try? await Task.sleep(for: .milliseconds(900))
            chats.change { deliverMessage(chats: $0, chat: chat, message: message, again: again) }
        }
    }
}

struct Mailing: View {
    @Environment(\.turevia) private var turevia
    @State private var mails = TureviaScreenData { officeMails(language: $0) }

    var body: some View {
        let words = turevia.words
        TureviaMail(mails, today: sampleToday()) { work in
            switch work {
            case .write: turevia.notices.show(words.writeMail)
            case .reply: turevia.notices.show(words.reply)
            case .forward: turevia.notices.show(words.forward)
            default: break
            }
        }
    }
}

struct Notebook: View {
    @State private var notes = TureviaScreenData { officeNotes(language: $0) } rewrite: {
        fillLabels(notes: $0, language: $1)
    }

    var body: some View { TureviaNotes(notes) }
}

/// Kayan kartlar ve kişi kartları.
/// The sliding cards and the cards of people.
struct Cards: View {
    @Environment(\.turevia) private var turevia
    let texts: GalleryTexts

    var body: some View {
        let slides = [
            (texts.eventFair, texts.sayOrder), (texts.eventMeeting, texts.saySlides),
            (texts.taskTraining, texts.sayReady),
        ]
        TureviaSlides(texts.cardsSlide, count: slides.count, beside: true, every: .seconds(6)) { at in
            TureviaCard {
                Heading(slides[at].0)
                Text(slides[at].1).foregroundStyle(turevia.colors.muted)
            }
        }
        Heading(texts.persons)
        ForEach(sampleTeam().prefix(2), id: \.name) { person in
            TureviaPersonCard(person, text: texts.title) {
                TureviaButton(turevia.words.writeMail, icon: .mail) { turevia.notices.show(person.name) }
            }
        }
    }
}
