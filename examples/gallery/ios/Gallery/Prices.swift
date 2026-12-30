import SwiftUI
import Turevia

/// Hücre hücre düzenlenen fiyat listesi. Kaydetmek taklittir.
/// The price list edited cell by cell. Saving is imitated.
struct Prices: View {
    @Environment(\.turevia) private var turevia
    @State private var sheet = TureviaSheet { priceSheet(language: $0) }
    @State private var saving = false
    let texts: GalleryTexts

    var body: some View {
        Heading(texts.prices)
        TureviaSheetView(texts.prices, sheet: sheet, busy: saving) {
            save()
        } tools: {
            TureviaExport { sheet.core.report(title: texts.prices) }
        }
    }

    private func save() {
        saving = true
        Task {
            try? await Task.sleep(for: .milliseconds(800))
            sheet.change { keepPrices(sheet: $0) }
            saving = false
            turevia.notices.show(texts.noticeSaved)
        }
    }
}
