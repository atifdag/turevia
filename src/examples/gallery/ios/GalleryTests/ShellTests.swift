import XCTest

/// Uygulama çerçevesi, menüler ve giriş ekranı, çalışan örnek uygulamada.
/// The app frame, the menus and the sign-in screen, in the running example app.
final class ShellTests: GalleryCase {
    override func setUp() {
        super.setUp()
        open()
    }

    /// Neyi: başka sayfaya gidip dönünce sayfanın olduğu gibi kalması. Niçin: sayfa her gidişte
    /// yeniden kurulursa kullanıcının yazdıkları kaybolur. Nasıl: sayaç artırılır, özet panosuna
    /// gidilip dönülür ve sayaca bakılır.
    /// What: a page stays as it was after going to another page and coming back. Why: if the page is
    /// built again on every visit, what the user wrote is lost. How: the counter is increased, the
    /// summary board is visited and the counter is looked at.
    func testAPageStaysAsItWasWhenTheUserComesBack() {
        go("Parçalar")
        app.buttons["Kaydet"].tap()
        XCTAssertTrue(app.staticTexts["Basılma sayısı: 1"].exists)
        go("Özet panosu", in: nil)
        XCTAssertTrue(app.staticTexts["Özet panosu"].waitForExistence(timeout: 5))
        go("Parçalar")
        XCTAssertTrue(app.staticTexts["Basılma sayısı: 1"].waitForExistence(timeout: 5))
    }

    /// Neyi: basılı tutunca açılan menü. Niçin: sağ tık menüsünün telefondaki tek yolu budur. Nasıl:
    /// kart basılı tutulur, “Kopyala” seçilir ve sayfanın seçileni yazdığına bakılır.
    /// What: the menu that opens on a long press. Why: it is the only way to the right-click menu on a
    /// phone. How: the card is held, “Kopyala” is chosen and the page must write what was chosen.
    func testHoldingOpensTheMenu() {
        go("Çerçeve")
        let card = NSPredicate(format: "label CONTAINS %@", "basılı tutun")
        app.descendants(matching: .any).matching(card).firstMatch.press(forDuration: 1.2)
        XCTAssertTrue(app.buttons["Kopyala"].waitForExistence(timeout: 5))
        app.buttons["Kopyala"].tap()
        XCTAssertTrue(app.staticTexts["Kopyala"].waitForExistence(timeout: 5))
    }

    /// Neyi: çubuktaki düğmelerin sayfadaki kartlarla aynı yerde bitmesi. Niçin: düğmeler kartların
    /// kenarından taşarsa ekran dağınık görünür. Nasıl: soldan sağa ve sağdan sola okunan dilde
    /// çubuğun son düğmesinin bittiği yer, sayfadaki kartın bittiği yerle karşılaştırılır.
    /// What: the buttons in the bar end where the cards of the page end. Why: the screen looks untidy
    /// if the buttons go past the edge of the cards. How: in a language read from left to right and in
    /// one read from right to left, where the last button of the bar ends is compared with where the
    /// card on the page ends.
    func testTheButtonsInTheBarEndWhereTheCardsDo() {
        let ends = { (words: String) in
            let card = NSPredicate(format: "label CONTAINS %@", words)
            return (self.app.buttons["Ada Brook"].frame, self.app.descendants(matching: .any).matching(card).firstMatch.frame)
        }
        go("Çerçeve")
        var (button, card) = ends("Sağ tıklayın veya basılı tutun")
        XCTAssertEqual(button.maxX, card.maxX, accuracy: 1)

        open("ar")
        go("الإطار", in: "المكونات", menu: "القائمة")
        (button, card) = ends("انقر بالزر الأيمن أو اضغط مطولًا")
        XCTAssertEqual(button.minX, card.minX, accuracy: 1)
    }

    /// Neyi: eksik alanla girilmemesi ve yanlış parolanın söylenmesi. Niçin: neyin yanlış olduğunu
    /// görmeyen kullanıcı aynı şeyi yeniden dener. Nasıl: form önce boş, sonra yanlış parolayla
    /// gönderilir.
    /// What: signing in with a missing field is stopped and a wrong password is told. Why: a user who
    /// does not see what is wrong tries the same again. How: the form is sent empty first, then with a
    /// wrong password.
    func testSigningInTellsWhatIsWrong() {
        go("Giriş yap", in: "Ekranlar")
        app.buttons["Giriş yap"].tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5))
        type("ada@example.com", into: "E-posta")
        type("yanlış", into: "Parola", secret: true)
        reach(app.buttons["Giriş yap"]).tap()
        let wrong = NSPredicate(format: "label CONTAINS %@", "E-posta veya parola yanlış.")
        XCTAssertTrue(app.descendants(matching: .any).matching(wrong).firstMatch.waitForExistence(timeout: 5))
    }
}
