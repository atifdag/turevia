import SwiftUI
import Turevia

/// Belgelerin ağacı ve seçilen belgenin yeri. Yedeklerin yüklenmesi taklittir.
/// The tree of documents and the place of the chosen one. Loading the backups is imitated.
struct Documents: View {
    @Environment(\.turevia) private var turevia
    @State private var tree = TureviaTree { documentTree(language: $0) }
    @State private var loaded = false
    let texts: GalleryTexts

    var body: some View {
        VStack(alignment: .leading, spacing: TureviaSize.gap) {
            TureviaPath(tree)
            TureviaTreeView(texts.documents, tree: tree, onLoad: { _ in
                Task {
                    try? await Task.sleep(for: .milliseconds(800))
                    loaded = true
                }
            })
            TureviaDetails([(texts.fileName, tree.lines.first(where: \.chosen)?.label ?? "")])
        }
        .onChange(of: turevia.language, initial: true) { fill() }
        .onChange(of: loaded) { fill() }
    }

    private func fill() {
        tree.change { fillDocuments(tree: $0, language: turevia.language, loaded: loaded) }
    }
}
