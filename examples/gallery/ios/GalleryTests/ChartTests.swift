import XCTest

/// Grafiğin ve özet kartının okunması, çalışan örnek uygulamada.
/// How the chart and the summary card are read, in the running example app.
final class ChartTests: XCTestCase {
    private let app = XCUIApplication()

    override func setUp() {
        continueAfterFailure = false
        app.launchArguments = ["-AppleLanguages", "(tr)"]
        app.launch()
    }

    /// Öğe basılacak yere gelene kadar ekranı kaydırır.
    /// Scrolls the screen until the element comes to where it can be pressed.
    private func reach(_ element: XCUIElement) -> XCUIElement {
        for _ in 0..<24 where !(element.exists && element.isHittable) { app.swipeUp(velocity: .slow) }
        XCTAssertTrue(element.exists, element.description)
        return element
    }

    /// Neyi: dokunulan yerin değerlerinin okunması. Niçin: çizim ile dokunma yeri kayarsa yanlış
    /// ayın değeri okunur. Nasıl: grafiğin sonuna dokunulur ve son ayın okunduğuna bakılır.
    /// What: the values of the touched place are read. Why: if the drawing and the touch drift apart,
    /// the value of the wrong month is read. How: the end of the chart is touched and the last month
    /// must be read.
    func testTheTouchedPlaceIsRead() {
        // Kartın başlığı da aynı adı taşır; aranan yazı değil, grafiktir.
        // The title of the card has the same name; what is looked for is the chart, not the text.
        let text = XCUIElement.ElementType.staticText.rawValue
        let sales = NSPredicate(format: "label == %@ AND elementType != %d", "Satışlar", text)
        let chart = reach(app.descendants(matching: .any).matching(sales).firstMatch)
        chart.coordinate(withNormalizedOffset: CGVector(dx: 0.95, dy: 0.5)).tap()
        XCTAssertTrue((chart.value as? String ?? "").hasPrefix("Aralık"))
    }

    /// Neyi: özet kartının tek cümle olarak okunması. Niçin: ok ve renk ekran okuyucuya hiçbir şey
    /// söylemez. Nasıl: azalan sipariş sayısının kartında yönün sözle okunduğuna bakılır.
    /// What: the summary card is read as one sentence. Why: the arrow and the color tell nothing to a
    /// screen reader. How: the card of the falling number of orders must tell its direction in words.
    func testTheSummaryTellsItsDirectionInWords() {
        let said = NSPredicate(format: "label BEGINSWITH %@ AND label CONTAINS %@", "Siparişler: 1.486", "Azalış")
        _ = reach(app.descendants(matching: .any).matching(said).firstMatch)
    }
}
