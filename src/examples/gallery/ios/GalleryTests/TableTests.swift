import XCTest

/// Müşteri listesi ve filtre çubuğu, çalışan örnek uygulamada.
/// The list of customers and the filter bar, in the running example app.
final class TableTests: GalleryCase {
    override func setUp() {
        super.setUp()
        open()
        go("Veri")
    }

    /// Neyi: filtre eklenince penceresinin açılması ve etiketinin seçileni yazması. Niçin: penceresi
    /// açılmayan filtre boş kalır ve kullanıcı neden bir şeyin değişmediğini anlamaz. Nasıl: şehir
    /// filtresi eklenir, Konya işaretlenir ve pencere kapatılır.
    /// What: the window of a filter opens when it is added and its tag writes what is chosen. Why: a
    /// filter whose window does not open stays empty and the user does not see why nothing changed.
    /// How: the city filter is added, Konya is ticked and the window is closed.
    func testAFilterOpensAndTellsWhatIsChosen() {
        reach(app.buttons["Filtre ekle"]).tap()
        app.buttons["Şehir"].firstMatch.tap()
        let city = app.switches["Konya"].firstMatch
        XCTAssertTrue(city.waitForExistence(timeout: 5))
        city.tap()
        app.buttons["Kapat"].firstMatch.tap()
        XCTAssertTrue(app.buttons["Şehir: Konya"].waitForExistence(timeout: 5))
    }

    /// Neyi: sayfa değişince seçimin korunması. Niçin: seçim kaybolursa kullanıcı önceki sayfada
    /// seçtiklerini fark etmeden işe katmaz. Nasıl: sayfa seçilir, sonraki sayfaya geçilir ve sayı
    /// okunur.
    /// What: the selection is kept when the page changes. Why: if it were lost, the user would leave
    /// out the ones chosen on the page before without noticing. How: the page is chosen, the next
    /// page is opened and the count is read.
    func testTheSelectionIsKeptOnTheNextPage() {
        _ = reach(app.buttons["Sütunlar"])
        let all = app.buttons.matching(NSPredicate(format: "label == %@", "Tümünü seç"))
        all.element(boundBy: all.count - 1).tap()
        reach(app.buttons["Sonraki sayfa"]).tap()
        let count = NSPredicate(format: "label CONTAINS %@", "10 seçili")
        XCTAssertTrue(app.staticTexts.matching(count).firstMatch.waitForExistence(timeout: 5))
    }

    /// Neyi: kayıtlarını sunucudan isteyen listenin dolması ve sonraki sayfayı açması. Niçin: soru
    /// arka planda gider; ekran yanıtı duymazsa liste sonsuza dek bekler. Nasıl: büyük liste açılır ve
    /// sayfa çevrilir.
    /// What: a list that asks a server for its records fills and opens the next page. Why: the query
    /// goes in the background; if the screen does not hear the answer the list waits forever. How: the
    /// large list is opened and the page is turned.
    func testTheListAsksTheServerForEachPage() {
        reach(app.buttons["Büyük liste"]).tap()
        XCTAssertTrue(app.staticTexts["1-10 / 10.000+"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["Son sayfa"].isEnabled)
        reach(app.buttons["Sonraki sayfa"]).tap()
        XCTAssertTrue(app.staticTexts["11-20 / 10.000+"].waitForExistence(timeout: 5))
    }
    /// Neyi: açık oturumların tek tek ve birlikte kapatılması, kodun yolunun değişmesi. Niçin: kişi
    /// tanımadığı cihazı çıkaramazsa hesabı açıkta kalır. Nasıl: bir cihaz, sonra ötekiler kapatılır ve
    /// SMS yoluna geçilir.
    /// What: the open sessions are closed alone and together, and the way of the code is changed. Why: if the
    /// person cannot sign out a device that is not recognized, the account stays exposed. How: one device and
    /// then the others are closed, and the way is changed to SMS.
    func testOpenSessionsAreClosed() {
        reach(app.buttons["Giriş adımları"]).tap()
        let close = app.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", "Oturumu kapat:"))
        XCTAssertTrue(close.firstMatch.waitForExistence(timeout: 5))
        XCTAssertEqual(close.count, 2)
        close.firstMatch.tap()
        XCTAssertEqual(close.count, 1)
        app.buttons["Öteki oturumları kapat"].tap()
        XCTAssertEqual(close.count, 0)
        XCTAssertTrue(app.staticTexts["Bu cihaz"].exists)
        reach(app.buttons["Kodu SMS ile al"]).tap()
        XCTAssertTrue(app.buttons["Kodu yeniden gönder"].exists)
    }

    /// Neyi: değişiklik izinin sunucudan gelmesi, arama kutusunun görünmemesi ve ayarın sınırının pencerede
    /// çizilmesi. Niçin: soru arka planda gider, sınır ise ekrandaki yazıya dönüşür; biri kopuksa kullanıcı
    /// boş veya eski bir ekran görür. Nasıl: iki sekme açılır, vadeye en az ve en çok değer yazılır.
    /// What: the record of changes comes from the server, the search box is not seen and the limit of a
    /// setting is set in a window. Why: the query goes in the background and the limit turns into a text on
    /// the screen; if one is broken the user sees an empty or an old screen. How: the two tabs are opened and
    /// a least and a most value are typed for the due days.
    func testTheHistoryComesAndALimitIsSet() {
        reach(app.buttons["Değişiklikler"]).tap()
        XCTAssertTrue(app.staticTexts["Bugün"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.textFields["Ara"].exists)
        reach(app.buttons["Kurum ayarları"]).tap()
        reach(app.buttons.matching(identifier: "Kurumlar için sınır").firstMatch).tap()
        for (name, value) in [("En az", "10"), ("En çok", "60")] {
            let box = app.textFields[name].firstMatch
            XCTAssertTrue(box.waitForExistence(timeout: 5))
            box.tap()
            box.typeText(value)
        }
        // Arkada kalan ayar formunun da “Kaydet” düğmesi vardır; yalnız penceredekine basılabilir.
        // The settings form behind has a “Kaydet” button too; only the one in the window can be pressed.
        let save = app.buttons.matching(identifier: "Kaydet").allElementsBoundByIndex
        save.first { $0.isHittable }?.tap()
        let told = NSPredicate(format: "label CONTAINS %@", "Kurumlarda 10 ile 60 arası")
        XCTAssertTrue(app.staticTexts.matching(told).firstMatch.waitForExistence(timeout: 5))
    }
}
