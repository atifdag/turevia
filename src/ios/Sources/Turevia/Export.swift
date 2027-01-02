import SwiftUI
import UniformTypeIdentifiers
import WebKit

/// “Dışa aktar” düğmesi; Excel ve PDF seçeneklerini açar. Dosyanın yerini telefonun kendi penceresi
/// sorar, PDF telefonun yazdırma penceresinden saklanır.
/// The “Export” button; it opens the Excel and PDF options. The phone's own window asks where the
/// file goes, and the PDF is stored from the phone's print window.
///
/// `report` raporu verir; dışa aktarılacağı anda çağrılır. Tablo verilirse filtreden geçen bütün
/// kayıtlar girer; kayıtlar sunucudaysa bölüm bölüm istenir ve o sırada düğmeye basılamaz.
/// `report` gives the report; it is called at the moment of exporting. If a table is given, all
/// records that pass the filters go in; if they are on a server they are asked for part by part and
/// the button cannot be pressed meanwhile.
@MainActor
public struct TureviaExport: View {
    @Environment(\.turevia) private var turevia
    @State private var file: ExcelFile?
    @State private var printer = Printer()
    @State private var busy = false
    private let make: @MainActor () async -> WholeReport

    public init(_ report: @escaping () -> PhoneReport) {
        make = { WholeReport(report: report(), fault: nil, note: nil) }
    }

    /// `title` raporun ve dosyanın adıdır. Sunucudan en çok `most` kayıt aktarılır; sınır aşılırsa
    /// bildirim gösterilir.
    /// `title` is the name of the report and of the file. At most `most` records are exported from the
    /// server; if there are more, a notice is shown.
    public init(_ title: String, table: TureviaTable, most: UInt32 = 50_000) {
        make = {
            let core = table.core
            return await inBackground { core.wholeReport(title: title, most: most) }
        }
    }

    private func give(_ act: @escaping @MainActor (PhoneReport) -> Void) {
        busy = true
        Task {
            let whole = await make()
            busy = false
            if let fault = whole.fault { turevia.notices.show(fault, language: turevia.language) }
            if let note = whole.note { turevia.notices.show(note, tone: .warning) }
            if let report = whole.report { act(report) }
        }
    }

    public var body: some View {
        let words = turevia.words
        let saving = Binding(get: { file != nil }, set: { if !$0 { file = nil } })
        Menu {
            Button(words.exportExcel) { give { file = ExcelFile(report: $0) } }
            Button(words.exportPdf) { give { printer.print($0) } }
        } label: {
            TureviaSymbol(.download)
                .foregroundStyle(turevia.colors.text)
                .frame(width: TureviaSize.touch, height: TureviaSize.touch)
                .contentShape(Rectangle())
        }
        .accessibilityLabel(words.export)
        .disabled(busy)
        .fileExporter(
            isPresented: saving,
            document: file,
            contentType: file?.type ?? .data,
            defaultFilename: file?.report.fileName
        ) { result in
            switch result {
            case .success: turevia.notices.show(words.fileSaved)
            case .failure: turevia.notices.show(words.fileNotSaved, tone: .danger)
            }
        }
    }
}

private struct ExcelFile: FileDocument {
    static let readableContentTypes: [UTType] = [.data]
    let report: PhoneReport

    var type: UTType { UTType(mimeType: report.mediaType) ?? .data }

    init(report: PhoneReport) { self.report = report }

    /// Dosya yalnız yazılır.
    /// The file is only written.
    init(configuration: ReadConfiguration) throws { throw CocoaError(.featureUnsupported) }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: report.excel)
    }
}

/// Rapor sayfasını yükler ve yazdırma penceresini açar; sayfa o zamana kadar burada tutulur.
/// Loads the page of the report and opens the print window; the page is kept here until then.
@MainActor
private final class Printer: NSObject, WKNavigationDelegate {
    private var page: WKWebView?
    private var title = ""

    func print(_ report: PhoneReport) {
        // Sayfa yalnız kâğıda çevrilir; içindeki betikler çalışmaz.
        // The page is only turned into paper; the scripts in it do not run.
        let settings = WKWebViewConfiguration()
        settings.defaultWebpagePreferences.allowsContentJavaScript = false
        let page = WKWebView(frame: CGRect(x: 0, y: 0, width: 595, height: 842), configuration: settings)
        page.navigationDelegate = self
        title = report.title
        page.loadHTMLString(report.page, baseURL: nil)
        self.page = page
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        let info = UIPrintInfo(dictionary: nil)
        info.jobName = title
        info.outputType = .general
        let window = UIPrintInteractionController.shared
        window.printInfo = info
        window.printFormatter = webView.viewPrintFormatter()
        window.present(animated: true) { [weak self] _, _, _ in self?.page = nil }
    }
}
