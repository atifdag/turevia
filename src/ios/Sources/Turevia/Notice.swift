import SwiftUI
import UIKit

struct Notice: Identifiable {
    let id: Int64
    let text: String
    let tone: TureviaTone
    let action: String?
    let onAction: () -> Void
}

/// Ekrandaki bildirimler. Süresini, sırasını ve yerini kendisi ayarlar.
/// The notices on the screen. It sets their time, order and place by itself.
@Observable
public final class TureviaNotices {
    @ObservationIgnored private let order = NoticeOrder()
    @ObservationIgnored private var known: [Int64: Notice] = [:]
    private(set) var shown: [Notice] = []

    init() {}

    /// Bildirimi gösterir ve ekran okuyucuya okutur. Hata, kullanıcı kapatana kadar kalır.
    /// Shows the notice and has the screen reader read it. An error stays until the user closes it.
    ///
    /// - `action`: bildirimin tek düğmesi, örneğin “Geri al”.
    ///   The only button of the notice, for example “Undo”.
    /// - `onAction`: düğmenin işi. Ekrandan çıkılmışken de çalışır; bu yüzden ekranın değerine değil,
    ///   uygulamanın kaydına dokunmalıdır.
    ///   The work of the button. It runs after the screen was left too; so it should change the
    ///   app's record, not a value of the screen.
    public func show(
        _ text: String,
        tone: TureviaTone = .success,
        action: String? = nil,
        onAction: @escaping () -> Void = {}
    ) {
        let id = order.push(stays: tone == .danger)
        known[id] = Notice(id: id, text: text, tone: tone, action: action, onAction: onAction)
        refresh()
    }

    func close(_ id: Int64) {
        order.close(id: id)
        refresh()
    }

    private func refresh() {
        let now = order.shown().compactMap { known[$0] }
        let ids = Set(now.map(\.id))
        for gone in shown where !ids.contains(gone.id) { known[gone.id] = nil }
        shown = now
    }
}

/// Bildirimlerin köşesi: geniş ekranda sağ alt, dar ekranda alt orta.
/// The corner of the notices: bottom right on a wide screen, bottom middle on a narrow one.
struct NoticeCorner: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.horizontalSizeClass) private var width

    var body: some View {
        let wide = width == .regular
        // Sağdan sola dilde “trailing” soldur; bildirimler yine sağda durur.
        // In a right to left language “trailing” is the left; the notices still stay on the right.
        let right: HorizontalAlignment = turevia.language.rightToLeft ? .leading : .trailing
        let side = wide ? right : .center
        VStack(alignment: side, spacing: TureviaSize.gap) {
            ForEach(turevia.notices.shown) { Bar(notice: $0) }
        }
        .padding(TureviaSize.gap * 2)
        .frame(
            maxWidth: .infinity,
            maxHeight: .infinity,
            alignment: Alignment(horizontal: side, vertical: .bottom)
        )
    }
}

private struct Bar: View {
    @Environment(\.turevia) private var turevia
    @State private var hovered = false
    let notice: Notice

    /// Ekran okuyucuyla düğmeye ulaşmak zaman alır; düğmeli bildirim o zaman daha uzun durur.
    /// Reaching the button with a screen reader takes time; a notice with a button stays longer then.
    private var seconds: Int64 {
        let usual = noticeSeconds(hasAction: notice.action != nil)
        return notice.action != nil && UIAccessibility.isVoiceOverRunning ? usual * 3 : usual
    }

    var body: some View {
        let colors = turevia.colors
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius)
        let close = { turevia.notices.close(notice.id) }
        HStack(spacing: 0) {
            Told(tone: notice.tone, text: notice.text, ink: colors.surface)
                .padding(.vertical, TureviaSize.gap)
                .padding(.trailing, TureviaSize.gap)
            if let action = notice.action {
                Button {
                    close()
                    notice.onAction()
                } label: {
                    Text(action).font(turevia.font(strong: true)).flat()
                }
            }
            Button(action: close) { TureviaSymbol(.close).flat() }
                .accessibilityLabel(turevia.words.close)
        }
        .buttonStyle(.plain)
        .foregroundStyle(colors.surface)
        .padding(.leading, TureviaSize.gap * 1.5)
        .background(notice.tone.color(colors), in: shape)
        .shadow(color: .black.opacity(0.2), radius: 6, y: 3)
        .frame(maxWidth: 416)
        .fixedSize(horizontal: false, vertical: true)
        .accessibilityElement(children: .contain)
        .accessibilityAction(.escape, close)
        .onHover { hovered = $0 }
        .onAppear {
            AccessibilityNotification.Announcement(notice.tone.told(notice.text, turevia.words)).post()
        }
        // Üstünde durulurken süre işlemez, ayrılınca baştan başlar.
        // The time does not pass while the pointer is on it and starts again when it leaves.
        .task(id: hovered) {
            guard !hovered, notice.tone != .danger else { return }
            try? await Task.sleep(for: .seconds(seconds))
            if !Task.isCancelled { close() }
        }
    }
}

extension View {
    /// Dolu zeminin üstündeki düğmenin dokunma alanı.
    /// The touch area of a button on a filled ground.
    fileprivate func flat() -> some View {
        padding(.horizontal, TureviaSize.gap)
            .frame(minWidth: TureviaSize.touch, minHeight: TureviaSize.touch)
            .contentShape(Rectangle())
    }
}
