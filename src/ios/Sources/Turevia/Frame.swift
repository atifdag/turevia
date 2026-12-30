import SwiftUI

/// Kutunun etiketi, açıklaması ve hatası. Kutu SwiftUI'ın `disabled` ayarıyla kilitlenir.
/// The label, the explanation and the error of a box. SwiftUI's `disabled` setting locks the box.
///
/// - `help`: kutunun altında yazan açıklama; hata onun yerini alır.
///   The explanation below the box; an error takes its place.
/// - `required`: yanlış verilirse etiketin yanında “isteğe bağlı” yazar.
///   If false is given, “optional” is written next to the label.
public struct TureviaNaming {
    public let label: String
    public let help: String?
    public let error: String?
    public let required: Bool

    public init(_ label: String, help: String? = nil, error: String? = nil, required: Bool = true) {
        self.label = label
        self.help = help
        self.error = error
        self.required = required
    }

    func title(_ words: Words) -> String { required ? label : "\(label) (\(words.optional))" }
}

/// Formun kutuya ulaşma yolu; kutu form dışında çizilirse yoktur.
/// The way the form reaches the box; there is none if the box is drawn outside a form.
struct Reach {
    /// Odak bu alana mı istendi?
    /// Is the focus wanted on this field?
    let wanted: Bool
    /// İstenen odak alındı.
    /// The wanted focus has been taken.
    let taken: () -> Void
    /// Kullanıcı kutuya geldi veya kutudan çıktı.
    /// The user came to the box or left it.
    let moved: (Bool) -> Void
    /// Ekran klavyesindeki ileri tuşu sonraki kutuya geçer.
    /// The next key of the on-screen keyboard goes to the next box.
    let next: () -> Void
}

private struct ReachKey: EnvironmentKey {
    static let defaultValue: Reach? = nil
}

extension EnvironmentValues {
    var reach: Reach? {
        get { self[ReachKey.self] }
        set { self[ReachKey.self] = newValue }
    }
}

extension View {
    /// Adını, açıklamasını ve hatasını ekran okuyucuya verir.
    /// Gives its name, explanation and error to the screen reader.
    func told(_ naming: TureviaNaming) -> some View { modifier(NamedPart(naming: naming)) }

    /// Form bu parçayı isteyince ekran okuyucunun odağı buraya gelir.
    /// When the form wants this part, the focus of the screen reader comes here.
    func reached() -> some View { modifier(Reached()) }
}

private struct NamedPart: ViewModifier {
    @Environment(\.turevia) private var turevia
    let naming: TureviaNaming

    func body(content: Content) -> some View {
        content
            .accessibilityLabel(naming.title(turevia.words))
            .accessibilityHint(naming.error ?? naming.help ?? "")
    }
}

private struct Reached: ViewModifier {
    @Environment(\.reach) private var reach
    @AccessibilityFocusState private var spoken: Bool

    func body(content: Content) -> some View {
        content
            .accessibilityFocused($spoken)
            .onChange(of: reach?.wanted ?? false, initial: true) { _, wanted in
                guard wanted else { return }
                Task {
                    spoken = true
                    reach?.taken()
                }
            }
    }
}

/// Açıklama veya hata. Yeri hep durur; hata çıkınca alttaki kutu kaymaz. Ekran okuyucu onu kutuyla
/// birlikte okur.
/// The explanation or the error. Its place is always kept; the box below does not move when an error
/// appears. The screen reader reads it together with the box.
struct Note: View {
    @Environment(\.turevia) private var turevia
    let naming: TureviaNaming

    var body: some View {
        Text(naming.error ?? naming.help ?? " ")
            .font(turevia.font(TureviaSize.smallText))
            .foregroundStyle(naming.error == nil ? turevia.colors.muted : turevia.colors.danger)
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
            .accessibilityHidden(true)
    }
}

/// Altında açıklamanın veya hatanın yeri duran kutu.
/// A box with the place of the explanation or the error below it.
struct Noted<Content: View>: View {
    let naming: TureviaNaming
    @ViewBuilder let content: Content

    var body: some View {
        VStack(alignment: .leading, spacing: TureviaSize.gap / 2) {
            content
            Note(naming: naming).padding(.horizontal, TureviaSize.gap * 2)
        }
    }
}

/// Kutusu olmayan parçanın çerçevesi: etiket üstte, açıklama veya hata altta durur.
/// The frame of a part without a box: the label is above, the explanation or the error is below.
struct Headed<Content: View>: View {
    @Environment(\.turevia) private var turevia
    let naming: TureviaNaming
    @ViewBuilder let content: Content

    var body: some View {
        VStack(alignment: .leading, spacing: TureviaSize.gap / 2) {
            Text(naming.title(turevia.words))
                .font(turevia.font(TureviaSize.smallText))
                .foregroundStyle(naming.error == nil ? turevia.colors.muted : turevia.colors.danger)
                .accessibilityHidden(true)
            content
            Note(naming: naming)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// Yazı ve seçim kutularının ortak çizimi. Etiket boş kutunun ortasında durur; kutuya geçilince veya
/// kutu dolunca küçülüp yukarı çıkar.
/// The drawing shared by the text and choice boxes. The label stands in the middle of an empty box;
/// it gets smaller and moves up when the box is entered or filled.
struct EntryFrame<Leading: View, Trailing: View, Box: View>: View {
    @Environment(\.turevia) private var turevia
    @Environment(\.isEnabled) private var enabled
    let naming: TureviaNaming
    let raised: Bool
    var focused = false
    @ViewBuilder let leading: Leading
    @ViewBuilder let trailing: Trailing
    @ViewBuilder let box: Box

    var body: some View {
        let colors = turevia.colors
        let title = naming.title(turevia.words)
        let wrong = naming.error != nil
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius)
        HStack(spacing: TureviaSize.gap) {
            leading
            ZStack(alignment: .leading) {
                VStack(alignment: .leading, spacing: 2) {
                    Text(title)
                        .font(turevia.font(TureviaSize.smallText))
                        .foregroundStyle(wrong ? colors.danger : focused ? colors.accent : colors.muted)
                        .opacity(raised ? 1 : 0)
                        .accessibilityHidden(true)
                    box
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                if !raised {
                    Text(title)
                        .foregroundStyle(wrong ? colors.danger : colors.muted)
                        .allowsHitTesting(false)
                        .accessibilityHidden(true)
                }
            }
            trailing
        }
        .padding(.leading, TureviaSize.gap * 2)
        // Sondaki düğmenin basma alanı kendi boşluğunu taşır.
        // The press area of a button at the end carries its own space.
        .padding(.trailing, Trailing.self == EmptyView.self ? TureviaSize.gap * 2 : TureviaSize.gap / 2)
        .padding(.vertical, TureviaSize.gap)
        .frame(minHeight: TureviaSize.fieldSize)
        .background(colors.field, in: shape)
        .overlay {
            let edge = wrong ? colors.danger : focused ? colors.accent : colors.control
            shape.strokeBorder(edge, lineWidth: focused ? TureviaSize.focus : 1)
        }
        .contentShape(shape)
        .opacity(enabled ? 1 : 0.5)
    }
}
