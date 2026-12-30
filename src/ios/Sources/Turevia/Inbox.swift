import SwiftUI

/// Liste ile açık olanı yerleştirir: geniş ekranda yan yana, dar ekranda açılan listenin yerine geçer;
/// geri düğmesi ve kenardan kaydırmak listeye döner.
/// Places the list and the open one: side by side on a wide screen; on a narrow one the open one takes
/// the place of the list, and the back button and a swipe from the edge return to the list.
///
/// - `page`: `beside` doğruysa geri düğmesi gerekmez.
///   No back button is needed if `beside` is true.
struct InboxFrame<Items: View, Page: View>: View {
    @Environment(\.turevia) private var turevia
    let open: Bool
    let back: () -> Void
    @ViewBuilder let list: Items
    @ViewBuilder let page: (_ beside: Bool) -> Page

    var body: some View {
        GeometryReader { room in
            if room.size.width >= 640 {
                HStack(alignment: .top, spacing: TureviaSize.gap * 2) {
                    list.frame(width: 320)
                    page(true)
                        .padding(TureviaSize.gap * 2)
                        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                        .panel()
                }
            } else {
                // Liste, açılan kapanınca kaldığı yerde durur.
                // The list stays where it was when the open one is closed.
                ZStack(alignment: .topLeading) {
                    list.opacity(open ? 0 : 1).disabled(open).accessibilityHidden(open)
                    if open {
                        page(false)
                            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                            .contentShape(Rectangle())
                            .simultaneousGesture(swipe(room.size.width))
                            .accessibilityAction(.escape, back)
                    }
                }
            }
        }
    }

    private func swipe(_ width: CGFloat) -> some Gesture {
        DragGesture(minimumDistance: 24).onEnded { move in
            let rtl = turevia.language.rightToLeft
            let start = rtl ? width - move.startLocation.x : move.startLocation.x
            let across = rtl ? -move.translation.width : move.translation.width
            if start < 24, across > 80, across > abs(move.translation.height) { back() }
        }
    }
}

/// Arama kutusu, süzgeç ve satırlar.
/// The search box, the filter and the rows.
struct InboxList<Lead: View, Filters: View>: View {
    @State private var query = ""
    @Environment(\.turevia) private var turevia
    let lines: [InboxLine]
    let empty: (icon: TureviaIcon, text: String)
    let onSearch: (String) -> Void
    let onOpen: (String) -> Void
    @ViewBuilder let lead: Lead
    @ViewBuilder let filters: Filters

    var body: some View {
        VStack(alignment: .leading, spacing: TureviaSize.gap) {
            HStack(alignment: .top, spacing: TureviaSize.gap) {
                TureviaTextBox(TureviaNaming(turevia.words.search), text: $query)
                lead
            }
            filters
            if lines.isEmpty {
                TureviaEmpty(empty.text, icon: empty.icon)
            } else {
                ScrollView {
                    LazyVStack(spacing: 0) {
                        ForEach(lines, id: \.id) { line in
                            if line.id != lines.first?.id { TureviaSeparator() }
                            InboxRow(line: line) { onOpen(line.id) }
                        }
                    }
                    .panel()
                }
                .scrollDismissesKeyboard(.interactively)
            }
        }
        .frame(maxHeight: .infinity, alignment: .top)
        .onChange(of: query) { _, now in onSearch(now) }
    }
}

private struct InboxRow: View {
    @Environment(\.turevia) private var turevia
    let line: InboxLine
    let open: () -> Void

    var body: some View {
        let colors = turevia.colors
        let strong = line.unread > 0
        Button(action: open) {
            HStack(alignment: .top, spacing: TureviaSize.gap * 1.5) {
                Face(name: line.name)
                VStack(alignment: .leading, spacing: 0) {
                    HStack(alignment: .firstTextBaseline, spacing: TureviaSize.gap) {
                        Text(line.name)
                            .font(turevia.font(strong: strong))
                            .frame(maxWidth: .infinity, alignment: .leading)
                        Text(line.time)
                            .font(turevia.font(TureviaSize.smallText))
                            .foregroundStyle(colors.muted)
                    }
                    if let subject = line.subject { Text(subject).font(turevia.font(strong: strong)) }
                    HStack(spacing: TureviaSize.gap / 2) {
                        Text(line.text)
                            .foregroundStyle(colors.muted)
                            .frame(maxWidth: .infinity, alignment: .leading)
                        if line.hasFiles { TureviaSymbol(.attach, size: 16).foregroundStyle(colors.muted) }
                        if line.starred { TureviaSymbol(.star, size: 16).foregroundStyle(colors.warning) }
                        count
                    }
                }
                .lineLimit(1)
            }
            .padding(TureviaSize.gap * 1.5)
            .background(line.open ? colors.selected : .clear)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(line.told)
        .accessibilityAddTraits(line.open ? .isSelected : [])
    }

    /// E-posta tek iletidir; okunmamışı sayı değil nokta gösterir.
    /// An email is one message; a dot, not a number, shows that it is unread.
    @ViewBuilder
    private var count: some View {
        if line.unread > 0 && line.subject != nil {
            Circle().fill(turevia.colors.accent).frame(width: 10, height: 10)
        } else if line.unread > 0 {
            TureviaBadge(badgeText(count: UInt32(line.unread), language: turevia.language), active: true)
        }
    }
}

/// Açık olanın başı: dar ekranda geri düğmesi, kişi ve ad.
/// The head of the open one: a back button on a narrow screen, the person and the name.
struct InboxHead: View {
    @Environment(\.turevia) private var turevia
    let name: String
    var note: String?
    let back: (() -> Void)?

    var body: some View {
        HStack(spacing: TureviaSize.gap) {
            if let back { TureviaIconButton(.chevronStart, label: turevia.words.back, action: back) }
            Face(name: name).accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 0) {
                Text(name).font(turevia.font(strong: true)).accessibilityAddTraits(.isHeader)
                if let note {
                    Text(note).font(turevia.font(TureviaSize.smallText)).foregroundStyle(turevia.colors.muted)
                }
            }
            Spacer(minLength: 0)
        }
    }
}

/// Bir şey açık değilken sayfanın yerinde duran söz.
/// The words that stand in place of the page while nothing is open.
struct InboxNone: View {
    @Environment(\.turevia) private var turevia
    let text: String

    var body: some View {
        Text(text)
            .foregroundStyle(turevia.colors.muted)
            .multilineTextAlignment(.center)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
