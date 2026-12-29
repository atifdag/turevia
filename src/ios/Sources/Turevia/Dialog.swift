import SwiftUI

extension View {
    /// Öne açılan pencere. Yalnız çarpı, düğmeler ve ekran okuyucunun kapatma hareketi kapatır; süren
    /// işte (`busy`) kapanmaz.
    /// A window that opens in front. Only the cross, the buttons and the closing gesture of the screen
    /// reader close it; it does not close while work goes on (`busy`).
    ///
    /// - `wide`: sütunlu içerik için geniş pencere.
    ///   A wide window for content with columns.
    /// - `actions`: altta duran düğmeler; içerik kayınca da görünür. Asıl işin düğmesi sondadır.
    ///   The buttons at the bottom; they are seen while the content scrolls too. The button of the
    ///   main action is the last one.
    public func tureviaDialog<Content: View, Actions: View>(
        _ title: String,
        isPresented: Binding<Bool>,
        busy: Bool = false,
        wide: Bool = false,
        @ViewBuilder content: @escaping () -> Content,
        @ViewBuilder actions: @escaping () -> Actions = { EmptyView() }
    ) -> some View {
        fullScreenCover(isPresented: isPresented) {
            Panel(title: title, busy: busy, wide: wide, content: content, actions: actions) {
                isPresented.wrappedValue = false
            }
            .presentationBackground(.black.opacity(0.5))
        }
        // Pencere alttan kaymaz, yerinde belirir.
        // The window does not slide from the bottom, it appears in its place.
        .transaction(value: isPresented.wrappedValue) { $0.disablesAnimations = true }
    }

    /// Sonucu ağır bir işten önce sorulan soru.
    /// The question asked before an action with heavy results.
    ///
    /// Başlık işi ve kaydı söyler, `action` işin adını taşır: “Ada Brook silinsin mi?” ve “Sil”.
    /// `text` sonucu ve geri dönüş yolunu anlatır.
    /// The title tells the action and the record, `action` carries the name of the action: “Delete
    /// Ada Brook?” and “Delete”. `text` explains the result and the way back.
    public func tureviaConfirm(
        _ title: String,
        text: String,
        action: String,
        isPresented: Binding<Bool>,
        busy: Bool = false,
        kind: TureviaButtonKind = .danger,
        onConfirm: @escaping () -> Void
    ) -> some View {
        tureviaDialog(title, isPresented: isPresented, busy: busy) {
            Text(text)
        } actions: {
            ConfirmButtons(action: action, busy: busy, kind: kind, isPresented: isPresented, onConfirm: onConfirm)
        }
    }

    /// Geri gelmeyecek kayıt silinmeden önce sorar; yazıları hazırdır. `name` kaydın ekranda görünen
    /// adıdır.
    /// Asks before deleting a record that will not come back; its texts are ready. `name` is the name
    /// of the record on the screen.
    public func tureviaConfirmDelete(
        _ name: String,
        isPresented: Binding<Bool>,
        busy: Bool = false,
        onDelete: @escaping () -> Void
    ) -> some View {
        modifier(DeleteQuestion(name: name, isPresented: isPresented, busy: busy, onDelete: onDelete))
    }
}

private struct DeleteQuestion: ViewModifier {
    @Environment(\.turevia) private var turevia
    let name: String
    let isPresented: Binding<Bool>
    let busy: Bool
    let onDelete: () -> Void

    func body(content: Content) -> some View {
        let words = turevia.words
        let values = ["name": TextValue.text(text: name)]
        content.tureviaConfirm(
            fillText(text: words.deleteQuestion, language: turevia.language, values: values),
            text: words.deleteForever,
            action: words.delete,
            isPresented: isPresented,
            busy: busy,
            onConfirm: onDelete
        )
    }
}

private struct ConfirmButtons: View {
    @Environment(\.turevia) private var turevia
    let action: String
    let busy: Bool
    let kind: TureviaButtonKind
    let isPresented: Binding<Bool>
    let onConfirm: () -> Void

    var body: some View {
        TureviaButton(turevia.words.cancel, kind: .quiet) { isPresented.wrappedValue = false }
            .disabled(busy)
        TureviaButton(action, kind: kind, busy: busy, action: onConfirm)
    }
}

private struct Panel<Content: View, Actions: View>: View {
    @Environment(\.turevia) private var turevia
    /// İçeriğin boyu; sığan içerik kaydırılmaz ve pencere büyümez.
    /// The height of the content; content that fits is not scrolled and the window does not grow.
    @State private var height: CGFloat = 0
    let title: String
    let busy: Bool
    let wide: Bool
    @ViewBuilder let content: () -> Content
    @ViewBuilder let actions: () -> Actions
    let close: () -> Void

    var body: some View {
        let colors = turevia.colors
        let shape = RoundedRectangle(cornerRadius: TureviaSize.panelRadius)
        VStack(alignment: .leading, spacing: TureviaSize.gap * 2) {
            HStack(spacing: TureviaSize.gap) {
                Text(title)
                    .font(turevia.font(TureviaSize.title, strong: true))
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .accessibilityAddTraits(.isHeader)
                TureviaIconButton(.close, label: turevia.words.close, action: close)
                    .keyboardShortcut(.cancelAction)
                    .disabled(busy)
            }
            ScrollView {
                VStack(alignment: .leading, spacing: TureviaSize.gap, content: content)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(
                        GeometryReader { room in
                            Color.clear
                                .onAppear { height = room.size.height }
                                .onChange(of: room.size.height) { _, now in height = now }
                        }
                    )
            }
            .scrollBounceBehavior(.basedOnSize)
            .frame(maxHeight: height)
            HStack(spacing: TureviaSize.gap) {
                Spacer(minLength: 0)
                actions()
            }
        }
        .padding(TureviaSize.gap * 2)
        .background(colors.surface, in: shape)
        .overlay(shape.strokeBorder(colors.line))
        .foregroundStyle(colors.text)
        .tint(colors.accent)
        .font(turevia.font())
        .frame(maxWidth: wide ? 800 : 480)
        .padding(TureviaSize.gap * 2)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .accessibilityAddTraits(.isModal)
        .accessibilityAction(.escape) { if !busy { close() } }
    }
}
