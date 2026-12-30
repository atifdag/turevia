import SwiftUI

/// Notlar. Sabitlenenler üstte ayrı durur; not kendi kartındaki düğmelerle düzenlenir, sabitlenir,
/// arşivlenir ve silinir. Silmeden önce sorulur.
/// Notes. The pinned ones stand apart on top; a note is edited, pinned, archived and deleted with the
/// buttons on its own card. It asks before deleting.
///
/// - `onAct`: yapılanı alır; değişiklik notlara işlenmiştir.
///   Takes what was done; the change is already in the notes.
public struct TureviaNotes: View {
    /// Penceredeki not; kısa adı olmayan yeni nottur.
    /// The note in the window; the one without a short name is a new note.
    private struct Editing {
        let id: String?
        let form: TureviaForm
    }

    @Environment(\.turevia) private var turevia
    @State private var query = ""
    @State private var editing: Editing?
    @State private var deleting: NoteCard?
    private let notes: TureviaScreenData<PhoneNotes>
    private let onAct: (NoteWork) -> Void

    public init(_ notes: TureviaScreenData<PhoneNotes>, onAct: @escaping (NoteWork) -> Void = { _ in }) {
        self.notes = notes
        self.onAct = onAct
    }

    public var body: some View {
        let words = turevia.words
        let state = notes.read { $0.state(language: turevia.language) }
        VStack(alignment: .leading, spacing: TureviaSize.gap * 2) {
            TureviaTextBox(TureviaNaming(words.search), text: $query)
            tools(state)
            if state.pinned.isEmpty && state.others.isEmpty { TureviaEmpty(words.noNotes, icon: .note) }
            // Sabitlenen yoksa tek bölüm vardır ve başlık gerekmez.
            // If nothing is pinned there is one section only and no title is needed.
            group(state.pinned, title: words.pinned)
            group(state.others, title: state.pinned.isEmpty ? nil : words.otherNotes)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .follows(notes)
        .onChange(of: query) { _, now in notes.change { $0.search(query: now) } }
        .tureviaDialog(
            words.note, isPresented: Binding(get: { editing != nil }, set: { if !$0 { editing = nil } })
        ) {
            if let editing { fields(editing, state.tags) }
        }
        .tureviaConfirmDelete(
            deleting?.name ?? "",
            isPresented: Binding(get: { deleting != nil }, set: { if !$0 { deleting = nil } })
        ) {
            if let id = deleting?.id { act(.delete(id: id)) }
            deleting = nil
        }
    }

    private func tools(_ state: NotesState) -> some View {
        let words = turevia.words
        let own: [(id: String?, name: String)] = state.tags.map { (id: $0.id, name: $0.label) }
        let labels = [(id: nil, name: words.allLabels)] + own
        return TureviaWrap {
            TureviaSegments(
                words.notes,
                options: [(value: false, name: words.notes), (value: true, name: words.archive)],
                selection: Binding(
                    get: { state.archive },
                    set: { archive in notes.change { $0.showArchive(archive: archive) } }
                )
            )
            TureviaMenuButton(
                labels.first { $0.id == state.label }?.name ?? words.allLabels,
                items: labels.map { one in
                    TureviaMenuItem(one.name, checked: one.id == state.label) {
                        notes.change { $0.showLabel(label: one.id) }
                    }
                }
            )
            TureviaButton(words.addNote, kind: .primary, icon: .add) { edit(nil) }
        }
    }

    @ViewBuilder
    private func group(_ cards: [NoteCard], title: String?) -> some View {
        if !cards.isEmpty {
            if let title {
                Text(title).font(turevia.font(16, strong: true)).accessibilityAddTraits(.isHeader)
            }
            NoteColumns {
                ForEach(cards, id: \.id) { note in
                    NoteFace(note: note, act: act, edit: { edit(note.id) }, delete: { deleting = note })
                }
            }
        }
    }

    private func act(_ work: NoteWork) {
        notes.change { $0.apply(work: work) }
        onAct(work)
    }

    private func edit(_ id: String?) {
        let core = notes.core
        editing = Editing(id: id, form: TureviaForm { core.form(id: id, language: $0) })
    }

    private func fields(_ editing: Editing, _ tags: [PhoneTag]) -> some View {
        let words = turevia.words
        return TureviaFormView(editing.form, onSave: {
            let saved = notes.change { $0.save(id: editing.id, form: editing.form.core) }
            editing.form.finish(true)
            self.editing = nil
            onAct(.save(id: saved))
        }) {
            TureviaField("title", label: words.title, marked: false)
            TureviaField("text", label: words.note, marked: false)
            TureviaField("todos", label: words.todos, help: words.onePerLine, marked: false)
            if !tags.isEmpty {
                TureviaField(
                    "labels", label: words.labels, options: tags.map { (value: $0.id, name: $0.label) }, marked: false)
            }
            TureviaSubmit(words.save)
        }
    }
}

/// Notları, sığan sayıda sütunda alt alta dizer; her not en kısa sütuna girer.
/// Stacks the notes in as many columns as fit; each note goes into the shortest column.
private struct NoteColumns: Layout {
    private let least: CGFloat = 280
    private let gap = TureviaSize.gap * 1.5

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.replacingUnspecifiedDimensions(by: CGSize(width: least, height: 0)).width
        return CGSize(width: width, height: arrange(subviews, width: width).map(\.maxY).max() ?? 0)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        for (note, frame) in zip(subviews, arrange(subviews, width: bounds.width)) {
            note.place(
                at: CGPoint(x: bounds.minX + frame.minX, y: bounds.minY + frame.minY),
                proposal: ProposedViewSize(frame.size))
        }
    }

    private func arrange(_ notes: Subviews, width: CGFloat) -> [CGRect] {
        let count = width.isFinite ? max(Int((width + gap) / (least + gap)), 1) : 1
        let own = width.isFinite ? (width - gap * CGFloat(count - 1)) / CGFloat(count) : least
        var ends = [CGFloat](repeating: 0, count: count)
        return notes.map { note in
            let at = ends.indices.min { ends[$0] < ends[$1] } ?? 0
            let height = note.sizeThatFits(ProposedViewSize(width: own, height: nil)).height
            let frame = CGRect(x: CGFloat(at) * (own + gap), y: ends[at], width: own, height: height)
            ends[at] = frame.maxY + gap
            return frame
        }
    }
}

private struct NoteFace: View {
    @Environment(\.turevia) private var turevia
    let note: NoteCard
    let act: (NoteWork) -> Void
    let edit: () -> Void
    let delete: () -> Void

    var body: some View {
        TureviaCard {
            if !note.title.isEmpty || !note.text.isEmpty {
                Button(action: edit) { written }
                    .buttonStyle(.plain)
                    .accessibilityHint(turevia.words.edit)
            }
            ForEach(Array(note.todos.enumerated()), id: \.offset) { at, todo in
                todoRow(todo) { act(.tick(id: note.id, at: Int32(at))) }
            }
            if !note.tags.isEmpty { TureviaTags(note.tags) }
            tools
        }
    }

    private var written: some View {
        VStack(alignment: .leading, spacing: TureviaSize.gap / 2) {
            if !note.title.isEmpty { Text(note.title).font(turevia.font(strong: true)) }
            if !note.text.isEmpty { Text(note.text) }
        }
        .multilineTextAlignment(.leading)
        .frame(maxWidth: .infinity, alignment: .leading)
        .contentShape(Rectangle())
    }

    private func todoRow(_ todo: NoteTodo, _ tick: @escaping () -> Void) -> some View {
        Button(action: tick) {
            Line(mark: .square, state: todo.done ? .on : .off) {
                Text(todo.text)
                    .strikethrough(todo.done)
                    .foregroundStyle(todo.done ? turevia.colors.muted : turevia.colors.text)
            }
        }
        .buttonStyle(.plain)
        .accessibilityRepresentation {
            Toggle(todo.text, isOn: Binding(get: { todo.done }, set: { _ in tick() }))
        }
    }

    private var tools: some View {
        let words = turevia.words
        return TureviaWrap(spacing: 0) {
            TureviaIconButton(.edit, label: named(words.edit), action: edit)
            if !note.archived {
                TureviaIconButton(.pin, label: named(words.pin), kind: note.pinned ? .secondary : .quiet) {
                    act(.pin(id: note.id))
                }
                .accessibilityAddTraits(note.pinned ? .isSelected : [])
            }
            TureviaIconButton(
                note.archived ? .restore : .archive,
                label: named(note.archived ? words.bringBack : words.toArchive)
            ) { act(.archive(id: note.id)) }
            TureviaIconButton(.delete, label: named(words.delete), action: delete)
        }
    }

    private func named(_ work: String) -> String { "\(work): \(note.name)" }
}
