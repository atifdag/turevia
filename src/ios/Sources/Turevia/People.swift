import SwiftUI

private struct PicturesKey: EnvironmentKey {
    static let defaultValue: ((String) -> AnyView)? = nil
}

extension EnvironmentValues {
    fileprivate var pictures: ((String) -> AnyView)? {
        get { self[PicturesKey.self] }
        set { self[PicturesKey.self] = newValue }
    }
}

extension View {
    /// İçindeki kişilerin resimlerini çizer. Resmi indirmek uygulamanındır; verilmezse adın baş
    /// harfleri yazar.
    /// Draws the pictures of the people inside. Loading a picture belongs to the app; the initials of
    /// the name are written if this is not given.
    ///
    /// - `draw`: adresi verilen resmi çizer.
    ///   Draws the picture whose address is given.
    public func tureviaPictures<Picture: View>(@ViewBuilder _ draw: @escaping (String) -> Picture) -> some View {
        let drawn: (String) -> AnyView = { AnyView(draw($0)) }
        return environment(\.pictures, drawn)
    }
}

/// Kişinin yuvarlak resmi, resim yoksa baş harfleri.
/// The round picture of a person, or the initials if there is no picture.
struct Face: View {
    @Environment(\.pictures) private var pictures
    let name: String
    var address: String?

    var body: some View {
        if let address, let pictures {
            Portrait(name: name, picture: pictures(address))
        } else {
            Portrait(name: name, picture: EmptyView())
        }
    }
}

/// Yan yana kişi resimleri. Sığmayanlar “+1” gibi sayılır; ekran okuyucu hepsinin adını okur.
/// Pictures of people side by side. The ones that do not fit are counted like “+1”; the screen reader
/// reads all the names.
public struct TureviaPeople: View {
    @Environment(\.turevia) private var turevia
    private let people: [PhonePerson]
    private let most: Int

    public init(_ people: [PhonePerson], most: Int = 3) {
        self.people = people
        self.most = most
    }

    public var body: some View {
        HStack(spacing: -TureviaSize.gap) {
            ForEach(Array(people.prefix(most).enumerated()), id: \.offset) { _, person in
                Face(name: person.name, address: person.picture)
                    .padding(2)
                    .background(turevia.colors.surface, in: Circle())
            }
            if people.count > most {
                Text(verbatim: "+\(people.count - most)")
                    .font(turevia.font(TureviaSize.smallText))
                    .foregroundStyle(turevia.colors.muted)
                    .padding(.leading, TureviaSize.gap * 1.5)
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(people.map(\.name).joined(separator: ", "))
    }
}

/// Listeyi kişilere göre süzen resimler. Basılan seçilir, yeniden basılınca bırakılır; hiçbiri seçili
/// değilse liste süzülmez.
/// Pictures that filter a list by people. The pressed one is chosen and let go when pressed again; the
/// list is not filtered if none is chosen.
///
/// - `label`: ekran okuyucuda okunan adı.
///   Its name read by the screen reader.
/// - `selection`: seçili kişilerin adları.
///   The names of the chosen people.
public struct TureviaPeopleFilter: View {
    @Environment(\.turevia) private var turevia
    private let label: String
    private let people: [PhonePerson]
    @Binding private var selection: [String]

    public init(_ label: String, people: [PhonePerson], selection: Binding<[String]>) {
        self.label = label
        self.people = people
        _selection = selection
    }

    public var body: some View {
        TureviaWrap(spacing: 0) {
            ForEach(people, id: \.name) { person in
                let on = selection.contains(person.name)
                Button {
                    if on { selection.removeAll { $0 == person.name } } else { selection.append(person.name) }
                } label: {
                    // Seçili olan yalnız solmamasıyla değil, çevresindeki halkayla da belli olur.
                    // The chosen one is told apart not only by not fading but also by the ring around
                    // it.
                    Face(name: person.name, address: person.picture)
                        .padding(4)
                        .overlay(Circle().strokeBorder(on ? turevia.colors.accent : .clear, lineWidth: 2))
                        .opacity(on || selection.isEmpty ? 1 : 0.5)
                        .frame(width: TureviaSize.touch, height: TureviaSize.touch)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel(person.name)
                .accessibilityAddTraits(on ? .isSelected : [])
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
    }
}

/// Kişi kartı: resmi, adı, kısa bilgisi ve düğmeleri.
/// A card of a person: the picture, the name, a short note and buttons.
public struct TureviaPersonCard<Actions: View>: View {
    @Environment(\.turevia) private var turevia
    private let person: PhonePerson
    private let text: String?
    private let actions: Actions

    public init(
        _ person: PhonePerson,
        text: String? = nil,
        @ViewBuilder actions: () -> Actions = { EmptyView() }
    ) {
        self.person = person
        self.text = text
        self.actions = actions()
    }

    public var body: some View {
        TureviaCard {
            HStack(spacing: TureviaSize.gap * 1.5) {
                Face(name: person.name, address: person.picture).accessibilityHidden(true)
                VStack(alignment: .leading, spacing: 0) {
                    Text(person.name).font(turevia.font(strong: true))
                    if let text { Text(text).foregroundStyle(turevia.colors.muted) }
                }
            }
            if Actions.self != EmptyView.self { TureviaWrap { actions } }
        }
    }
}

/// Etiketin ve olayın zeminine giren rengin payı.
/// The share of the color that goes into the ground of a label and an event.
let tagTint = 0.22

/// Renkli kısa etiketler.
/// Short colored labels.
public struct TureviaTags: View {
    @Environment(\.turevia) private var turevia
    private let tags: [PhoneTag]

    public init(_ tags: [PhoneTag]) {
        self.tags = tags
    }

    public var body: some View {
        TureviaWrap(spacing: TureviaSize.gap / 2) {
            ForEach(tags, id: \.id) { tag in
                Text(tag.label)
                    .font(turevia.font(TureviaSize.smallText))
                    .padding(.horizontal, TureviaSize.gap * 0.75)
                    .padding(.vertical, 2)
                    .background(
                        turevia.colors.surface.blended(with: turevia.series[Int(tag.color)], tagTint),
                        in: RoundedRectangle(cornerRadius: TureviaSize.smallRadius))
            }
        }
    }
}
