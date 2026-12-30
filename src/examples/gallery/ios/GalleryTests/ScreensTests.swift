import XCTest

/// Hazır ekranlar, çalışan örnek uygulamada. Kuralların kendisi Rust'ta sınanır; burada dokunma ve
/// sorular sınanır.
/// The ready screens, in the running example app. The rules themselves are tested in Rust; touch and
/// the questions are tested here.
final class ScreensTests: GalleryCase {
    override func setUp() {
        super.setUp()
        open()
    }

    private func told(_ text: String) -> XCUIElement {
        let has = NSPredicate(format: "label CONTAINS %@", text)
        return app.buttons.matching(has).firstMatch
    }

    /// Neyi: kartın basılı tutulup öteki sütuna sürüklenmesi. Niçin: yana kayan pano sürüklemeyi
    /// kendine alırsa kart yerinde kalır. Nasıl: ilk sütunun kartı, kenarı görünen ikinci sütuna
    /// bırakılır ve kartın okunan yerine bakılır.
    /// What: a card is held and dragged to the other column. Why: if the board that scrolls sideways
    /// takes the drag for itself, the card stays where it is. How: a card of the first column is
    /// dropped on the second one, whose edge is seen, and the place read for the card is looked at.
    func testAHeldCardIsDragged() {
        go("İşler", in: "Ekranlar")
        let card = reach(told("Teklifi gönder, TRV"))
        let start = card.frame.midX
        // Ekranın en kenarı panonun değil, sayfanın boşluğudur.
        // The very edge of the screen is the margin of the page, not the board.
        let edge = app.coordinate(withNormalizedOffset: CGVector(dx: 0.93, dy: 0))
        let target = edge.withOffset(CGVector(dx: 0, dy: card.frame.midY))
        card.coordinate(withNormalizedOffset: CGVector(dx: 0.3, dy: 0.5))
            .press(forDuration: 1, thenDragTo: target, withVelocity: .slow, thenHoldForDuration: 0.3)
        let moved = NSPredicate { _, _ in abs(self.told("Teklifi gönder, TRV").frame.midX - start) > 100 }
        XCTAssertEqual(XCTWaiter.wait(for: [expectation(for: moved, evaluatedWith: nil)], timeout: 5), .completed)
    }

    /// Neyi: takvimde güne basınca o günün olaylarının yazılması. Niçin: dar ekranda çizgilerin adı
    /// yoktur; olay yalnız bu listeden okunur. Nasıl: olaysız bir güne, sonra olaylı güne basılır.
    /// What: pressing a day in the calendar writes the events of that day. Why: the lines have no
    /// names on a narrow screen; an event is read only from this list. How: a day without events is
    /// pressed, then one with an event.
    func testAPressedDayShowsItsEvents() {
        go("Takvim", in: "Ekranlar")
        app.buttons["2 Aralık 2026, Etkinlik sayısı: 0"].tap()
        XCTAssertTrue(app.staticTexts["Etkinlik yok"].waitForExistence(timeout: 5))
        told("24 Aralık 2026").tap()
        XCTAssertFalse(app.staticTexts["Etkinlik yok"].waitForExistence(timeout: 1))
    }

    /// Neyi: yarım kalan yazının sohbetler arasında durması. Niçin: yazarken başka sohbete bakan
    /// kullanıcı yazdığını kaybeder. Nasıl: bir sohbete yazılır, başkasına gidilip dönülür.
    /// What: unfinished text stays while moving between chats. Why: a user who looks at another chat
    /// while writing would lose the text. How: text is written in one chat, another is opened and the
    /// first is opened again.
    func testADraftWaitsForTheUser() {
        go("Sohbet", in: "Ekranlar")
        let box = app.textViews["İleti yazın"]
        told("Deniz Kaya").tap()
        XCTAssertTrue(box.waitForExistence(timeout: 5))
        box.tap()
        box.typeText("Yoldayım")
        app.buttons["Geri"].tap()
        told("Satış ekibi").tap()
        XCTAssertNotEqual(box.value as? String, "Yoldayım")
        app.buttons["Geri"].tap()
        told("Deniz Kaya").tap()
        XCTAssertEqual(box.value as? String, "Yoldayım")
    }

    /// Neyi: silinenlerdeki e-postanın sorulmadan silinmemesi. Niçin: oradan silinen geri gelmez.
    /// Nasıl: e-posta silinir, silinenlerde açılıp yeniden silinir ve sorunun çıktığına bakılır.
    /// What: an email among the deleted ones is not deleted without asking. Why: what is deleted from
    /// there does not come back. How: an email is deleted, opened among the deleted ones and deleted
    /// again; the question must appear.
    func testTheLastDeleteOfAnEmailIsAsked() {
        go("E-posta", in: "Ekranlar")
        told("Omar Salim").tap()
        app.buttons["Sil"].tap()
        app.buttons["Silinen"].tap()
        told("Omar Salim").tap()
        app.buttons["Sil"].tap()
        XCTAssertTrue(app.buttons["Vazgeç"].waitForExistence(timeout: 5))
    }
}
