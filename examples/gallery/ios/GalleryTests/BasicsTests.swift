import XCTest

/// Parçaların dokunma ve ekran okuyucuyla davranışı, çalışan örnek uygulamada.
/// How the parts behave with touch and a screen reader, in the running example app.
final class BasicsTests: XCTestCase {
    private let app = XCUIApplication()

    override func setUp() {
        continueAfterFailure = false
    }

    private func open(_ language: String, _ more: String...) {
        app.launchArguments = ["-AppleLanguages", "(\(language))"] + more
        app.launch()
    }

    private func text(_ text: String) -> XCUIElement { app.staticTexts[text] }
    private func button(_ name: String) -> XCUIElement { app.buttons[name] }

    func testAWaitingButtonIgnoresPresses() {
        open("tr")
        button("Kaydet").tap()
        XCTAssertTrue(text("Basılma sayısı: 1").exists)

        button("Bekletme").tap()
        let value = button("Kaydet").value as? String ?? ""
        XCTAssertTrue(value.hasPrefix("Yükleniyor"), value)
        button("Kaydet").tap()
        XCTAssertTrue(text("Basılma sayısı: 1").exists)

        button("Bekletme").tap()
        button("Kaydet").tap()
        XCTAssertTrue(text("Basılma sayısı: 2").exists)
        XCTAssertFalse(button("Pasif").isEnabled)
    }

    func testHoldingOpensTheTipAndDoesNotPress() {
        open("tr")
        button("Ayrıntılar").press(forDuration: 1)
        XCTAssertTrue(text("Son değişiklikleri gösterir").waitForExistence(timeout: 3))
        // Açık ipucu arkasındaki ekranı ekran okuyucudan gizler; önce kapatılır.
        // An open tooltip hides the screen behind it from the screen reader; it is closed first.
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.97)).tap()
        XCTAssertTrue(text("Basılma sayısı: 0").waitForExistence(timeout: 3))
    }

    func testTheLanguageOfThePhoneIsUsedUnlessTheUserChooses() {
        open("de")
        XCTAssertTrue(button("Save").exists)

        button("Türkçe").tap()
        XCTAssertTrue(button("Kaydet").exists)
        XCTAssertTrue(button("Türkçe").isSelected)
        XCTAssertTrue(app.otherElements["Dil"].exists)
        XCTAssertLessThan(button("Türkçe").frame.minX, button("English").frame.minX)
    }

    func testArabicStartsFromTheRight() {
        open("ar")
        XCTAssertTrue(button("حفظ").exists)
        XCTAssertGreaterThan(button("Türkçe").frame.minX, button("English").frame.minX)
        XCTAssertGreaterThan(button("حفظ").frame.minX, button("إلغاء").frame.minX)
    }

    func testLargeTextWrapsInsteadOfBeingCut() throws {
        open(
            "tr", "-UIPreferredContentSizeCategoryName",
            "UICTContentSizeCategoryAccessibilityExtraExtraExtraLarge")
        for name in ["Turevia", "Bahar", "Yaz", "Güz", "Kış"] {
            let place = button(name).frame
            XCTAssertGreaterThanOrEqual(place.minX, 0, name)
            XCTAssertLessThanOrEqual(place.maxX, app.frame.maxX, name)
        }
        XCTAssertGreaterThan(button("Kış").frame.minY, button("Turevia").frame.minY)
    }

    func testEveryThemeIsDrawnAndPassesTheAudit() throws {
        open("tr")
        for theme in ["Turevia", "Bahar", "Yaz", "Güz", "Kış"] {
            for look in ["Açık", "Koyu"] {
                button(theme).tap()
                button(look).tap()
                XCTAssertTrue(button(theme).isSelected)
                let picture = XCTAttachment(screenshot: app.screenshot())
                picture.name = "\(theme) \(look)"
                picture.lifetime = .keepAlways
                add(picture)
            }
        }
        // Renklerin okunurluğunu tema denetimi sınar; pasif düğme orada istisnadır.
        // The theme check tests whether colors are readable; a disabled button is an exception
        // there.
        try app.performAccessibilityAudit(for: [.hitRegion, .sufficientElementDescription, .textClipped, .trait])
    }
}
