// Örnek uygulamayı gerçek tarayıcılarda baştan sona sınar.
// Tests the example app from end to end in real browsers.

import { expect, focused, language, open, pressed, reload, root, tab, test } from "./page.js";

// Örnek uygulamanın bütün sayfaları.
// All pages of the example app.
const PAGES = [
  "overview", "parts", "form", "data", "frame", "loads", "work", "chat", "mail", "notes", "flows", "new-flow", "profile", "help", "write-us", "clients", "leads", "deals", "quote", "meetings", "campaigns", "settings", "welcome", "sign-in", "sign-up", "reset", "splash",
];

const box = (page, name) => page.locator(`#job-${name}`);
const note = (page, name) => page.locator(`#job-${name}-note`);

// Formdaki kutuya odaklanır ve harfleri tek tek yazar.
// Focuses the box in the form and types the letters one by one.
const type = async (page, name, text) => {
  await box(page, name).focus();
  await page.keyboard.type(text);
};
const next = (page) => page.getByRole("button", { name: "İleri", exact: true }).click();
const save = (page) => page.locator("#form").getByRole("button", { name: "Kaydet" }).click();
const fillPerson = async (page) => {
  await type(page, "name", "Ada Brook");
  await type(page, "email", "ada@example.com");
  await type(page, "password", "gizli söz");
  await type(page, "again", "gizli söz");
  await type(page, "city", "izm");
  await page.keyboard.press("Enter");
  await next(page);
  await expect(box(page, "days")).toBeVisible();
};

test.describe("form", () => {
  // Neyi: hatanın kutudan çıkınca görünmesi ve gönderince ilk hatalıya gidilmesi. Niçin: uzun
  // formda kullanıcı eksiği kendisi aramamalıdır; ekran okuyucu da nedeni okumalıdır. Nasıl: yarım
  // e-posta yazılır, düzeltilir, sonra boş alanla ilerlenir.
  // What: an error shows on leaving the box, and submitting goes to the first wrong one. Why: in a
  // long form the user must not search for what is missing, and a screen reader must read the
  // reason. How: half an email address is written and corrected, then the step is left with an
  // empty field.
  test("hata alandan çıkınca görünür, düzelince kalkar, gönderme ilk hatalıya gider", async ({ page }) => {
    await open(page, "/hydrate/?page=form&lang=tr");
    await type(page, "email", "ada@");
    await expect(note(page, "email")).toHaveText("");
    await page.keyboard.press("Tab");
    await expect(note(page, "email")).toContainText(/ornek|example/);
    const email = page.getByRole("textbox", { name: "E-posta" });
    await expect(email).toHaveAttribute("aria-invalid", "true");
    await expect(email).toHaveAttribute("aria-required", "true");
    await expect(email).toHaveAccessibleDescription(/ornek|example/);
    await type(page, "email", "example.com");
    await expect(note(page, "email")).toHaveText("");
    await next(page);
    await expect(box(page, "name")).toBeFocused();
    await expect(box(page, "days")).toBeHidden();
  });

  // Neyi: yarım kalan formun sonraki açılışta sorulması, sürdürülmesi ve kaydedilince silinmesi.
  // Niçin: kullanıcı yazdığını kaybetmemeli, parolası da tarayıcıda kalmamalıdır. Nasıl: form yarım
  // bırakılıp sayfa yenilenir, sürdürülüp kaydedilir ve tarayıcının kaydına bakılır.
  // What: an unfinished form is asked about at the next start, continued, and deleted once saved.
  // Why: the user must not lose what they typed, and their password must not stay in the browser.
  // How: the form is left half done and the page is reloaded; it is continued and saved, and the
  // record in the browser is looked at.
  test("yarım kalan form sonraki açılışta sorulur, kaydedilince silinir", async ({ page }) => {
    const record = () => page.evaluate(() => localStorage.getItem("turevia-draft-gallery-job"));
    await open(page, "/hydrate/?page=form&lang=tr");
    await fillPerson(page);
    const kept = await record();
    expect(kept).toContain("ada@example.com");
    expect(kept).not.toContain("gizli");
    await reload(page);
    await expect(box(page, "name")).toHaveValue("");
    await page.getByRole("button", { name: "Sürdür" }).click();
    await expect(page.getByRole("button", { name: "Sürdür" })).toBeHidden();
    await expect(box(page, "days")).toBeVisible();
    await reload(page);
    await page.getByRole("button", { name: "Boş başla" }).click();
    await expect(box(page, "name")).toHaveValue("");
    expect(await record()).toBeNull();
  });

  // Neyi: seçilen dil ve temanın sonraki açılışta gelmesi. Niçin: kullanıcı her girişte yeniden
  // seçmemelidir. Nasıl: ikisi menüden seçilir ve sayfa, adreste seçim olmadan yeniden açılır.
  // What: the chosen language and theme come at the next start. Why: the user must not choose again
  // at every visit. How: both are chosen from the menus and the page is opened again without a
  // choice in the address.
  test("seçilen dil ve tema sonraki açılışta gelir", async ({ page }) => {
    await open(page, "/csr/?page=overview&lang=tr&theme=plain");
    await page.getByRole("button", { name: "Tema", exact: true }).press("Enter");
    await page.getByRole("menuitemradio", { name: "Bahar" }).press("Enter");
    await language(page, "Dil: Türkçe", "العربية");
    await expect(root(page)).toHaveAttribute("dir", "rtl");
    await open(page, "/csr/?page=overview");
    await expect(root(page)).toHaveAttribute("data-theme", "spring");
    await expect(root(page)).toHaveAttribute("lang", "ar");
  });

  // Neyi: yazarken yazımın düzeltilmesi ve imlecin yerinde kalması. Niçin: ortadaki rakamı düzelten
  // kullanıcının imleci sona atlarsa numara bozulur. Nasıl: telefonun ortasından bir rakam
  // değiştirilir, sonra dil değiştirilip tarihe bakılır.
  // What: text is corrected while typing and the caret stays in place. Why: if the caret jumped to
  // the end while a middle digit is corrected, the number would be spoiled. How: a digit in the
  // middle of a phone number is changed, then the language is changed and the date is read.
  test("yazarken düzeltilir, imleç yerinde kalır, dil değişince yazım çevrilir", async ({ page }) => {
    await open(page, "/hydrate/?page=form&lang=tr");
    await type(page, "phone", "03125000000");
    await page.keyboard.press("Tab");
    await expect(box(page, "phone")).toHaveValue("+90 312 500 00 00");
    await box(page, "phone").focus();
    await box(page, "phone").evaluate((one) => one.setSelectionRange(7, 7));
    await page.keyboard.press("Backspace");
    await page.keyboard.type("4");
    await expect(box(page, "phone")).toHaveValue("+90 314 500 00 00");
    expect(await box(page, "phone").evaluate((one) => one.selectionStart)).toBe(7);
    await type(page, "birthday", "25121990");
    await expect(box(page, "birthday")).toHaveValue("25.12.1990");
    await language(page, "Dil: Türkçe", "English");
    await expect(box(page, "birthday")).toHaveValue("12/25/1990");
  });

  // Neyi: IBAN'ın ve doğrulama kodunun yazarken kümelere ayrılması. Niçin: bitişik duran uzun numara
  // okunamaz ve yanlış hesaba para gider. Nasıl: kod ve küçük harfli IBAN tuş tuş yazılır, fazladan
  // bir rakam basılır, sonra IBAN'ın son rakamı bozulur.
  // What: the IBAN and the verification code are grouped while typing. Why: a long number without
  // spaces cannot be read, and money goes to the wrong account. How: the code and an IBAN in small
  // letters are typed key by key, one digit too many is pressed, then the last digit is spoiled.
  test("IBAN ve doğrulama kodu yazarken kümelenir, yanlış IBAN bildirilir", async ({ page }) => {
    await open(page, "/hydrate/?page=form&lang=tr");
    await expect(box(page, "code")).toHaveAttribute("autocomplete", "one-time-code");
    await type(page, "code", "0818047");
    await expect(box(page, "code")).toHaveValue("081 804");
    await fillPerson(page);
    await type(page, "iban", "tr3300061005197864578413265");
    await expect(box(page, "iban")).toHaveValue("TR33 0006 1005 1978 6457 8413 26");
    expect(await box(page, "iban").evaluate((one) => one.scrollWidth <= one.clientWidth)).toBe(true);
    await page.keyboard.press("Backspace");
    await page.keyboard.type("7");
    await page.keyboard.press("Tab");
    await expect(note(page, "iban")).toContainText("IBAN");
  });

  // Neyi: takvimin klavyeyle kullanılması. Niçin: kapanınca odak kutuya dönmezse klavye kullanan
  // formdaki yerini kaybeder. Nasıl: gün ve ay ileri gidilir, gün seçilir; sonra takvim Esc ile
  // kapatılır.
  // What: the calendar is used by keyboard. Why: if the focus did not return to the box, a keyboard
  // user would lose the place in the form. How: a day and a month are walked forward and a day is
  // chosen; then the calendar is closed with Escape.
  test("takvim klavyeyle gezilir, gün kutuya yazılır ve odak kutuya döner", async ({ page }) => {
    await open(page, "/hydrate/?page=form&lang=tr");
    await type(page, "birthday", "25121990");
    const opener = box(page, "birthday").locator("xpath=..").getByRole("button", { name: "Tarih seç" });
    await opener.press("Enter");
    await expect(focused(page)).toHaveAccessibleName("25 Aralık 1990, Salı");
    await page.keyboard.press("ArrowRight");
    await expect(focused(page)).toHaveAccessibleName("26 Aralık 1990, Çarşamba");
    await page.keyboard.press("PageDown");
    await expect(focused(page)).toHaveAccessibleName("26 Ocak 1991, Cumartesi");
    await page.keyboard.press("Enter");
    await expect(box(page, "birthday")).toBeFocused();
    await expect(box(page, "birthday")).toHaveValue("26.01.1991");
    await opener.press("Enter");
    await expect(page.locator(".tv-calendar")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.locator(".tv-calendar")).toHaveCount(0);
    await expect(opener).toBeFocused();
  });

  // Neyi: yazdıkça daralan liste. Niçin: Türkçede “IS” hem Isparta'yı hem İstanbul'u bulmalıdır;
  // vazgeçilen arama da eski seçimi silmemelidir. Nasıl: aranır, okla seçilir, sonra sonuçsuz arama
  // Esc ile bırakılır.
  // What: a list that narrows while typing. Why: “IS” must find cities that start with either kind
  // of capital I, and a search that is given up must not clear the old choice. How: a search is
  // made and a row is chosen by arrow, then a search without results is left with Escape.
  test("aranan liste daralır, seçer ve kapanır", async ({ page }) => {
    await open(page, "/hydrate/?page=form&lang=tr");
    const city = box(page, "city");
    await type(page, "city", "IS");
    const rows = page.locator("#job-city-search-list .tv-row");
    await expect(rows).toHaveText(["Isparta", "İstanbul"]);
    await page.keyboard.press("ArrowDown");
    await expect(city).toHaveAttribute("aria-expanded", "true");
    await expect(city).toHaveAttribute("aria-activedescendant", await rows.nth(1).getAttribute("id"));
    await page.keyboard.press("Enter");
    await expect(city).toHaveValue("İstanbul");
    await expect(city).toHaveAttribute("aria-expanded", "false");
    await type(page, "city", "x");
    await expect(page.locator(".tv-none:visible")).toHaveText("Sonuç yok");
    await page.keyboard.press("Escape");
    await expect(city).toHaveValue("İstanbul");
  });

  // Neyi: etiketin dolu kutuda yukarı çıkması ve hatanın alttaki alanı kaydırmaması. Niçin: alan
  // kayarsa kullanıcı basmak üzere olduğu yeri ıskalar. Nasıl: hata çıkmadan önce ve sonra yerler
  // ölçülür.
  // What: the label moves up in a filled box and an error does not move the field below. Why: if a
  // field moved, the user would miss the place about to be pressed. How: places are measured before
  // and after an error appears.
  test("etiket kutu boşken içindedir, dolunca yukarı çıkar; hata satırı alttakini kaydırmaz", async ({ page }) => {
    await open(page, "/hydrate/?page=form&lang=tr");
    const label = page.locator("#job-email-label");
    // Kutuya göre ölçülür; odak sayfayı kaydırabilir.
    // Measured from the box; the focus may scroll the page.
    const place = (one) => one.evaluate((one) =>
      one.getBoundingClientRect().y - document.querySelector("#job-email").getBoundingClientRect().y);
    const middle = await place(label);
    const below = await place(box(page, "password"));
    await expect(page.locator("#job-phone-label")).toHaveText("Telefon (isteğe bağlı)");
    await expect(label).toHaveText("E-posta");
    await type(page, "email", "ada@");
    await page.keyboard.press("Tab");
    await expect(note(page, "email")).not.toHaveText("");
    await expect.poll(async () => middle - (await place(label))).toBeGreaterThan(8);
    expect(await place(box(page, "password"))).toBeCloseTo(below, 0);
  });

  // Neyi: takvim ile saat listesinin birlikte açılması. Niçin: pencereden taşan liste seçilemez;
  // gün değişince de yazılmış saat kaybolmamalıdır. Nasıl: açılan yer ölçülür, gün ve saat seçilir,
  // sonra temizlenir.
  // What: the calendar and the list of times open together. Why: a list that leaves the window
  // cannot be used, and a time already written must stay when the day changes. How: the opened part
  // is measured, a day and a time are chosen, then both are cleared.
  test("saat listesi ve takvim birlikte açılır, sayfanın dışına taşmaz", async ({ page }) => {
    await open(page, "/hydrate/?page=form&lang=tr");
    await fillPerson(page);
    const moment = box(page, "meeting");
    await type(page, "meeting", "251220260930");
    await expect(moment).toHaveValue("25.12.2026 09:30");
    const field = moment.locator("xpath=..");
    await field.getByRole("button", { name: "Tarih seç" }).click();
    const popup = field.locator(".tv-popup");
    const { x, y, width, height } = await popup.boundingBox();
    const screen = page.viewportSize();
    expect(x >= 0 && y >= 0 && x + width <= screen.width && y + height <= screen.height).toBe(true);
    const list = popup.getByRole("listbox", { name: "Saat seç" });
    await expect(list.getByRole("option", { selected: true })).toHaveText("09:30");
    await popup.getByRole("button", { name: "26 Aralık 2026, Cumartesi" }).click();
    await expect(moment).toHaveValue("26.12.2026 09:30");
    await list.getByRole("option", { selected: true }).focus();
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    await expect(moment).toHaveValue("26.12.2026 09:45");
    await expect(moment).toBeFocused();
    await expect(popup).toBeHidden();
    await field.getByRole("button", { name: "Tarih seç" }).click();
    await popup.getByRole("button", { name: "Temizle" }).click();
    await expect(moment).toHaveValue("");
  });

  // Neyi: seçilenlerin iki liste arasında taşınması. Niçin: aynı işi klavye, çift tıklama ve
  // sürükleme ayrı kodlarla yapar; biri bozulunca ötekiler çalışmayı sürdürür. Nasıl: her yolla bir
  // takım taşınır, sıra değiştirilir ve aranır.
  // What: items are moved between two lists. Why: the keyboard, a double click and dragging do the
  // same work in separate code, and one can break while the others go on. How: a team is moved in
  // each way, the order is changed and a search is made.
  test("iki liste arasında klavye, çift tıklama ve sürüklemeyle taşınır, sırası değişir", async ({ page }) => {
    await open(page, "/hydrate/?page=form&lang=tr");
    await fillPerson(page);
    const teams = page.locator("#job-teams");
    const [from, to] = [0, 1].map((at) => teams.getByRole("listbox").nth(at));
    await from.getByRole("option").first().focus();
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Space");
    await expect(focused(page)).toHaveAttribute("aria-selected", "true");
    await teams.getByRole("button", { name: "Ekle" }).click();
    await expect(to.getByRole("option")).toHaveText(["Destek"]);
    await from.getByRole("option", { name: "Satış" }).dblclick();
    await expect(to.getByRole("option")).toHaveText(["Destek", "Satış"]);
    await from.getByRole("option", { name: "Yazılım" }).dragTo(to.getByRole("option", { name: "Satış" }));
    await expect(to.getByRole("option")).toHaveText(["Destek", "Yazılım", "Satış"]);
    await to.getByRole("option", { name: "Satış" }).click();
    await teams.getByRole("button", { name: "Yukarı taşı" }).click();
    await expect(to.getByRole("option")).toHaveText(["Destek", "Satış", "Yazılım"]);
    await teams.getByRole("textbox", { name: "Seçilenler: Ara" }).or(teams.getByRole("searchbox", { name: "Seçilenler: Ara" })).fill("yaz");
    await expect(to.getByRole("option")).toHaveText(["Yazılım"]);
  });

  // Neyi: birkaç seçim yapılan liste. Niçin: her seçimde kapanan liste yeniden açtırır;
  // temizleyince kaybolan odak da kullanıcıyı başa atar. Nasıl: hepsi seçilir, liste kapatılır ve
  // seçilenler temizlenir.
  // What: a list that takes several choices. Why: a list that closed at every choice would have to
  // be opened again, and a focus lost on clearing would send the user back to the top. How: all are
  // chosen, the list is closed and the choices are cleared.
  test("birkaç seçimde liste açık kalır, seçilenler kutunun altında durur ve temizlenir", async ({ page }) => {
    await open(page, "/hydrate/?page=form&lang=tr");
    await fillPerson(page);
    const languages = page.locator(".tv-field", { has: box(page, "languages") });
    await box(page, "languages").click();
    await languages.getByRole("button", { name: "Tümünü seç" }).click();
    await expect(languages.locator(".tv-tag")).toHaveCount(3);
    await expect(box(page, "languages")).toHaveAttribute("aria-expanded", "true");
    await page.keyboard.press("Escape");
    await languages.getByRole("button", { name: "Temizle" }).click();
    await expect(languages.locator(".tv-tag")).toHaveCount(0);
    await expect(box(page, "languages")).toBeFocused();
  });

  // Neyi: formun baştan sona doldurulması. Niçin: parçalar tek tek çalışırken adımlar arasında
  // değer kaybolabilir; parola da özete yazılmamalıdır. Nasıl: üç adım doldurulur, gönderilir ve
  // özetin satırları okunur.
  // What: the form is filled from start to end. Why: parts may work alone while a value is lost
  // between steps, and the password must not be written in the summary. How: three steps are filled
  // and sent and the rows of the summary are read.
  test("üç adım gezilir, gönderilir, özet görünür", async ({ page }) => {
    await open(page, "/hydrate/?page=form&lang=tr");
    await fillPerson(page);
    await page.getByRole("checkbox", { name: "Pazartesi" }).check();
    await next(page);
    await expect(note(page, "days")).toContainText("2");
    await page.getByRole("checkbox", { name: "Cuma", exact: true }).check();
    await type(page, "wage", "1234,5");
    await type(page, "languages", "eng");
    await page.keyboard.press("Enter");
    await page.locator("#job-teams").getByRole("option", { name: "Destek" }).click();
    await page.locator("#job-teams").getByRole("button", { name: "Ekle" }).click();
    await next(page);
    await expect(box(page, "terms")).toBeVisible();
    await save(page);
    await expect(box(page, "terms")).toBeFocused();
    await page.keyboard.press("Space");
    await save(page);
    await expect(page.locator("#sent")).toHaveText("Form gönderildi.");
    const rows = Object.fromEntries(
      await page.locator(".tv-details > div").evaluateAll((all) =>
        all.map((one) => [...one.children].map((part) => part.textContent))),
    );
    expect(rows).toMatchObject({
      Şehir: "İzmir",
      "Ücret beklentisi": "₺1.234,50",
      "Çalışma günleri": "Pazartesi, Cuma",
      Ekipler: "Destek",
      "Bildiğiniz diller": "English",
      Not: "Boş",
    });
    expect(JSON.stringify(rows)).not.toContain("gizli");
  });

  // Neyi: dosya alanı. Niçin: alınmayan dosyanın nedeni yazmazsa kullanıcı yüklendiğini sanır.
  // Nasıl: uygun ve uygun olmayan dosya birlikte seçilir, yarıda kalan yeniden denenir, kaldırılır
  // ve bir dosya sürüklenip bırakılır.
  // What: the file field. Why: if the reason of a refused file were not written, the user would
  // think it was uploaded. How: a right and a wrong file are chosen together, a failed one is tried
  // again and removed, and a file is dropped.
  test("dosya seçilir, uygun olmayan açıklanır, yeniden denenir, kaldırılır", async ({ page }) => {
    await open(page, "/hydrate/?page=form&lang=tr");
    await fillPerson(page);
    await next(page);
    const file = (name) => ({ name, mimeType: "application/octet-stream", buffer: Buffer.alloc(2048) });
    await box(page, "papers").setInputFiles([file("a.pdf"), file("b.exe")]);
    const rows = page.locator(".tv-file");
    await expect(rows).toHaveCount(1);
    await expect(note(page, "papers")).toContainText("kabul edilmiyor");
    await page.getByRole("button", { name: "Yeniden dene: a.pdf" }).click();
    await expect(rows).toContainText("Yüklendi");
    await page.getByRole("button", { name: "Kaldır: a.pdf" }).click();
    await expect(rows).toHaveCount(0);
    await expect(box(page, "papers")).toBeFocused();

    const dropped = await page.evaluateHandle(() => {
      const data = new DataTransfer();
      data.items.add(new File(["x"], "c.pdf"));
      return data;
    });
    await page.locator(".tv-files").dispatchEvent("drop", { dataTransfer: dropped });
    await expect(rows).toContainText("c.pdf");
  });
});

test.describe("geri bildirim", () => {
  const feedback = (page) => page.locator("#feedback");
  const press = (page, name) => feedback(page).getByRole("button", { name, exact: true }).click();
  const show = async (page) => {
    await open(page, "/hydrate/?page=parts&lang=tr");
    await page.locator("#parts-1").click();
  };
  const shown = (page) => page.locator(".tv-notice");

  // Neyi: silme onayı ve geri alma. Niçin: iş sürerken pencere kapanırsa kullanıcı sonucu göremez.
  // Nasıl: önce Esc ile vazgeçilir, sonra silinirken Esc'ye basılır ve bildirimden geri alınır.
  // What: the question before deleting, and undoing it. Why: if the window closed while the work
  // goes on, the user would not see the result. How: it is first given up with Escape, then Escape
  // is pressed while deleting, and the notice is used to undo.
  test("onay sorulur, iş sürerken kapanmaz, sonucu geri alınabilir", async ({ page }) => {
    await show(page);
    const window = page.getByRole("dialog", { name: "Ada Brook silinsin mi?" });
    await press(page, "Sil");
    await expect(window.getByRole("button", { name: "Vazgeç" })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(window).toBeHidden();
    await press(page, "Sil");
    await window.getByRole("button", { name: "Sil", exact: true }).click();
    await page.keyboard.press("Escape");
    await expect(window).toBeVisible();
    await expect(window).toBeHidden();
    await shown(page).getByRole("button", { name: "Geri al" }).click();
    await expect(shown(page)).toHaveText(/Başarılı: Ada Brook geri getirildi/);
  });

  // Neyi: pencerenin odağı alması ve geri vermesi. Niçin: odak arkada kalırsa klavye kullanan
  // görmediği düğmelere basar. Nasıl: pencere klavyeyle açılır ve kapatılır, iki uçta odağa
  // bakılır.
  // What: a window takes the focus and gives it back. Why: if the focus stayed behind, a keyboard
  // user would press buttons that are not seen. How: the window is opened and closed by keyboard
  // and the focus is looked at on both ends.
  test("pencere odağı ilk alana koyar, içinde tutar ve kapanınca geri verir", async ({ page }) => {
    await show(page);
    const opener = feedback(page).getByRole("button", { name: "Kişiyi düzenle" });
    await opener.press("Enter");
    await expect(page.locator("#edit-name")).toBeFocused();
    const window = page.getByRole("dialog", { name: "Kişiyi düzenle" });
    await expect(window.getByRole("textbox", { name: "Ad soyad" })).toHaveValue("Ada Brook");
    await window.getByRole("button", { name: "Kapat" }).press("Enter");
    await expect(window).toBeHidden();
    await expect(opener).toBeFocused();
  });

  // Neyi: bildirimlerin süresi. Niçin: okunurken kaybolan bildirim okunmamış sayılır; hata ise
  // kullanıcı kapatana kadar durmalıdır. Nasıl: fare bildirimin üstünde bekletilir, sonra çekilir
  // ve kalanlara bakılır.
  // What: how long notices stay. Why: a notice that goes away while being read is as good as
  // unread, and an error must stay until the user closes it. How: the mouse waits over a notice,
  // then leaves, and the remaining ones are looked at.
  test("bildirim süresi dolunca gider, üstündeyken bekler, hata kalır", async ({ page }) => {
    // Süre gerçekten beklenir: testin yapay saati, sayfanın kapatamayacağı kadar büyük süre
    // numaraları verir.
    // The time is really waited for: the artificial clock of the tests gives timer numbers too big
    // for the page to cancel.
    await show(page);
    await press(page, "Hata");
    await press(page, "Bilgi");
    await expect(shown(page)).toHaveCount(2);
    await shown(page).nth(1).hover();
    await page.waitForTimeout(6000);
    await expect(shown(page)).toHaveCount(2);
    await page.mouse.move(0, 0);
    await expect(shown(page)).toHaveCount(1, { timeout: 8000 });
    await expect(shown(page)).toContainText("Sunucuya ulaşılamadı");
    await shown(page).getByRole("button", { name: "Kapat" }).click();
    await expect(shown(page)).toHaveCount(0);
  });

  // Neyi: bildirimin yeri ve kapatma düğmesi. Niçin: düğmesi kaldırılan hata kapatılamazsa hep
  // ekranda kalır; üstteki bildirim çubuğun düğmelerini örtmemelidir. Nasıl: yer üste alınır, düğme
  // kaldırılır; bildirimin yerine ve hatanın düğmesine bakılır.
  // What: the place and the close button of a notice. Why: an error that lost its button would stay
  // on the screen forever, and a notice at the top must not cover the buttons of the bar. How: the
  // place is moved to the top and the button is taken away; the place of the notice and the button
  // of the error are looked at.
  test("bildirim üste alınır, kapatma düğmesi yalnız hatada kalır", async ({ page }) => {
    await show(page);
    await page.locator("#notice-style").getByRole("radio", { name: "Sol üst", exact: true }).check();
    await page.locator("#notice-style").getByLabel("Kapatma düğmesi").uncheck();
    await press(page, "Hata");
    const [bar, notice] = [await page.locator(".tv-top").boundingBox(), await shown(page).last().boundingBox()];
    expect(notice.y).toBeGreaterThanOrEqual(bar.y + bar.height);
    expect(notice.y).toBeLessThan(300);
    await expect(shown(page).filter({ hasText: "Kaydedildi" }).getByRole("button")).toHaveCount(0);
    await shown(page).filter({ hasText: "Sunucuya" }).getByRole("button", { name: "Kapat" }).click();
    await expect(shown(page).filter({ hasText: "Sunucuya" })).toHaveCount(0);
  });

  // Neyi: hata anlatımı ve beklenmeyen hata. Niçin: donan sayfa kullanıcıyı çaresiz bırakır; kod
  // olmadan da destek ekibi kaydı bulamaz. Nasıl: “Yeniden dene”ye basılır ve bildirime bakılır;
  // sonra sayfa bilerek durdurulur, ekrandaki kodun saklanan bildirimde olduğuna ve “Yeniden aç”
  // düğmesinin sayfayı geri getirdiğine bakılır.
  // What: how a fault is told, and an unexpected error. Why: a frozen page leaves the user helpless,
  // and without the code the support team cannot find the record. How: “Retry” is pressed and the
  // notice is looked at; then the page is stopped on purpose, the code on the screen must be in the
  // kept report, and the “Reopen” button must bring the page back.
  test("hata koduyla anlatılır, duran sayfa yeniden açılır", async ({ page }) => {
    await show(page);
    const fault = feedback(page).getByRole("alert").filter({ hasText: "Şu anda bağlanılamıyor" });
    await expect(fault).toContainText("Hata kodu: 7K3M9QX2V0AB");
    await fault.getByRole("button", { name: "Yeniden dene" }).click();
    await expect(shown(page)).toContainText("Kayıt bulunamadı.");
    await press(page, "Beklenmeyen hata dene");
    const crash = page.getByRole("alertdialog", { name: "Beklenmeyen bir hata oldu." });
    const line = await crash.getByText("Hata kodu:").textContent();
    const kept = await page.evaluate(() => JSON.stringify(localStorage));
    expect(kept).toContain(line.split(": ")[1]);
    await expect(crash.getByRole("link", { name: "Yeniden aç" })).toBeFocused();
    await crash.getByRole("link", { name: "Yeniden aç" }).click();
    await expect(crash).toHaveCount(0);
    await expect(page.locator("html[data-ready]")).toHaveCount(1, { timeout: 20_000 });
    await page.locator("#parts-1").click();
    await expect(feedback(page)).toBeVisible();
    // Bilerek çıkarılan hata konsolda görünür; başka sorun yoksa test geçer.
    // The error made on purpose is seen in the console; the test passes if there is no other problem.
    expect(page.problems.splice(0).filter((one) => !/gallery crash|unreachable/i.test(one))).toEqual([]);
  });

  // Neyi: sayı rozeti. Niçin: ekran okuyucu yalnız “3” derse neyin sayıldığı anlaşılmaz. Nasıl:
  // sayı üçken, sıfırken ve yüzü geçince rozete ve okunan cümleye bakılır.
  // What: the count badge. Why: if a screen reader said only “3”, nobody would know what is
  // counted. How: the badge and the sentence that is read are looked at for three, for zero and for
  // more than a hundred.
  test("sayı sıfırken görünmez, çoksa kısalır, tam adı okunur", async ({ page }) => {
    await show(page);
    const count = page.locator(".tv-count-badge");
    await expect(count).toHaveText("3");
    await expect(page.locator(".tv-corner")).toContainText("3 okunmamış ileti");
    await press(page, "İletiler");
    await expect(count).toHaveCount(0);
    await press(page, "Yenile");
    await expect(count).toHaveText("99+");
  });
});

// Neyi: program dosyasının bir kez indirilmesi. Niçin: önden indirme yanlış yazılırsa büyük dosya
// iki kez iner ve sayfa geç açılır. Nasıl: sayfanın istekleri sayılır.
// What: the program file is downloaded once. Why: if the early download is written wrongly, the
// large file comes twice and the page opens late. How: the requests of the page are counted.
test("program dosyası bir kez indirilir", async ({ page }) => {
  const asked = [];
  page.on("request", (one) => one.url().endsWith(".wasm") && asked.push(one.url()));
  await open(page, "/hydrate/?page=parts&lang=tr");
  expect(asked).toHaveLength(1);
});

for (const name of PAGES) test(`iki yolda aynı sayfa çıkar: ${name}`, async ({ page }) => {
  // Öznitelik sırası ve stilin sonundaki noktalı virgül sayfayı değiştirmez; sayaç da sınamanın
  // kaç kez bastığına bağlıdır. Açılış ekranının yüzdesi okunduğu ana göre ilerler.
  // The order of attributes and the semicolon at the end of a style do not change the page; the
  // counter depends on how many times the test pressed. The percentage of the splash screen moves on
  // with the moment it is read.
  const html = () => root(page).evaluate((start) => {
    const read = (one) => {
      if (one.nodeType === Node.TEXT_NODE) return one.data;
      if (one.nodeType !== Node.ELEMENT_NODE) return "";
      const about = [...one.attributes]
        .map(({ name, value }) => `${name}=${name === "style" ? value.replace(/;$/, "") : value}`)
        .sort();
      return `\n<${[one.localName, ...about].join(" ")}>${[...one.childNodes].map(read).join("")}`;
    };
    return read(start).replace(/: ?\d+/, "").split("\n");
  }).then((lines) => name === "splash" ? lines.map((line) => line.replace(/(%|valuenow=)\d+/g, "$1")) : lines);
  const address = `?page=${name}&lang=tr&theme=autumn&look=light`;
  await open(page, `/csr/${address}`);
  const drawn = await html();
  await open(page, `/hydrate/${address}`);
  expect(await html()).toEqual(drawn);
});

for (const [theme, font] of [["turevia", "Turevia Sans"], ["autumn", "Turevia Serif"]]) {
  // Neyi: temanın kendi yazı tipiyle çizilmesi. Niçin: yazı tipi bulunmazsa tarayıcı başka biriyle
  // çizer ve kimse fark etmez. Nasıl: istenen ile gerçekten yüklenen yazı tipi karşılaştırılır.
  // What: a theme is drawn with its own font. Why: if the font is not found, the browser draws with
  // another one and nobody notices. How: the font that is asked for and the one really loaded are
  // compared.
  test(`${theme} teması ${font} ile çizilir`, async ({ page }) => {
    await open(page, `/hydrate/?page=parts&lang=tr&theme=${theme}`);
    const [asked, loaded] = await root(page).evaluate(async (one) => {
      const all = [...(await document.fonts.ready)].filter(({ status }) => status === "loaded");
      return [getComputedStyle(one).fontFamily, all.map(({ family }) => family.replaceAll('"', ""))];
    });
    expect(asked.replaceAll('"', "").startsWith(font), asked).toBe(true);
    expect([...new Set(loaded)]).toEqual([font]);
  });
}

test.describe("betik kapalıyken", () => {
  test.use({ javaScriptEnabled: false });
  // Neyi: betik çalışmadan da dilin ve koyu görünümün yerinde olması. Niçin: sonradan gelirse sayfa
  // açılırken bir an beyaz parlar. Nasıl: sayfa betiksiz açılır; yönü, zemini ve yazısı okunur.
  // What: the language and the dark look are in place even without a script. Why: if they came
  // later, the page would flash white while opening. How: the page is opened without scripts and
  // its direction, ground and text are read.
  test("sayfa seçilen dilde ve koyu görünür", async ({ page }) => {
    await page.goto("/hydrate/?page=parts&lang=ar&theme=spring&look=dark");
    await expect(root(page)).toHaveCSS("direction", "rtl");
    await expect(root(page)).toHaveCSS("background-color", "rgb(15, 25, 22)");
    await expect(root(page)).toContainText("الأزرار");
  });
});

// Neyi: düğmenin klavyeyle çalışması ve beklerken odağı tutması. Niçin: tarayıcı kapalı düğmeden
// odağı alır; bekleyen düğme bu yüzden başka yolla kapatılır. Nasıl: basışlar beklemeden önce ve
// beklerken sayılır, odak çizgisine bakılır.
// What: a button works by keyboard and keeps the focus while waiting. Why: the browser takes the
// focus from a disabled button, so a waiting one is closed in another way. How: presses are counted
// before and during the wait and the focus line is looked at.
test("düğme klavyeyle bir kez çalışır, beklerken odağı bırakmaz", async ({ page }) => {
  await open(page, "/hydrate/?page=parts&lang=tr");
  const button = page.locator(".tv-primary").first();
  await page.locator("body").press("Tab");
  await button.focus();
  await expect(button).toBeFocused();
  await expect(button).toHaveCSS("outline-style", "solid");
  const start = await pressed(page);
  await page.keyboard.press("Enter");
  await page.keyboard.press("Space");
  expect(await pressed(page)).toBe(start + 2);

  await page.locator("main .tv-only-icon").first().dispatchEvent("click");
  await expect(button).toHaveAttribute("aria-busy", "true");
  await expect(button).toBeDisabled();
  await page.keyboard.press("Enter");
  await button.click({ force: true });
  expect(await pressed(page)).toBe(start + 2);
  await expect(button).toHaveAccessibleName("Kaydet");
});

// Neyi: tek seçimli düğmelerin oklarla gezilmesi. Niçin: Arapçada tarayıcı okları kendisi çevirmez;
// çevrilmezse seçim ters yöne gider. Nasıl: tema, dil ve form seçenekleri iki yönde oklarla
// gezilir.
// What: single choice buttons are walked with the arrows. Why: in Arabic the browser does not turn
// the arrows by itself, and without turning the choice goes the wrong way. How: themes, languages
// and form choices are walked with the arrows in both directions.
test("ok tuşları seçer, sağdan sola dilde yer değiştirir", async ({ page, browserName }) => {
  const chosen = page.locator("input[name=theme]:checked");
  const label = page.locator(".tv-segment", { has: chosen });
  await open(page, "/hydrate/?page=settings&lang=tr&theme=turevia");
  await chosen.focus();
  await page.keyboard.press("ArrowRight");
  await expect(label).toHaveText("Bahar");
  await expect(root(page)).toHaveAttribute("data-theme", "spring");
  await expect(chosen).toBeFocused();
  await page.keyboard.press(tab(browserName));
  await expect(focused(page)).toHaveAttribute("name", "language");

  await open(page, "/hydrate/?page=settings&lang=ar&theme=turevia");
  await chosen.focus();
  await page.keyboard.press("ArrowLeft");
  await expect(label).toHaveText("الربيع");
  for (const name of ["اللغة", "السمة", "المظهر"]) {
    await expect(page.getByRole("radiogroup", { name })).toBeVisible();
  }

  await open(page, "/hydrate/?page=form&lang=ar");
  await expect(box(page, "birthday")).toHaveCSS("text-align", "right");
  const ways = box(page, "contact").getByRole("radio");
  await ways.first().focus();
  await page.keyboard.press("ArrowLeft");
  await expect(ways.nth(1)).toBeFocused();
  await expect(ways.nth(1)).toBeChecked();
  await page.keyboard.press("ArrowRight");
  await expect(ways.first()).toBeChecked();
});

for (const [locale, used] of [["tr-TR", "tr"], ["ar-EG", "ar"], ["de-DE", "en"]]) {
  test.describe(`tarayıcının dili ${locale}`, () => {
    // Testteki WebKit, dil başlığına bilgisayarın dilini de ekler; istenen dil bu yüzden ayrıca
    // gönderilir.
    // The WebKit of the tests adds the computer's language to the language header, so the
    // requested language is sent separately.
    test.use({ locale, extraHTTPHeaders: { "test-language": locale } });
    // Neyi: sayfanın tarayıcının dilinde açılması. Niçin: dili sunucu ve tarayıcı ayrı ayrı seçer;
    // ikisi ayrılırsa yazılar açılırken değişir. Nasıl: aynı tarayıcı diliyle iki açılış biçimi
    // denenir.
    // What: the page opens in the language of the browser. Why: the server and the browser choose
    // the language separately, and if they differ the texts change while opening. How: both ways of
    // opening are tried with the same browser language.
    test(`sayfa ${used} dilinde açılır`, async ({ page }) => {
      for (const way of ["csr", "hydrate"]) {
        await open(page, `/${way}/`);
        await expect(root(page)).toHaveAttribute("lang", used);
      }
    });
  });
}

// Neyi: dil değişince odağın yerinde kalması. Niçin: sayfa baştan çizilirse klavye kullanan her
// denemede başa döner. Nasıl: dil okla değiştirilir, başlık, odak ve adres okunur.
// What: the focus stays when the language changes. Why: if the page were drawn from scratch, a
// keyboard user would go back to the top at every try. How: the language is changed by arrow and
// the heading, the focus and the address are read.
test("dil değişince odak yerinde kalır", async ({ page }) => {
  await open(page, "/hydrate/?page=settings&lang=tr");
  await page.locator("input[name=language]:checked").focus();
  await page.keyboard.press("ArrowRight");
  await expect(page.locator("h1")).toHaveText("Settings");
  await expect(focused(page)).toHaveAttribute("name", "language");
  await expect(page).toHaveURL(/lang=en/);
});

test.describe("dar ekranda", () => {
  test.use({ viewport: { width: 360, height: 700 } });

  // Neyi: ipucunun açılması, kapanması ve yeri. Niçin: dar ekranda taşan ipucu okunmaz; kapanmayan
  // ipucu da alttakini örter. Nasıl: ipucu odakla ve fareyle açılır, yeri ölçülür, Esc ile ve
  // basınca kapanır.
  // What: a tooltip opens, closes and finds its place. Why: on a narrow screen one that goes
  // outside cannot be read, and one that does not close covers what is below. How: it is opened by
  // focus and by mouse, measured, and closed by Escape and by a press.
  test("ipucu odakla açılır, Esc ile kapanır, pencereden taşmaz", async ({ page, browserName }) => {
    await open(page, "/hydrate/?page=parts&lang=tr");
    const tip = page.locator(".tv-tooltip:popover-open");
    await page.locator(".tv-danger").focus();
    await page.keyboard.press(tab(browserName));
    await expect(tip).toHaveText("Bekletme");
    const { x, width } = await tip.boundingBox();
    expect(x).toBeGreaterThanOrEqual(0);
    expect(x + width).toBeLessThanOrEqual(360);
    await page.keyboard.press("Escape");
    await expect(tip).toHaveCount(0);

    const details = page.getByRole("button", { name: "Ayrıntılar" });
    await details.hover();
    await expect(tip).toHaveText("Son değişiklikleri gösterir");
    await expect(details).toHaveAccessibleDescription("Son değişiklikleri gösterir");
    await details.click();
    await expect(tip).toHaveCount(0);
  });

  for (const [lang, name] of ["tr", "ar"].flatMap((lang) => PAGES.map((name) => [lang, name]))) {
    // Neyi: iki kat büyük yazıda sayfanın yana kaymaması. Niçin: az gören kullanıcı yazıyı
    // büyütünce her satır için sağa sola kaymak zorunda kalmamalıdır. Nasıl: bütün sayfalar ve
    // sekmeler dar ekranda ölçülür, yazısı kesilen parçalar adıyla bildirilir.
    // What: the page does not scroll sideways with text twice as large. Why: a user with low vision
    // who enlarges the text must not move left and right for every line. How: every page and tab is
    // measured on a narrow screen and parts whose text is cut are named.
    test(`iki kat yazıda sayfa yana kaymaz: ${name} ${lang}`, async ({ page }) => {
      await open(page, `/hydrate/?page=${name}&lang=${lang}&theme=autumn`);
      // Sayfanın her sekmesine ayrı bakılır.
      // Every tab of the page is looked at separately.
      const count = await page.locator(`[role=tab][id^="${name}-"]`).count();
      const tabs = count ? [...Array(count).keys()] : [null];
      for (const [tab, size] of tabs.flatMap((tab) => ["100%", "200%"].map((size) => [tab, size]))) {
        if (tab !== null) await page.locator(`#${name}-${tab}`).click();
        const cut = await page.evaluate((size) => {
          document.documentElement.style.fontSize = size;
          const all = document.querySelectorAll(".tv-button, .tv-segment, .tv-check, .tv-steps li, .tv-place, .tv-tab");
          // Parçanın kenarından taşan süs ve yalnız ekran okuyucuya bırakılan yazı sayılmaz; görünen
          // yazının ve simgenin kapladığı yer ölçülür.
          // An ornament that goes over the edge of a part and a text left only to the screen reader do
          // not count; the space the seen text and the icon take is measured.
          const unseen = (one) => getComputedStyle(one).clipPath !== "none";
          const cut = [...all].filter((one) => {
            if ([...one.children].some(unseen)) return false;
            const inside = document.createRange();
            inside.selectNodeContents(one);
            return inside.getBoundingClientRect().width > one.clientWidth + 1;
          });
          const page = document.documentElement.scrollWidth > innerWidth ? ["sayfa"] : [];
          return [...page, ...cut.map((one) => one.textContent)];
        }, size);
        expect(cut, `${size} ${tab ?? ""}`).toEqual([]);
      }
    });
  }
});

test.describe("dokunmatik ekranda", () => {
  test.use({ viewport: { width: 390, height: 800 }, hasTouch: true, contextOptions: { reducedMotion: "reduce" } });
  // Yazının içindeki bağlantı, klavyeyle gelinen geçiş bağlantısı ve parmakla da hücresinden basılan
  // hesap tablosu düğmesi ölçülmez.
  // The link inside a text, the skip link reached by keyboard and the sheet switch that is pressed
  // through its cell are not measured.
  for (const name of PAGES) {
    // Neyi: basılan her parçanın parmağa yetecek boyda olması. Niçin: küçük düğmede kullanıcı
    // yanındakine basar. Nasıl: bütün sayfalardaki görünen düğme ve kutular ölçülür, küçük olanlar
    // adıyla bildirilir.
    // What: every part that is pressed is large enough for a finger. Why: with a small button the
    // user presses the one next to it. How: the visible buttons and boxes of every page are
    // measured and the small ones are named.
    test(`dokunma alanı 48 birim yüksektir: ${name}`, async ({ page }) => {
      await open(page, `/hydrate/?page=${name}&lang=tr`);
      const count = await page.locator(`[role=tab][id^="${name}-"]`).count();
      for (const tab of count ? [...Array(count).keys()] : [null]) {
        if (tab !== null) await page.locator(`#${name}-${tab}`).tap();
        const small = await page.evaluate(() => {
          const all = document.querySelectorAll("button, input, select, textarea, a.tv-button, a.tv-place, [role=tab]");
          const areas = [...all].filter((one) => !one.closest(".tv-sheet td")).map((one) => one.closest("label, .tv-box") ?? one);
          const seen = areas.filter((one) => one.checkVisibility({ visibilityProperty: true, opacityProperty: true }));
          const sized = seen.map((one) => [one.getAttribute("aria-label") || one.textContent || one.className, one.offsetWidth, one.offsetHeight]);
          return sized.filter(([, wide, tall]) => wide < 32 || tall < 48);
        });
        expect(small, `${tab ?? ""}`).toEqual([]);
      }
    });
  }

  // Neyi: hareket azaltılınca bekleme simgesinin durması. Niçin: dönen simge bazı kullanıcıların
  // başını döndürür. Nasıl: sistem ayarı açılmış sayılıp bekleyen düğmenin hareketi okunur.
  // What: the waiting icon stands still when motion is reduced. Why: a turning icon makes some
  // users dizzy. How: the system setting is taken as on and the motion of a waiting button is read.
  test("azaltılmış harekette simge dönmez", async ({ page }) => {
    await open(page, "/hydrate/?page=parts&lang=tr");
    await page.locator("main .tv-only-icon").first().dispatchEvent("click");
    await expect(page.locator(".tv-spinner").first()).toHaveCSS("animation-name", "none");
  });
});

// SHOTS bir klasör gösterirse temaların görüntüleri oraya yazılır; gözle bakmak içindir.
// If SHOTS names a folder, pictures of the themes go there, for looking at by eye.
test("temaların görüntüsü alınır", async ({ page, browserName }) => {
  const folder = process.env.SHOTS;
  test.skip(!folder, "SHOTS klasörü verilmedi");
  test.slow();
  await page.setViewportSize({ width: 760, height: 760 });
  for (const theme of ["plain", "turevia", "spring", "summer", "autumn", "winter"]) {
    for (const [lang, look] of [["tr", "light"], ["ar", "dark"]]) {
      await open(page, `/hydrate/?page=parts&lang=${lang}&theme=${theme}&look=${look}`);
      await page.evaluate(() => document.fonts.ready.then(() => true));
      await page.screenshot({ path: `${folder}/${browserName}-${theme}-${look}.png`, fullPage: true });
    }
  }
});

// Neyi: bir öğeye özel ölçü ve renklerin sıkı güvenlik politikasında da uygulanması. Niçin: politika
// `style` özniteliğini uygulatmaz; grafikler, sütun genişlikleri ve paneller biçimsiz kalırdı. Nasıl:
// sayfalar bu politikayla açılır, konsola ret yazılmadığına (her testte denetlenir) ve çubukların
// boyuna bakılır; sonra rapor yazdırılır ve tablosunun biçimi okunur.
// What: the sizes and colors that belong to one element also apply under a strict security policy.
// Why: the policy does not let the `style` attribute apply, so charts, column widths and panes would
// have no form. How: the pages are opened with this policy, and the console is seen to hold no refusal
// (checked in every test) and the bars to have a length; then the report is printed and the form of
// its table is read.
test("sıkı güvenlik politikasında ölçüler ve renkler uygulanır", async ({ page }) => {
  test.setTimeout(90_000);
  const policy = "style-src-attr 'none'";
  await page.route(/\/csr\/(\?.*)?$/, async (route) => {
    const answer = await route.fetch();
    await route.fulfill({ response: answer, headers: { ...answer.headers(), "content-security-policy": policy } });
  });
  await page.addInitScript(() => { window.print = () => { window.printed = true; }; });
  for (const name of PAGES) await open(page, `/csr/?page=${name}&lang=tr`);
  await open(page, "/csr/?page=overview&lang=tr");
  const slices = page.locator(".tv-series-key");
  const colors = await slices.evaluateAll((all) => all.map((one) => getComputedStyle(one).backgroundColor));
  expect(new Set(colors).size).toBeGreaterThan(1);

  await open(page, "/csr/?page=data&lang=tr");
  await page.locator("#data-1").click();
  const prices = page.locator("#prices");
  await prices.getByRole("button", { name: "Dışa aktar" }).press("Enter");
  await prices.getByRole("button", { name: "PDF belgesi (.pdf)" }).press("Enter");
  await expect.poll(() => page.evaluate(() => window.printed)).toBe(true);
  await expect(page.locator(".tv-print style")).toHaveCount(0);
  await page.emulateMedia({ media: "print" });
  await expect(page.locator(".tv-print table")).toHaveCSS("border-collapse", "collapse");
  await page.evaluate(() => dispatchEvent(new Event("afterprint")));
  expect(await page.evaluate(() => document.adoptedStyleSheets.length)).toBe(0);
});

// Neyi: uzun metin kayınca etiketin okunur kalması. Niçin: satır etiketin arkasından geçerse ikisi de
// okunmaz. Nasıl: kutuya sığmayan metin yazılır; etiketin durduğu şeridin görüntüsü metin baştayken
// ve kaymışken aynı olmalıdır.
// What: the label stays readable when long text scrolls. Why: if a line passes behind the label,
// neither can be read. How: text that does not fit the box is typed; the picture of the strip where the
// label stands must be the same with the text at its start and scrolled.
test("kayan uzun metin etiketin altına girmez", async ({ page }) => {
  await open(page, "/csr/?page=write-us&lang=tr");
  const box = page.locator("textarea");
  await box.fill("abcdefghij".repeat(150));
  const label = page.locator(".tv-field:has(textarea) > .tv-label");
  await expect(label).toBeVisible();
  const strip = async (top) => {
    await box.evaluate((one, top) => { one.scrollTop = top; }, top);
    const { x, y, width, height } = await label.boundingBox();
    return page.screenshot({ clip: { x, y, width, height }, animations: "disabled", caret: "hide" });
  };
  await page.waitForTimeout(300);
  const before = await strip(0);
  const after = await strip(30);
  expect(await box.evaluate((one) => one.scrollTop)).toBe(30);
  expect(after.equals(before)).toBe(true);
});
