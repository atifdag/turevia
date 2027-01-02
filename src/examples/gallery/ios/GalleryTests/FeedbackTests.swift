import XCTest

/// Bildirimlerin ve pencerelerin davranışı, çalışan örnek uygulamada.
/// How the notices and the windows behave, in the running example app.
final class FeedbackTests: GalleryCase {
    override func setUp() {
        super.setUp()
        open()
        go("Parçalar", tab: "Geri bildirim")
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
        let delete = reach(app.buttons["Sil"].firstMatch)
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

    /// Neyi: sunucu hatasının cümlesi, kodu ve düğmesi. Niçin: kod görünmezse kullanıcı destek ekibine
    /// ne söyleyeceğini bilemez. Nasıl: örnek hataya bakılır ve “Yeniden dene”ye basılır.
    /// What: the sentence, the code and the button of a server fault. Why: if the code is not seen the
    /// user does not know what to tell the support team. How: the sample fault is looked at and
    /// “Retry” is pressed.
    func testAFaultIsToldWithItsCode() {
        XCTAssertTrue(reach(app.staticTexts["Hata kodu: 7K3M9QX2V0AB"]).exists)
        XCTAssertTrue(app.staticTexts["Şu anda bağlanılamıyor. Biraz sonra tekrar deneyin."].exists)
        let retry = app.buttons.matching(identifier: "Yeniden dene")
        reach(retry.element(boundBy: retry.count - 1)).tap()
        XCTAssertTrue(app.staticTexts["Hata: Kayıt bulunamadı."].waitForExistence(timeout: 5))
    }
}
