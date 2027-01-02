import XCTest

/// Örnek uygulamayı açan ve içinde gezinen testlerin ortak bölümü.
/// What the tests that open the example app and move around in it have in common.
class GalleryCase: XCTestCase {
    let app = XCUIApplication()

    override func setUp() {
        continueAfterFailure = false
    }

    /// Uygulamayı açar. Önceki testin seçtiği dil, tema ve düzen görmezden gelinir; `fresh` ise
    /// yarım kalan form da.
    /// Opens the app. The language, theme and layout chosen by the test before are ignored; with
    /// `fresh` the unfinished form is too.
    func open(_ language: String = "tr", fresh: Bool = true, _ more: String...) {
        let kept = ["language", "theme", "look"].map { "turevia-\($0)" } + ["customers"]
        let empty = (kept + (fresh ? ["turevia-draft-job"] : [])).flatMap { ["-\($0)", ""] }
        app.launchArguments = ["-AppleLanguages", "(\(language))"] + empty + more
        app.launch()
    }

    /// Menüden bir sayfaya, istenirse sayfanın bir sekmesine geçer.
    /// Goes to a page from the menu and, if asked, to a tab of the page.
    func go(_ place: String, in section: String? = "Bileşenler", tab: String? = nil, menu: String = "Menü") {
        // Geniş ekranda menü zaten açıktır.
        // On a wide screen the menu is already open.
        if app.buttons[menu].exists { app.buttons[menu].tap() }
        if let section, !app.buttons[place].exists { app.buttons[section].tap() }
        XCTAssertTrue(app.buttons[place].waitForExistence(timeout: 5), place)
        app.buttons[place].tap()
        if let tab { app.buttons[tab].tap() }
    }

    /// Öğe basılacak yere gelene kadar ekranı kaydırır.
    /// Scrolls the screen until the element comes to where it can be pressed.
    func reach(_ element: XCUIElement) -> XCUIElement {
        for _ in 0..<24 where !(element.exists && element.isHittable) { app.swipeUp(velocity: .slow) }
        XCTAssertTrue(element.exists, element.description)
        return element
    }

    func type(_ text: String, into label: String, secret: Bool = false) {
        let box = reach((secret ? app.secureTextFields : app.textFields)[label])
        box.tap()
        // iPhone yeni parola kutusunda kendi önerisini açar; açık kalırsa yazılanlar kaybolur.
        // The iPhone opens its own suggestion at a new password box; if it stays open, what is
        // typed is lost.
        if secret, app.buttons["Güçlü Parola ile Doldur"].waitForExistence(timeout: 3) {
            app.buttons["Kapat"].firstMatch.tap()
        }
        box.typeText(text)
    }
}
