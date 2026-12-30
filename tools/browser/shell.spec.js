// Uygulama çerçevesini ve hazır ekranları gerçek tarayıcılarda sınar.
// Tests the app frame and the ready screens in real browsers.

import { expect, focused, open, reload, root, test } from "./page.js";

const at = (page, name, rest = "lang=tr") => open(page, `/hydrate/?page=${name}&${rest}`);

test.describe("çerçeve", () => {
  // Neyi: menünün kayan bölümü ile alttaki Ayarlar satırının aynı genişlikte olması. Niçin:
  // kaydırma çubuğu yer kaplayınca iki bölüm hizasız kalır. Nasıl: ikisi menünün kenarlarıyla
  // ölçülür, sonra Ayarlar'a klavyeyle gidilir.
  // What: the scrolled part of the menu and the settings row below have the same width. Why: when a
  // scroll bar takes room, the two parts go out of line. How: both are measured against the edges
  // of the menu, then the settings are opened by keyboard.
  test("Bahar temasında Ayarlar ve kaydırılan liste aynı menü sütununu kaplar", async ({ page }) => {
    await at(page, "clients", "lang=tr&theme=spring");
    await expect(root(page)).toHaveAttribute("data-theme", "spring");
    const menu = page.getByRole("navigation", { name: "Menü" });
    const settings = menu.getByRole("link", { name: "Ayarlar" });
    await expect(settings).toBeVisible();
    const bounds = await menu.boundingBox();
    const lists = menu.locator(".tv-nav-inside > .tv-places");
    await expect(lists).toHaveCount(2);
    for (const rows of await lists.all()) {
      const box = await rows.boundingBox();
      expect(box.x).toBeCloseTo(bounds.x, 0);
      expect(box.width).toBeCloseTo(bounds.width, 0);
    }
    await settings.press("Enter");
    await expect(settings).toHaveAttribute("aria-current", "page");
    await expect(page.locator("h1")).toHaveText("Ayarlar");
  });

  // Neyi: gezinme menüsünün kullanılması. Niçin: tarayıcının geri düğmesi, arama ve dar menü aynı
  // yere bakar; biri şaşarsa işaretli satır yanlış olur. Nasıl: sayfaya gidilip dönülür, aranır,
  // menü kısayolla daraltılır ve sayfa yenilenir.
  // What: the navigation menu is used. Why: the back button of the browser, the search and the slim
  // menu look at the same place, and if one goes wrong the marked row is wrong. How: a page is
  // opened and left, a search is made, the menu is made slim with a shortcut and the page is
  // reloaded.
  test("menüden gidilir, geri dönülür, menüde aranır ve hâli hatırlanır", async ({ page }) => {
    await at(page, "overview");
    const menu = page.getByRole("navigation", { name: "Menü" });
    const components = menu.getByRole("button", { name: "Bileşenler" });
    await expect(components).toHaveAttribute("aria-expanded", "false");
    await components.press("Enter");
    await menu.getByRole("link", { name: "Form" }).press("Enter");
    await expect(page.locator("h1")).toHaveText("Form");
    await expect(page).toHaveURL(/page=form/);
    await expect(menu.getByRole("link", { name: "Form" })).toHaveAttribute("aria-current", "page");
    await page.goBack();
    await expect(page.locator("h1")).toHaveText("Özet panosu");

    await menu.getByRole("searchbox").fill("KAYIT");
    await expect(menu.getByRole("link")).toHaveText(["Kayıt ol", "Ayarlar"]);
    await menu.getByRole("searchbox").fill("");

    await page.keyboard.press("ControlOrMeta+b");
    await expect(menu.getByRole("searchbox")).toHaveCount(0);
    await components.press("Enter");
    await expect(focused(page)).toHaveText("Parçalar");
    await page.keyboard.press("Escape");
    await expect(components).toBeFocused();
    await reload(page);
    await expect(page.locator(".tv-nav-slim")).toHaveCount(1);
    await page.getByRole("button", { name: "Menü", exact: true }).press("Enter");
    await expect(menu).toBeHidden();
  });

  // Neyi: başka sayfaya geçince öteki bölümlerin kapanması ve seçili satırın görünür kalması. Niçin:
  // açık kalan bölümler birikirse menü uzar, kullanıcı nerede olduğunu göremez. Nasıl: alçak
  // pencerede üstteki bölüm açıkken alttaki açılır, son yerine gidilir ve satırın yeri ölçülür.
  // What: going to another page closes the other sections and the chosen row stays in view. Why: if
  // open sections pile up the menu grows and the user cannot see where they are. How: in a low
  // window the lower section is opened while the upper one is open, its last place is gone to and
  // the place of the row is measured.
  test("başka sayfaya geçince öteki bölümler kapanır, seçili satır görünür kalır", async ({ page }) => {
    await page.setViewportSize({ width: 1200, height: 420 });
    await at(page, "form");
    const menu = page.getByRole("navigation", { name: "Menü" });
    const section = (name) => menu.getByRole("button", { name });
    await section("Ekranlar").press("Enter");
    await expect(section("Bileşenler")).toHaveAttribute("aria-expanded", "true");
    await menu.getByRole("link", { name: "Açılış ekranı" }).press("Enter");
    await page.goBack();
    await expect(section("Bileşenler")).toHaveAttribute("aria-expanded", "true");
    await expect(section("Ekranlar")).toHaveAttribute("aria-expanded", "false");
    await section("Müşteri ilişkileri").press("Enter");
    await menu.getByRole("link", { name: "Kampanyalar" }).press("Enter");
    await expect(section("Bileşenler")).toHaveAttribute("aria-expanded", "false");
    await expect(section("Müşteri ilişkileri")).toHaveAttribute("aria-expanded", "true");
    await expect(menu.getByRole("link", { name: "Kampanyalar" })).toBeInViewport({ ratio: 1 });
  });

  // Neyi: komut penceresiyle gezilmesi ve iş yapılması. Niçin: sık yapılan iş her seferinde yeniden
  // yazılmamalı, başta durmalıdır. Nasıl: iki kısa sözle sayfa bulunur, pencere yeniden açılıp ilk
  // satır okunur ve koyu görünüm seçilir.
  // What: the command window opens pages and does work. Why: work done often must stand first
  // instead of being typed again. How: a page is found with two short words, the window is opened
  // again and its first row is read, and the dark look is chosen.
  test("komut aramasından sayfaya gidilir ve iş yapılır, son kullanılan başa geçer", async ({ page }) => {
    await at(page, "overview");
    const box = page.getByRole("combobox", { name: "Ara veya komut yaz" });
    const rows = page.locator(".tv-palette").getByRole("option");
    await page.keyboard.press("ControlOrMeta+k");
    await expect(box).toBeFocused();
    await page.keyboard.type("bile ver");
    await expect(rows).toHaveText(["VeriBileşenler"]);
    await page.keyboard.press("Enter");
    await expect(page.locator("h1")).toHaveText("Veri");
    await page.keyboard.press("ControlOrMeta+k");
    await expect(rows.first()).toHaveText("VeriBileşenler");
    await page.keyboard.type("koyu");
    await page.keyboard.press("Enter");
    await expect(root(page)).toHaveAttribute("data-look", "dark");
    await page.keyboard.press("ControlOrMeta+k");
    await page.keyboard.press("Escape");
    await expect(box).toBeHidden();
  });

  // Neyi: açılır menünün klavyeyle ve sağ tıkla kullanılması. Niçin: pasif satırda duran odak
  // boşuna basış demektir; uzakta açılan menü de aranır. Nasıl: satırlar oklarla gezilir, sağ tıkla
  // açılan yer ölçülür ve odağın dönüşüne bakılır.
  // What: a menu is used by keyboard and by right click. Why: a focus that stops on a disabled row
  // means a press for nothing, and a menu that opens far away has to be searched for. How: the rows
  // are walked with the arrows, the place opened by a right click is measured and the return of the
  // focus is looked at.
  test("menü klavyeyle gezilir, pasif satır atlanır, sağ tık yerinde açılır", async ({ page }) => {
    await at(page, "frame");
    const button = page.getByRole("button", { name: "Seçenekler" });
    await button.press("ArrowDown");
    await expect(focused(page)).toHaveText("Aç");
    await page.keyboard.press("ArrowUp");
    await expect(focused(page)).toHaveText(process.platform === "darwin" ? "Sil⌦" : "SilDelete");
    await page.keyboard.press("ArrowUp");
    await expect(focused(page)).toHaveText(/^Kopyala/);
    await page.keyboard.press("Escape");
    await expect(button).toBeFocused();

    const target = page.getByRole("group", { name: "Sağ tıklayın veya basılı tutun" });
    await target.focus();
    await target.click({ button: "right", position: { x: 40, y: 30 } });
    const menu = page.getByRole("menu");
    await expect(menu).toBeVisible();
    const [own, place] = [await menu.boundingBox(), await target.boundingBox()];
    expect(Math.abs(own.x - place.x - 40)).toBeLessThan(4);
    await menu.getByRole("menuitem", { name: "Düzenle" }).click();
    await expect(menu).toHaveCount(0);
    await expect(page.locator(".tv-notices")).toContainText("Düzenle");
    await expect(target).toBeFocused();
  });

  // Neyi: panelin boyutlanması ve kapanması. Niçin: kenarı yalnız fareyle çekilen panel klavye
  // kullananın ekranını kaplar. Nasıl: genişlik okla ve fareyle değiştirilir, çift tıklamayla eski
  // boya döner; panel kapatılıp kısayolla açılır.
  // What: a panel is resized and closed. Why: a panel whose edge can only be pulled by mouse would
  // fill the screen of a keyboard user. How: the width is changed by arrow and by mouse and goes
  // back with a double click; the panel is closed and opened with a shortcut.
  test("panel kenarından ve klavyeyle boyutlanır, çok daralınca kapanır", async ({ page }) => {
    await at(page, "frame");
    await page.locator("#frame-1").click();
    const panel = page.getByRole("region", { name: "Ayrıntılar" });
    const edge = panel.getByRole("separator");
    await edge.focus();
    await page.keyboard.press("ArrowLeft");
    await expect(edge).toHaveAttribute("aria-valuenow", "316");
    const { x, y, width } = await edge.boundingBox();
    await page.mouse.move(x + width / 2, y + 40);
    await page.mouse.down();
    await page.mouse.move(x - 50, y + 40, { steps: 4 });
    await page.mouse.up();
    expect(Number(await edge.getAttribute("aria-valuenow"))).toBeGreaterThan(340);
    await edge.dblclick();
    await expect(edge).toHaveAttribute("aria-valuenow", "300");
    await page.keyboard.press("Enter");
    await expect(panel).toBeHidden();
    await page.keyboard.press("ControlOrMeta+Alt+b");
    await expect(panel).toBeVisible();
  });

  // Neyi: sekmelerin oklarla değişmesi ve hakkında bölümü. Niçin: kullanılan yazılımların lisans
  // yazısı gösterilmek zorundadır. Nasıl: Arapçada sol okla son sekmeye geçilir, sürüm okunur ve
  // bir lisans açılır.
  // What: tabs change with the arrows, and the about part. Why: the license texts of the software
  // in use have to be shown. How: in Arabic the left arrow opens the last tab, the version is read
  // and a license is opened.
  test("sekme oklarla değişir, hakkında bölümü sürümü ve lisansı gösterir", async ({ page }) => {
    await at(page, "settings", "lang=ar");
    await page.getByRole("tab", { name: "عام" }).focus();
    await page.keyboard.press("ArrowLeft");
    await expect(page.getByRole("tab", { name: "حول" })).toBeFocused();
    const panel = page.getByRole("tabpanel");
    await expect(panel).toContainText("0.2.0");
    await panel.getByText("Turevia, MIT").click();
    await expect(panel.locator("pre")).toBeVisible();
  });
});

test.describe("yavaş bağlantı", () => {
  const speed = (page, name) => page.getByRole("radio", { name }).check();

  // Neyi: verinin beklenmesi ve hatanın gösterilmesi. Niçin: yenileme başarısız olunca eldeki
  // satırlar silinirse kullanıcı boş ekranla kalır. Nasıl: ilk yükleme beklenir, bağlantı kesilip
  // yenilenir, sonra yeniden denenir.
  // What: waiting for data and showing an error. Why: if the rows at hand were cleared when a
  // refresh fails, the user would be left with an empty screen. How: the first load is waited for,
  // the connection is cut and refreshed, then it is tried again.
  test("ilk açılışta taslak, sonra eski satırlar görünür; hata yeniden denenir", async ({ page }) => {
    await at(page, "loads");
    const rows = page.locator("tbody tr:not(.tv-table-empty)");
    await expect(page.locator(".tv-table-empty .tv-skeleton")).toBeVisible();
    await expect(rows).toHaveCount(10, { timeout: 8000 });
    await speed(page, "Kopuk");
    await page.locator("main").getByRole("button", { name: "Yenile" }).click();
    await expect(page.getByRole("alert")).toContainText("Sunucudan yanıt alınamadı");
    await expect(rows).toHaveCount(10);
    await speed(page, "Hızlı");
    await page.getByRole("button", { name: "Yeniden dene" }).click();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });

  // Neyi: sayfa bölümlerinin ayrı ayrı gelmesi. Niçin: yavaş bir bölüm bütün sayfayı
  // bekletmemelidir. Nasıl: ilk bölüm gelmişken ötekinin hâlâ beklediğine, sonra onun da geldiğine
  // bakılır.
  // What: the parts of a page come separately. Why: one slow part must not hold the whole page.
  // How: the first part must be there while the other still waits, and then the other must come
  // too.
  test("sayfanın gelen bölümü ötekini beklemez", async ({ page }) => {
    await at(page, "loads");
    await page.locator("#loads-1").click();
    await expect(page.getByText("Müşteri bilgileri getiriliyor")).toBeVisible();
    await expect(page.locator(".tv-details")).toBeVisible({ timeout: 8000 });
    await expect(page.getByText("Son işlemler getiriliyor")).toBeVisible();
    await expect(page.getByText("siparişi onayladı")).toBeVisible({ timeout: 8000 });
  });

  // Neyi: uzun süren işin yarıda kalıp sürmesi. Niçin: baştan başlayan iş kullanıcıyı iki kez
  // bekletir. Nasıl: rapor kopan bağlantıyla başlatılır, yazılan sayı okunur ve yeniden denenir;
  // süresi bilinmeyen bağlanma da izlenir.
  // What: long work stops halfway and goes on. Why: work that starts over makes the user wait
  // twice. How: a report is started on a connection that breaks, the written count is read and it
  // is tried again; connecting, whose length is unknown, is watched too.
  test("bağlantı kopunca rapor yarıda durur, denenince kaldığı yerden sürer", async ({ page }) => {
    await at(page, "loads");
    await speed(page, "Kopuk");
    await page.locator("#loads-2").click();
    const report = page.locator("#report");
    await report.getByRole("button", { name: "Raporu hazırla" }).click();
    await expect(report).toContainText("120 müşteriden 60 yazıldı", { timeout: 9000 });
    await expect(report.getByRole("progressbar")).toHaveAttribute("aria-valuenow", "50");
    await report.getByRole("button", { name: "Yeniden dene" }).click();
    await expect(page.locator(".tv-notices")).toContainText("Rapor hazır", { timeout: 9000 });

    await page.locator("#connection").getByRole("button", { name: "Bağlan", exact: true }).click();
    const line = page.getByRole("progressbar", { name: "Sunucuya bağlanılıyor" });
    await expect(line).not.toHaveAttribute("aria-valuenow");
    await expect(page.locator(".tv-notices")).toContainText("Sunucuya bağlanıldı", { timeout: 8000 });
    await expect(line).toHaveCount(0);
  });
});

// Neyi: görünüm ile temanın birbirini değiştirmemesi. Niçin: ikisi tek menüdedir; tema seçen
// kullanıcının açık görünümü koyuya dönmemelidir. Nasıl: önce tema, sonra görünüm seçilir ve her
// seferinde ikisi de okunur.
// What: the look and the theme do not change each other. Why: both are in one menu, and choosing a
// theme must not turn a light look dark. How: a theme and then a look are chosen, and both are read
// each time.
test("görünüm ve tema aynı menüden, birbirinden bağımsız seçilir", async ({ page }) => {
  await at(page, "overview", "lang=tr&theme=turevia&look=light");
  const button = page.getByRole("button", { name: "Tema", exact: true });
  const rows = page.getByRole("menuitemradio");
  await button.press("Enter");
  await expect(rows).toHaveText(["Sistem", "Açık", "Koyu", "Turevia", "Bahar", "Yaz", "Güz", "Kış"]);
  await expect(page.locator("[role=menuitemradio][aria-checked=true]")).toHaveText(["Açık", "Turevia"]);
  await rows.filter({ hasText: "Bahar" }).press("Enter");
  await expect(root(page)).toHaveAttribute("data-theme", "spring");
  await expect(root(page)).toHaveAttribute("data-look", "light");
  await expect(button).toBeFocused();
  await button.press("Enter");
  await rows.filter({ hasText: "Koyu" }).press("Enter");
  await expect(root(page)).toHaveAttribute("data-theme", "spring");
  await expect(root(page)).toHaveAttribute("data-look", "dark");
});

// Neyi: menüde odağın gecikmeden taşınması. Niçin: bilgisayar yavaşken odak geç taşınırsa ok tuşunun
// ardından basılan Enter önceki satırı seçer. Nasıl: tarayıcıya çizim yapma fırsatı verilmeden ok
// tuşuna basılıp odak okunur; sonra menü yeni açılmışken seçilen satırın odağı koruduğuna bakılır.
// What: the focus moves in the menu without delay. Why: if it moves late on a slow computer, Enter
// pressed after an arrow key chooses the previous row. How: an arrow key is pressed and the focus is
// read before the browser can draw; then a row chosen in a menu that has just opened keeps the focus.
test("menüde odak gecikmeden taşınır ve seçilen satırda kalır", async ({ page }) => {
  await at(page, "overview", "lang=tr&look=light");
  const button = page.getByRole("button", { name: "Tema", exact: true });
  const rows = page.getByRole("menuitemradio");
  await button.press("Enter");
  await expect(rows.first()).toBeFocused();
  const next = await rows.first().evaluate((row) => {
    row.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true, cancelable: true }));
    return document.activeElement.textContent;
  });
  expect(next).toBe("Açık");
  await page.keyboard.press("Escape");
  await expect(rows).toHaveCount(0);
  const kept = await button.evaluate(async (button) => {
    const frame = () => new Promise((done) => requestAnimationFrame(done));
    const opened = new Promise((done) => {
      new MutationObserver((_, watch) => {
        const row = document.querySelectorAll("[role=menuitemradio]")[2];
        if (!row?.checkVisibility()) return;
        watch.disconnect();
        row.focus();
        done();
      }).observe(document.body, { childList: true, subtree: true, attributes: true });
    });
    button.click();
    await opened;
    await frame();
    await frame();
    return document.activeElement.textContent;
  });
  expect(kept).toBe("Koyu");
});

test.describe("dar ekranda çerçeve", () => {
  test.use({ viewport: { width: 390, height: 760 } });

  // Neyi: dar ekranda menünün sayfanın üstünde açılması. Niçin: seçince kapanmayan menü gidilen
  // sayfayı örter. Nasıl: menü klavyeyle açılıp Esc ile kapatılır, sonra bir sayfa seçilir.
  // What: on a narrow screen the menu opens over the page. Why: a menu that did not close after a
  // choice would cover the page that was opened. How: the menu is opened by keyboard and closed
  // with Escape, then a page is chosen.
  test("menü sayfanın üstünde açılır, seçince ve Esc ile kapanır", async ({ page }) => {
    await at(page, "overview");
    const button = page.getByRole("button", { name: "Menü", exact: true });
    const menu = page.getByRole("navigation", { name: "Menü" });
    await expect(menu).toBeHidden();
    await button.press("Enter");
    await expect(menu.getByRole("searchbox")).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(menu).toBeHidden();
    await expect(button).toBeFocused();
    await button.press("Enter");
    await menu.getByRole("link", { name: "Ayarlar" }).click();
    await expect(page.locator("h1")).toHaveText("Ayarlar");
    await expect(menu).toBeHidden();
  });
});

test.describe("hazır ekranlar", () => {
  // Neyi: girişin üç hâli. Niçin: hata hangisinin yanlış olduğunu söylerse başkası kayıtlı
  // adresleri öğrenebilir. Nasıl: boş, yanlış parolalı ve doğru bilgilerle girilir; odak, cümle ve
  // açılan sayfa okunur.
  // What: the three states of signing in. Why: if the error told which one is wrong, somebody could
  // learn the registered addresses. How: signing in is tried empty, with a wrong password and with
  // the right one; the focus, the sentence and the opened page are read.
  test("giriş eksikken söyler, yanlışken açıklar, doğruyken uygulamayı açar", async ({ page }) => {
    await at(page, "sign-in");
    const enter = page.getByRole("button", { name: "Giriş yap" });
    await enter.press("Enter");
    await expect(page.getByLabel("E-posta")).toBeFocused();
    await expect(page.getByLabel("E-posta")).toHaveAttribute("aria-invalid", "true");
    await page.keyboard.type("ada@example.com");
    await page.getByLabel("Parola", { exact: true }).fill("yanlış");
    await enter.press("Enter");
    await expect(page.getByRole("alert")).toContainText("E-posta veya parola yanlış.");
    await page.getByLabel("Parola", { exact: true }).fill("doğru");
    await enter.press("Enter");
    await expect(page.locator("h1")).toHaveText("Özet panosu");
  });

  // Neyi: kayıt formunun kısa parolayı ve onaylanmayan koşulu geri çevirmesi. Niçin: koşullar kabul
  // edilmeden hesap açılmamalıdır. Nasıl: form her seferinde bir eksikle gönderilir, odağın o alana
  // gittiğine bakılır.
  // What: signing up refuses a short password and terms that are not accepted. Why: an account must
  // not be opened before the terms are accepted. How: the form is sent with one fault at a time and
  // the focus must go to that field.
  test("kayıt kısa parolayı ve kabul edilmeyen koşulu geri çevirir", async ({ page }) => {
    await at(page, "sign-up");
    await page.getByLabel("Ad soyad").fill("Ada Brook");
    await page.getByLabel("E-posta").fill("ada@example.com");
    await page.getByLabel("Parola", { exact: true }).fill("kısa");
    const send = page.getByRole("button", { name: "Kayıt ol" });
    await send.press("Enter");
    await expect(page.getByLabel("Parola", { exact: true })).toBeFocused();
    await page.keyboard.press("ControlOrMeta+a");
    await page.keyboard.type("uzun bir parola");
    await send.press("Enter");
    const terms = page.getByRole("checkbox");
    await expect(terms).toBeFocused();
    await page.keyboard.press("Space");
    await send.press("Enter");
    await expect(page.locator("h1")).toHaveText("Özet panosu");
  });

  // Neyi: parola yenilemenin adresin kayıtlı olup olmadığını söylememesi. Niçin: söylerse isteyen
  // herkes bir adresin üye olduğunu öğrenir. Nasıl: bir adres gönderilir ve yazılan cümle okunur.
  // What: the password reset does not tell whether an address is registered. Why: otherwise anybody
  // could learn that an address is a member. How: an address is sent and the written sentence is
  // read.
  test("parola yenileme adresin kayıtlı olduğunu söylemez", async ({ page }) => {
    await at(page, "reset");
    await page.getByLabel("E-posta").fill("ada@example.com");
    await page.getByRole("button", { name: "Bağlantı gönder" }).press("Enter");
    await expect(page.getByText("Bu adres kayıtlıysa bağlantı gönderildi.")).toBeVisible();
  });

  // Neyi: açılış ekranının hatadan sonra sürmesi. Niçin: yeniden deneme yoksa kullanıcı uygulamayı
  // kapatıp açmak zorunda kalır. Nasıl: ilk bağlantı başarısız olur, yeniden denenir ve ana sayfa
  // beklenir.
  // What: the splash screen goes on after an error. Why: without trying again the user would have
  // to close and open the application. How: the first connection fails, it is tried again and the
  // main page is waited for.
  test("açılış ekranı ilerler, olmazsa yeniden dener ve uygulamayı açar", async ({ page }) => {
    await at(page, "splash");
    await expect(page.getByRole("alert")).toHaveText("Bağlantı kurulamadı.");
    await page.getByRole("button", { name: "Yeniden dene" }).press("Enter");
    await expect(page.locator("h1")).toHaveText("Özet panosu");
  });

  // Neyi: tanıtım videosunun durdurulabilmesi ve az hareket isteyene hiç inmemesi. Niçin: hareket
  // rahatsız edebilir, büyük dosya da boşuna inmemelidir. Nasıl: istekler sayılır, video ilerliyor
  // mu bakılır ve düğmesiyle kapatılır.
  // What: the film of the welcome page can be stopped and is never downloaded for those who want
  // less motion. Why: motion can disturb, and a large file must not come for nothing. How: requests
  // are counted, the film must move on and its switch turns it off.
  test("tanıtımın videosu döner, düğmesiyle durur ve az hareket isteyene inmez", async ({ page }) => {
    const asked = [];
    page.on("request", (one) => one.url().endsWith(".mp4") && asked.push(one.url()));
    await page.emulateMedia({ reducedMotion: "reduce" });
    await at(page, "welcome");
    await expect(page.locator(".tv-film img")).toBeVisible();
    await expect(page.getByRole("switch", { name: "Arka plan videosu" })).toHaveCount(0);
    expect(asked).toEqual([]);
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await at(page, "welcome");
    const video = page.locator(".tv-film video");
    const plays = await video.evaluate((one) => one.canPlayType("video/mp4") !== "");
    if (plays) await expect.poll(() => video.evaluate((one) => one.currentTime)).toBeGreaterThan(0);
    await page.getByRole("switch", { name: "Arka plan videosu" }).uncheck();
    await expect(video).toHaveCount(0);
  });

  // Neyi: tanıtımın üst bölümünün açık görünümde de koyu kalması. Niçin: yazılar koyu resmin
  // üstündedir; zemin açılırsa okunmaz. Nasıl: sayfa açık görünümle açılır, bölümün rengi okunur ve
  // kayda gidilir.
  // What: the top of the welcome page stays dark in the light look too. Why: the texts stand on a
  // dark picture and could not be read on a light ground. How: the page is opened in the light
  // look, the color of the part is read and signing up is opened.
  test("tanıtım sayfası her görünümde koyudur ve kayda götürür", async ({ page }) => {
    await at(page, "welcome", "lang=tr&look=light");
    const ground = page.locator(".tv-welcome-first");
    await expect(ground).toHaveCSS("color-scheme", "dark");
    await page.getByRole("link", { name: "Ücretsiz deneyin" }).click();
    await expect(page.locator("h1")).toHaveText("Kayıt ol");
  });
});
