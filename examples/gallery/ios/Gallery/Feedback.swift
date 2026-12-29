import SwiftUI
import Turevia

/// Bildirimler, pencereler, rozetler ve bekleme parçaları. Silme taklittir.
/// Notices, windows, badges and the waiting parts. Deleting is imitated.
struct Feedback: View {
    @Environment(\.turevia) private var turevia
    @State private var unread = 3
    let texts: GalleryTexts

    var body: some View {
        let words = turevia.words
        let notices = turevia.notices
        TureviaCard(spacing: TureviaSize.gap * 2) {
            Heading(texts.feedback)
            TureviaAlert(texts.offline) {
                TureviaButton(words.retry) { notices.show(texts.noticeLater, tone: .info) }
            }
            TureviaWrap {
                TureviaButton(words.info) { notices.show(texts.noticeLater, tone: .info) }
                TureviaButton(words.success) { notices.show(texts.noticeSaved) }
                TureviaButton(words.warning) { notices.show(texts.noticeSpace, tone: .warning) }
                TureviaButton(words.error) { notices.show(texts.noticeFailed, tone: .danger) }
            }
            TureviaWrap {
                EditName(texts: texts)
                DeletePerson(texts: texts)
                TureviaButton(texts.messages) { unread = 0 }.tureviaCount(unread, label: unreadText)
            }
            TureviaWrap {
                TureviaBadge(texts.paid, tone: .success)
                TureviaBadge(texts.pending, tone: .warning)
                TureviaBadge(texts.late, tone: .danger)
                TureviaBadge(texts.draft)
                TureviaBadge(texts.active, active: true)
            }
            TureviaProgress(texts.exporting, percent: 60)
            TureviaProgress(texts.connecting)
            TureviaLoading()
            TureviaSkeleton(rows: 2)
            TureviaEmpty(texts.noMessages, text: texts.noMessagesHelp, icon: .file) {
                TureviaButton(words.refresh, icon: .refresh) { unread = 120 }
            }
        }
    }

    private var unreadText: String {
        let count = ["count": TextValue.number(number: Int64(unread))]
        return fillText(text: texts.unread, language: turevia.language, values: count)
    }
}

private struct EditName: View {
    @Environment(\.turevia) private var turevia
    @State private var open = false
    @State private var name = "Ada Brook"
    let texts: GalleryTexts

    var body: some View {
        let words = turevia.words
        TureviaButton(texts.editTitle, icon: .edit) { open = true }
            .tureviaDialog(texts.editTitle, isPresented: $open) {
                TureviaTextBox(TureviaNaming(texts.name), text: $name)
            } actions: {
                TureviaButton(words.cancel, kind: .quiet) { open = false }
                TureviaButton(words.save, kind: .primary, icon: .save) {
                    open = false
                    turevia.notices.show(texts.noticeSaved)
                }
            }
    }
}

private struct DeletePerson: View {
    @Environment(\.turevia) private var turevia
    @State private var open = false
    @State private var busy = false
    let texts: GalleryTexts

    var body: some View {
        let words = turevia.words
        TureviaButton(words.delete, icon: .delete) { open = true }
            .tureviaConfirm(
                texts.deleteTitle,
                text: texts.deleteText,
                action: words.delete,
                isPresented: $open,
                busy: busy,
                onConfirm: delete
            )
    }

    private func delete() {
        let (texts, undo, notices) = (texts, turevia.words.undo, turevia.notices)
        busy = true
        Task { @MainActor in
            try? await Task.sleep(for: .seconds(1.2))
            busy = false
            open = false
            notices.show(texts.deleted, action: undo) { notices.show(texts.restored) }
        }
    }
}
