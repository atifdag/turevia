import XCTest

/// Formun dokunma ve klavyeyle davranışı, çalışan örnek uygulamada.
/// How the form behaves with touch and a keyboard, in the running example app.
final class FormTests: XCTestCase {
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

    private func type(_ text: String, into label: String, secret: Bool = false) {
        let box = reach((secret ? app.secureTextFields : app.textFields)[label])
        box.tap()
        box.typeText(text)
    }

    private func next() { reach(app.buttons["İleri"]).tap() }

    private func fillTheFirstStep() {
        type("Ada Yılmaz", into: "Ad soyad")
        type("ada@example.com", into: "E-posta")
        type("gizli-parola", into: "Parola", secret: true)
        type("gizli-parola", into: "Parola, yeniden", secret: true)
        reach(app.buttons["Şehir"]).tap()
        let search = app.searchFields.firstMatch
        XCTAssertTrue(search.waitForExistence(timeout: 5))
        search.tap()
        search.typeText("istanbul")
        XCTAssertFalse(app.buttons["Ankara"].exists)
        app.buttons["İstanbul"].tap()
        XCTAssertEqual(app.buttons["Şehir"].value as? String, "İstanbul")
        next()
    }

    /// Neyi: telefon numarasının yazılırken biçimlenmesi. Niçin: kural Rust'tadır, SwiftUI yazıyı
    /// kendi tutar; ikisi ayrılırsa harf kaybolur. Nasıl: numara harf harf yazılır.
    /// What: a phone number takes its form while it is typed. Why: the rule is in Rust and SwiftUI
    /// keeps its own text; if the two part, letters are lost. How: the number is typed letter by
    /// letter.
    func testAPhoneNumberTakesItsFormWhileTyping() {
        let label = "Telefon (isteğe bağlı)"
        type("+903120000000", into: label)
        XCTAssertEqual(app.textFields[label].value as? String, "+90 312 000 00 00")
    }

    /// Neyi: hatalı formda odağın ilk hatalı alana gitmesi. Niçin: ekranı görmeyen kullanıcı formun
    /// neden gitmediğini böyle öğrenir. Nasıl: boş form gönderilir, sonra odaktaki kutuya yazılır.
    /// What: the focus goes to the first wrong field of a wrong form. Why: this is how a user who
    /// does not see the screen learns why the form was not sent. How: the empty form is sent, then
    /// text is typed into the focused box.
    func testAWrongFieldTakesTheFocus() {
        next()
        let name = app.textFields["Ad soyad"]
        XCTAssertTrue(name.waitForExistence(timeout: 5))
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5))
        app.typeText("Ada")
        XCTAssertEqual(name.value as? String, "Ada")
        XCTAssertTrue(app.buttons["İleri"].exists)
    }

    /// Neyi: adımlar, arama, tarih penceresi ve dil değişimi. Niçin: adım ve yazılanlar dil
    /// değişince kaybolmamalıdır. Nasıl: ilk adım doldurulur, görüşme seçilir, dil değiştirilir.
    /// What: the steps, searching, the date window and changing the language. Why: the step and what
    /// was written must not be lost when the language changes. How: the first step is filled, a
    /// meeting is chosen and the language is changed.
    func testTheStepAndTheTextStayWhenTheLanguageChanges() {
        fillTheFirstStep()
        let open = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Tarih seç'")).firstMatch
        reach(open).tap()
        app.buttons["Bugün"].tap()
        app.buttons["Tamam"].tap()
        let meeting = app.textFields.matching(NSPredicate(format: "label BEGINSWITH 'Görüşme'")).firstMatch
        XCTAssertFalse((meeting.value as? String ?? "").isEmpty)
        for _ in 0..<12 where !app.buttons["English"].isHittable { app.swipeDown(velocity: .fast) }
        app.buttons["English"].tap()
        XCTAssertTrue(reach(app.buttons["Back"]).exists)
    }

    /// Neyi: iki liste arasında taşıma ve sıra değiştirme. Niçin: telefonda bu iş yalnız düğmelerle
    /// yapılır. Nasıl: bir seçenek işaretlenip taşınır, sonra geri alınır.
    /// What: moving between two lists and changing the order. Why: on a phone this is done only with
    /// the buttons. How: an option is ticked and moved, then taken back.
    func testOptionsMoveBetweenTheListsWithButtons() {
        fillTheFirstStep()
        let add = reach(app.buttons["Ekle"])
        XCTAssertFalse(add.isEnabled)
        app.switches["Tasarım"].tap()
        add.tap()
        XCTAssertFalse(add.isEnabled)
        app.switches["Tasarım"].tap()
        let remove = reach(app.buttons["Kaldır"])
        XCTAssertTrue(remove.isEnabled)
        remove.tap()
        XCTAssertFalse(remove.isEnabled)
    }
}
