import XCTest

/// Bildirimlerin ve pencerelerin davranışı, çalışan örnek uygulamada.
/// How the notices and the windows behave, in the running example app.
final class FeedbackTests: XCTestCase {
    private let app = XCUIApplication()

    override func setUp() {
        continueAfterFailure = false
        app.launchArguments = ["-AppleLanguages", "(tr)"]
        app.launch()
    }

    /// Öğe basılacak yere gelene kadar ekranı kaydırır.
    /// Scrolls the screen until the element comes to where it can be pressed.
    private func reach(_ element: XCUIElement) -> XCUIElement {
        for _ in 0..<12 where !(element.exists && element.isHittable) { app.swipeUp(velocity: .slow) }
        XCTAssertTrue(element.exists, element.description)
        return element
    }

    /// Neyi: hatanın kalması, biten işin çekilmesi. Niçin: okunmamış hata kaybolursa kullanıcı işin
    /// yapıldığını sanır. Nasıl: ikisi de gösterilir, biten iş gidene kadar beklenir ve hataya bakılır.
    /// What: an error stays, finished work leaves. Why: if an unread error is lost the user thinks
    /// the work was done. How: both are shown, the finished one is waited for until it leaves and the
    /// error is looked for.
    func testAnErrorStaysUntilItIsClosed() {
        reach(app.buttons["Hata"]).tap()
        app.buttons["Başarılı"].tap()
        let error = app.staticTexts["Hata: Sunucuya ulaşılamadı"]
        let done = app.staticTexts["Başarılı: Kayıt kaydedildi"]
        XCTAssertTrue(error.waitForExistence(timeout: 5))
        let gone = expectation(for: NSPredicate(format: "exists == false"), evaluatedWith: done)
        wait(for: [gone], timeout: 10)
        XCTAssertTrue(error.exists)
        app.buttons["Kapat"].tap()
        XCTAssertFalse(error.waitForExistence(timeout: 1))
    }

    /// Neyi: silmeden önce sorulması ve “Geri al”. Niçin: yanlış dokunuş kaydı götürmemelidir. Nasıl:
    /// önce vazgeçilir, sonra silinir ve bildirimdeki düğmeyle geri getirilir.
    /// What: the question before deleting, and “Undo”. Why: a wrong touch must not take the record
    /// away. How: it is cancelled first, then deleted and brought back with the button of the notice.
    func testDeletingAsksAndCanBeUndone() {
        let title = app.staticTexts["Ada Brook silinsin mi?"]
        let delete = reach(app.buttons.matching(identifier: "Sil").element(boundBy: 1))
        delete.tap()
        XCTAssertTrue(title.waitForExistence(timeout: 5))
        app.buttons["Vazgeç"].firstMatch.tap()
        XCTAssertFalse(title.waitForExistence(timeout: 1))
        delete.tap()
        XCTAssertTrue(title.waitForExistence(timeout: 5))
        app.buttons["Sil"].firstMatch.tap()
        let undo = app.buttons["Geri al"]
        XCTAssertTrue(undo.waitForExistence(timeout: 5))
        undo.tap()
        XCTAssertTrue(app.staticTexts["Başarılı: Ada Brook geri getirildi"].waitForExistence(timeout: 5))
    }
}
