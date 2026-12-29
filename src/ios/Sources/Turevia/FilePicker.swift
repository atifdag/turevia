import SwiftUI
import UniformTypeIdentifiers

/// Telefonda seçilen dosya: yeri, adı ve boyutu. Dosyayı okurken
/// `place.startAccessingSecurityScopedResource()` çağrılır.
/// A file chosen on the phone: its place, name and size. Call
/// `place.startAccessingSecurityScopedResource()` while reading the file.
public struct TureviaPicked {
    public let place: URL
    public let name: String
    public let size: Int64
}

/// Dosya seçme ve seçilenlerin listesi. Düğme telefonun dosya penceresini açar.
/// Choosing files and the list of the chosen ones. The button opens the phone's file window.
///
/// - `many`: birden çok dosya seçilir mi?
///   Can more than one file be chosen?
/// - `kinds`: kabul edilen uzantılar; boşsa hepsi.
///   The extensions accepted; all of them if empty.
public struct TureviaFilePicker: View {
    @Environment(\.turevia) private var turevia
    @State private var open = false
    private let naming: TureviaNaming
    private let files: [ListedFile]
    private let many: Bool
    private let kinds: [String]
    private let onRetry: (Int64) -> Void
    private let onRemove: (Int64) -> Void
    private let onPick: ([TureviaPicked]) -> Void

    public init(
        _ naming: TureviaNaming,
        files: [ListedFile],
        many: Bool = true,
        kinds: [String] = [],
        onRetry: @escaping (Int64) -> Void = { _ in },
        onRemove: @escaping (Int64) -> Void,
        onPick: @escaping ([TureviaPicked]) -> Void
    ) {
        self.naming = naming
        self.files = files
        self.many = many
        self.kinds = kinds
        self.onRetry = onRetry
        self.onRemove = onRemove
        self.onPick = onPick
    }

    public var body: some View {
        let colors = turevia.colors
        let words = turevia.words
        let shape = RoundedRectangle(cornerRadius: TureviaSize.controlRadius)
        Headed(naming: naming) {
            TureviaButton(words.chooseFiles, icon: .upload) { open = true }
                .accessibilityLabel("\(words.chooseFiles): \(naming.title(words))")
                .accessibilityHint(naming.error ?? naming.help ?? "")
                .reached()
                .frame(maxWidth: .infinity)
                .padding(TureviaSize.gap * 2)
                .background(colors.field, in: shape)
                .overlay(shape.strokeBorder(naming.error == nil ? colors.control : colors.danger))
            ForEach(files, id: \.id) { FileRow(file: $0, onRetry: onRetry, onRemove: onRemove) }
        }
        .fileImporter(isPresented: $open, allowedContentTypes: types, allowsMultipleSelection: many) { result in
            guard case .success(let places) = result else { return }
            let picked = places.compactMap(about)
            if !picked.isEmpty { onPick(picked) }
        }
    }

    /// Telefonun tanımadığı bir uzantı varsa pencere bütün dosyaları gösterir; kuralı form denetler.
    /// If the phone does not know one of the extensions, the window shows all files; the form checks
    /// the rule.
    private var types: [UTType] {
        let known = kinds.compactMap { UTType(filenameExtension: $0) }
        return known.isEmpty || known.count < kinds.count ? [.item] : known
    }

    private func about(_ place: URL) -> TureviaPicked? {
        let opened = place.startAccessingSecurityScopedResource()
        defer { if opened { place.stopAccessingSecurityScopedResource() } }
        guard let size = try? place.resourceValues(forKeys: [.fileSizeKey]).fileSize else { return nil }
        return TureviaPicked(place: place, name: place.lastPathComponent, size: Int64(size))
    }
}

private struct FileRow: View {
    @Environment(\.turevia) private var turevia
    let file: ListedFile
    let onRetry: (Int64) -> Void
    let onRemove: (Int64) -> Void

    var body: some View {
        let words = turevia.words
        let colors = turevia.colors
        let failed = file.state == .failed
        VStack(spacing: 0) {
            HStack(spacing: TureviaSize.gap) {
                HStack(spacing: TureviaSize.gap) {
                    mark
                    VStack(alignment: .leading, spacing: 0) {
                        Text(file.name).lineLimit(1).truncationMode(.middle)
                        Text("\(file.size) · \(file.told)")
                            .font(turevia.font(TureviaSize.smallText))
                            .foregroundStyle(failed ? colors.danger : colors.muted)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
                .accessibilityElement(children: .ignore)
                .accessibilityLabel("\(file.name), \(file.size), \(file.told)")
                if failed {
                    TureviaIconButton(.refresh, label: "\(words.retry): \(file.name)") { onRetry(file.id) }
                }
                TureviaIconButton(.close, label: "\(words.remove): \(file.name)") { onRemove(file.id) }
            }
            if case .going(let percent) = file.state {
                ProgressView(value: Double(percent), total: 100).accessibilityHidden(true)
            }
        }
        // Gönderilemeyen dosyayı ekran okuyucu kendiliğinden söyler.
        // The screen reader says a file that could not be sent by itself.
        .onChange(of: failed) { _, now in
            if now { AccessibilityNotification.Announcement("\(file.name), \(file.told)").post() }
        }
    }

    private var mark: some View {
        let colors = turevia.colors
        switch file.state {
        case .done: return TureviaSymbol(.success).foregroundStyle(colors.success)
        case .failed: return TureviaSymbol(.error).foregroundStyle(colors.danger)
        case .waiting, .going: return TureviaSymbol(.file).foregroundStyle(colors.muted)
        }
    }
}
