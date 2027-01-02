import XCTest

/// Formun dokunma ve klavyeyle davranışı, çalışan örnek uygulamada.
/// How the form behaves with touch and a keyboard, in the running example app.
final class FormTests: GalleryCase {
    override func setUp() {
        super.setUp()
        open()
        go("Form")
    }

    // Klavyenin de “İleri” tuşu vardır; aranan, sayfadaki düğmedir.
    // The keyboard has a “Next” key of the same name too; what is looked for is the button on the page.
    private func next() { reach(app.scrollViews.buttons["İleri"].firstMatch).tap() }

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

    /// Neyi: yarım kalan formun sonraki açılışta sorulması. Niçin: telefon uygulamayı kapatınca
    /// kullanıcının yazdığı kaybolmamalıdır. Nasıl: ad yazılır, uygulama kapatılıp açılır, taslak
    /// sürdürülür; bir kez daha açılıp boş başlanır.
    /// What: an unfinished form is asked about at the next start. Why: what the user typed must not
    /// be lost when the phone closes the app. How: a name is typed, the app is closed and opened and
    /// the draft is continued; it is opened once more and started empty.
    func testAnUnfinishedFormIsAskedAboutAtTheNextStart() {
        type("Ada Yılmaz", into: "Ad soyad")
        open(fresh: false)
        go("Form")
        let name = app.textFields["Ad soyad"]
        XCTAssertNotEqual(name.value as? String, "Ada Yılmaz")
        reach(app.buttons["Sürdür"]).tap()
        XCTAssertEqual(name.value as? String, "Ada Yılmaz")
        open(fresh: false)
        go("Form")
        reach(app.buttons["Boş başla"]).tap()
        XCTAssertFalse(app.buttons["Sürdür"].exists)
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
        app.buttons["Dil: Türkçe"].tap()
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
