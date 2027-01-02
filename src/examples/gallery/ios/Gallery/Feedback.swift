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
        VStack(alignment: .leading, spacing: TureviaSize.gap * 2) {
            TureviaAlert(texts.offline) {
                TureviaButton(words.retry) { notices.show(texts.noticeLater, tone: .info) }
            }
            NoticeStyles(texts: texts)
            TureviaWrap {
                TureviaButton(words.info) { notices.show(texts.noticeLater, tone: .info) }
                TureviaButton(words.success) { notices.show(texts.noticeSaved) }
                TureviaButton(words.warning) { notices.show(texts.noticeSpace, tone: .warning) }
                TureviaButton(words.error) { notices.show(texts.noticeFailed, tone: .danger) }
            }
            TureviaWrap {
                EditName(texts: texts)
                DeletePerson(texts: texts)
                TureviaButton(words.messages) { unread = 0 }.tureviaCount(unread, label: unreadText)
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
            TureviaEmpty(words.noMessages, text: texts.noMessagesHelp, icon: .file) {
                TureviaButton(words.refresh, icon: .refresh) { unread = 120 }
            }
            TureviaFault(.read(status: 503, text: #"{"kind":"temporary","code":"7K3M9QX2V0AB"}"#)) {
                notices.show(.read(status: 404, text: ""), language: turevia.language)
            }
        }
    }

    private var unreadText: String {
        let count = ["count": TextValue.number(number: Int64(unread))]
        return fillText(text: texts.unread, language: turevia.language, values: count)
    }
}

/// Bildirimlerin yeri, görünüşü ve kapatma düğmesi. Telefonda ortalanırlar; yalnız üst ve alt fark
/// eder.
/// The place, the look and the close button of the notices. They are centered on a phone; only the
/// top and the bottom make a difference.
private struct NoticeStyles: View {
    @Environment(\.turevia) private var turevia
    let texts: GalleryTexts

    var body: some View {
        let notices = turevia.notices
        let places: [(value: NoticePlace, name: String)] = [
            (value: .top, name: texts.placeTop), (value: .bottom, name: texts.placeBottom),
        ]
        let looks: [(value: NoticeLook, name: String)] = [
            (value: .filled, name: texts.lookFilled),
            (value: .outlined, name: texts.lookOutlined),
            (value: .soft, name: texts.lookSoft),
        ]
        let show = { notices.show(texts.noticeSaved) }
        TureviaWrap {
            TureviaSegments(
                texts.noticePlace,
                options: places,
                selection: Binding(
                    get: { notices.place == .top ? .top : .bottom },
                    set: {
                        notices.place = $0
                        show()
                    }
                )
            )
            TureviaSegments(
                texts.noticeLook,
                options: looks,
                selection: Binding(
                    get: { notices.look },
                    set: {
                        notices.look = $0
                        show()
                    }
                )
            )
            TureviaCheckbox(
                TureviaNaming(texts.noticeClosable),
                isOn: Binding(
                    get: { notices.closable },
                    set: {
                        notices.closable = $0
                        show()
                    }
                ),
                isSwitch: true
            )
        }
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
                TureviaTextBox(TureviaNaming(words.fullName), text: $name)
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
