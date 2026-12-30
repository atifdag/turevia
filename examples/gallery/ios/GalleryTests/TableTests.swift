import XCTest

/// Müşteri listesi ve filtre çubuğu, çalışan örnek uygulamada.
/// The list of customers and the filter bar, in the running example app.
final class TableTests: XCTestCase {
    private let app = XCUIApplication()

    override func setUp() {
        continueAfterFailure = false
        app.launchArguments = ["-AppleLanguages", "(tr)"]
        app.launch()
    }

    /// Öğe basılacak yere gelene kadar ekranı kaydırır.
    /// Scrolls the screen until the element comes to where it can be pressed.
    private func reach(_ element: XCUIElement) -> XCUIElement {
        for _ in 0..<40 where !(element.exists && element.isHittable) { app.swipeUp(velocity: .slow) }
        XCTAssertTrue(element.exists, element.description)
        return element
    }

    /// Neyi: filtre eklenince penceresinin açılması ve etiketinin seçileni yazması. Niçin: penceresi
    /// açılmayan filtre boş kalır ve kullanıcı neden bir şeyin değişmediğini anlamaz. Nasıl: şehir
    /// filtresi eklenir, Konya işaretlenir ve pencere kapatılır.
    /// What: the window of a filter opens when it is added and its tag writes what is chosen. Why: a
    /// filter whose window does not open stays empty and the user does not see why nothing changed.
    /// How: the city filter is added, Konya is ticked and the window is closed.
    func testAFilterOpensAndTellsWhatIsChosen() {
        reach(app.buttons["Filtre ekle"]).tap()
        app.buttons["Şehir"].firstMatch.tap()
        let city = app.switches["Konya"].firstMatch
        XCTAssertTrue(city.waitForExistence(timeout: 5))
        city.tap()
        app.buttons["Kapat"].firstMatch.tap()
        XCTAssertTrue(app.buttons["Şehir: Konya"].waitForExistence(timeout: 5))
    }

    /// Neyi: sayfa değişince seçimin korunması. Niçin: seçim kaybolursa kullanıcı önceki sayfada
    /// seçtiklerini fark etmeden işe katmaz. Nasıl: sayfa seçilir, sonraki sayfaya geçilir ve sayı
    /// okunur.
    /// What: the selection is kept when the page changes. Why: if it were lost, the user would leave
    /// out the ones chosen on the page before without noticing. How: the page is chosen, the next
    /// page is opened and the count is read.
    func testTheSelectionIsKeptOnTheNextPage() {
        _ = reach(app.buttons["Sütunlar"])
        let all = app.buttons.matching(NSPredicate(format: "label == %@", "Tümünü seç"))
        all.element(boundBy: all.count - 1).tap()
        reach(app.buttons["Sonraki sayfa"]).tap()
        let count = NSPredicate(format: "label CONTAINS %@", "10 seçili")
        XCTAssertTrue(app.staticTexts.matching(count).firstMatch.waitForExistence(timeout: 5))
    }
}
