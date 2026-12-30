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
    /// Bildirimlerin yeri. Değişince görünenler de yer değiştirir.
    /// The place of the notices. When it changes, the ones that are seen move too.
    public var place = NoticePlace.bottomRight
    /// Bildirimlerin görünüşü.
    /// The look of the notices.
    public var look = NoticeLook.filled
    /// Kapatma düğmesi görünsün mü? Hatada hep görünür.
    /// Is the close button seen? On an error it always is.
    public var closable = true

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

/// Bildirimlerin köşesi; dar ekranda ortalanır. Üsttekiler üst çubuğu örtmez.
/// The corner of the notices; it is centered on a narrow screen. The ones at the top do not cover the
/// top bar.
struct NoticeCorner: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.horizontalSizeClass) private var width

    var body: some View {
        let spot = noticeSpot(place: turevia.notices.place)
        let across = width == .regular ? spot.across : 0.5
        // Sağdan sola dilde “trailing” soldur; sağ ve sol yine değişmez.
        // In a right to left language “trailing” is the left; right and left still do not change.
        let mirrored = turevia.language.rightToLeft
        let side: HorizontalAlignment = across == 0.5 ? .center : (across == 1) == mirrored ? .leading : .trailing
        let shown = turevia.notices.shown
        VStack(alignment: side, spacing: TureviaSize.gap) {
            ForEach(spot.top ? shown.reversed() : shown) { Bar(notice: $0) }
        }
        .padding(TureviaSize.gap * 2)
        .padding(.top, spot.top ? TureviaSize.touch + TureviaSize.gap : 0)
        .frame(
            maxWidth: .infinity,
            maxHeight: .infinity,
            alignment: Alignment(horizontal: side, vertical: spot.top ? .top : .bottom)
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
        let notices = turevia.notices
        let close = { notices.close(notice.id) }
        let tone = notice.tone.color(colors)
        let filled = notices.look == .filled
        let ink = filled ? colors.surface : colors.text
        let ground = filled ? tone : notices.look == .soft ? tone.opacity(Double(noticeSoftShare())) : .clear
        HStack(spacing: 0) {
            Told(tone: notice.tone, text: notice.text, ink: filled ? ink : tone)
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
            if notices.closable || notice.tone == .danger {
                Button(action: close) { TureviaSymbol(.close).flat() }
                    .accessibilityLabel(turevia.words.close)
            }
        }
        .buttonStyle(.plain)
        .foregroundStyle(ink)
        .padding(.leading, TureviaSize.gap * 1.5)
        .background(ground, in: shape)
        .background(colors.surface, in: shape)
        .overlay { shape.strokeBorder(notices.look == .outlined ? tone : .clear) }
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
