import XCTest

/// Parçaların dokunma ve ekran okuyucuyla davranışı, çalışan örnek uygulamada.
/// How the parts behave with touch and a screen reader, in the running example app.
final class BasicsTests: GalleryCase {
    private func text(_ text: String) -> XCUIElement { app.staticTexts[text] }
    private func button(_ name: String) -> XCUIElement { app.buttons[name] }

    func testAWaitingButtonIgnoresPresses() {
        open("tr")
        go("Parçalar")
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
        go("Parçalar")
        button("Ayrıntılar").press(forDuration: 1)
        XCTAssertTrue(text("Son değişiklikleri gösterir").waitForExistence(timeout: 3))
        // Açık ipucu arkasındaki ekranı ekran okuyucudan gizler; önce kapatılır.
        // An open tooltip hides the screen behind it from the screen reader; it is closed first.
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.97)).tap()
        XCTAssertTrue(text("Basılma sayısı: 0").waitForExistence(timeout: 3))
    }

    func testTheLanguageOfThePhoneIsUsedUnlessTheUserChooses() {
        open("de")
        go("Settings", in: nil, menu: "Menu")
        XCTAssertTrue(app.otherElements["Language"].exists)

        button("Türkçe").tap()
        XCTAssertTrue(app.otherElements["Dil"].waitForExistence(timeout: 5))
        XCTAssertTrue(button("Türkçe").isSelected)
        XCTAssertLessThan(button("Türkçe").frame.minX, button("English").frame.minX)
    }

    func testArabicStartsFromTheRight() {
        open("ar")
        XCTAssertGreaterThan(button("القائمة").frame.minX, button("Ada Brook").frame.minX)
        go("الإعدادات", in: nil, menu: "القائمة")
        XCTAssertGreaterThan(button("Türkçe").frame.minX, button("English").frame.minX)
    }

    func testLargeTextWrapsInsteadOfBeingCut() throws {
        open(
            "tr", "-UIPreferredContentSizeCategoryName",
            "UICTContentSizeCategoryAccessibilityExtraExtraExtraLarge")
        go("Ayarlar", in: nil)
        for name in ["Turevia", "Bahar", "Yaz", "Güz", "Kış"] {
            let place = button(name).frame
            XCTAssertGreaterThanOrEqual(place.minX, 0, name)
            XCTAssertLessThanOrEqual(place.maxX, app.frame.maxX, name)
        }
        XCTAssertGreaterThan(button("Kış").frame.minY, button("Turevia").frame.minY)
    }

    func testEveryThemeIsDrawnAndPassesTheAudit() throws {
        open("tr")
        go("Ayarlar", in: nil)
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
