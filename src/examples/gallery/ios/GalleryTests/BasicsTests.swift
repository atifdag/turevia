import XCTest

/// Parçaların dokunma ve ekran okuyucuyla davranışı, çalışan örnek uygulamada.
/// How the parts behave with touch and a screen reader, in the running example app.
final class BasicsTests: GalleryCase {
    private func text(_ text: String) -> XCUIElement { app.staticTexts[text] }
    private func button(_ name: String) -> XCUIElement { app.buttons[name] }

    /// Neyi: bekleyen düğmenin basışı almaması. Niçin: iş iki kez başlamamalıdır. Nasıl: düğmeye
    /// beklemezken, beklerken ve bekleme bitince basılır, sayı okunur.
    /// What: a waiting button takes no press. Why: the work must not start twice. How: the button
    /// is pressed before, during and after the wait and the count is read.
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

    /// Neyi: basılı tutunca ipucunun çıkması ve düğmeye basılmaması. Niçin: ne yaptığını öğrenmek
    /// isteyen kullanıcı işi başlatmış olmamalıdır. Nasıl: düğme bir saniye tutulur, ipucu
    /// kapatılır ve sayı okunur.
    /// What: holding opens the tip and does not press. Why: a user who only wants to learn what a
    /// button does must not start the work. How: the button is held for a second, the tip is closed
    /// and the count is read.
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

    /// Neyi: telefonun dilinin, kullanıcı seçince de onun dilinin kullanılması. Niçin: hazır
    /// olmayan dilde ekran boş veya karışık yazılarla açılmamalıdır. Nasıl: Almanca telefonda
    /// İngilizce beklenir, sonra Türkçe seçilir.
    /// What: the language of the phone is used, and that of the user once chosen. Why: in a
    /// language that is not ready the screen must not open with empty or mixed texts. How: English
    /// is expected on a German phone, then Turkish is chosen.
    func testTheLanguageOfThePhoneIsUsedUnlessTheUserChooses() {
        open("de")
        go("Settings", in: nil, menu: "Menu")
        XCTAssertTrue(app.otherElements["Language"].exists)

        button("Türkçe").tap()
        XCTAssertTrue(app.otherElements["Dil"].waitForExistence(timeout: 5))
        XCTAssertTrue(button("Türkçe").isSelected)
        XCTAssertLessThan(button("Türkçe").frame.minX, button("English").frame.minX)
    }

    /// Neyi: Arapçada ekranın sağdan başlaması. Niçin: tek parça bile ters kalırsa düzen bozulur.
    /// Nasıl: üst çubukta ve ayarlarda ilk olanın ötekinin sağında durduğuna bakılır.
    /// What: in Arabic the screen starts from the right. Why: even one part left the other way
    /// breaks the layout. How: the first item must stand to the right of the next one in the top
    /// bar and in the settings.
    func testArabicStartsFromTheRight() {
        open("ar")
        XCTAssertGreaterThan(button("القائمة").frame.minX, button("Ada Brook").frame.minX)
        go("الإعدادات", in: nil, menu: "القائمة")
        XCTAssertGreaterThan(button("Türkçe").frame.minX, button("English").frame.minX)
    }

    /// Neyi: en büyük yazı boyunda seçeneklerin alt satıra geçmesi. Niçin: ekrandan taşan seçeneğe
    /// basılamaz. Nasıl: en büyük boyla açılır, bütün temaların ekranın içinde kaldığına bakılır.
    /// What: options wrap at the largest text size. Why: an option that leaves the screen cannot be
    /// pressed. How: the app opens with the largest size and every theme must stay inside the
    /// screen.
    func testLargeTextWrapsInsteadOfBeingCut() throws {
        open(
            "tr", "-UIPreferredContentSizeCategoryName",
            "UICTContentSizeCategoryAccessibilityXXXL")
        go("Ayarlar", in: nil)
        for name in ["Sade", "Turevia", "Bahar", "Yaz", "Güz", "Kış"] {
            let place = button(name).frame
            XCTAssertGreaterThanOrEqual(place.minX, 0, name)
            XCTAssertLessThanOrEqual(place.maxX, app.frame.maxX, name)
        }
        XCTAssertGreaterThan(button("Kış").frame.minY, button("Turevia").frame.minY)
    }

    /// Neyi: bütün temaların açık ve koyu çizilmesi ve sistemin erişilebilirlik denetiminden
    /// geçmesi. Niçin: adsız veya küçük bir düğme ancak böyle bir denetimde görülür. Nasıl: on
    /// iki görünüm seçilip ekran görüntüsü alınır, sonra denetim çalışır.
    /// What: every theme is drawn light and dark and the accessibility audit of the system passes.
    /// Why: a button without a name or one that is too small is noticed only by such an audit. How:
    /// the twelve looks are chosen and pictured, then the audit runs.
    func testEveryThemeIsDrawnAndPassesTheAudit() throws {
        open("tr")
        go("Ayarlar", in: nil)
        for theme in ["Sade", "Turevia", "Bahar", "Yaz", "Güz", "Kış"] {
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
