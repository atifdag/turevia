// Örnek uygulamayı gerçek tarayıcılarda baştan sona sınar.
// Tests the example app from end to end in real browsers.

import { expect, focused, language, open, pressed, root, test } from "./page.js";

// Örnek uygulamanın bütün sayfaları.
// All pages of the example app.
const PAGES = [
  "overview", "parts", "form", "data", "frame", "loads", "work", "chat", "mail", "notes", "flows", "new-flow", "profile", "clients", "leads", "deals", "meetings", "campaigns", "settings", "welcome", "sign-in", "sign-up", "reset", "splash",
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
    await expect(page.getByRole("alert")).toContainText("Sunucuya ulaşılamadı");
    await shown(page).getByRole("button", { name: "Kapat" }).click();
    await expect(shown(page)).toHaveCount(0);
  });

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
  test("sayfa seçilen dilde ve koyu görünür", async ({ page }) => {
    await page.goto("/hydrate/?page=parts&lang=ar&theme=spring&look=dark");
    await expect(root(page)).toHaveCSS("direction", "rtl");
    await expect(root(page)).toHaveCSS("background-color", "rgb(15, 25, 22)");
    await expect(root(page)).toContainText("الأزرار");
  });
});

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

test("ok tuşları seçer, sağdan sola dilde yer değiştirir", async ({ page }) => {
  const chosen = page.locator("input[name=theme]:checked");
  const label = page.locator(".tv-segment", { has: chosen });
  await open(page, "/hydrate/?page=settings&lang=tr&theme=turevia");
  await chosen.focus();
  await page.keyboard.press("ArrowRight");
  await expect(label).toHaveText("Bahar");
  await expect(root(page)).toHaveAttribute("data-theme", "spring");
  await expect(chosen).toBeFocused();
  await page.keyboard.press("Tab");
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
    test(`sayfa ${used} dilinde açılır`, async ({ page }) => {
      for (const way of ["csr", "hydrate"]) {
        await open(page, `/${way}/`);
        await expect(root(page)).toHaveAttribute("lang", used);
      }
    });
  });
}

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

  test("ipucu odakla açılır, Esc ile kapanır, pencereden taşmaz", async ({ page }) => {
    await open(page, "/hydrate/?page=parts&lang=tr");
    const tip = page.locator(".tv-tooltip:popover-open");
    await page.locator(".tv-danger").focus();
    await page.keyboard.press("Tab");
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
          // Parçanın kenarından taşan süs sayılmaz; yazının ve simgenin kapladığı yer ölçülür.
          // An ornament that goes over the edge of a part does not count; the space the text and the
          // icon take is measured.
          const cut = [...all].filter((one) => {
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
  test.skip(({ channel }) => channel === "moz-firefox", "bilgisayardaki Firefox dokunmayı taklit edemez");
  // Yazının içindeki bağlantı, klavyeyle gelinen geçiş bağlantısı ve parmakla da hücresinden basılan
  // hesap tablosu düğmesi ölçülmez.
  // The link inside a text, the skip link reached by keyboard and the sheet switch that is pressed
  // through its cell are not measured.
  for (const name of PAGES) {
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
  for (const theme of ["turevia", "spring", "summer", "autumn", "winter"]) {
    for (const [lang, look] of [["tr", "light"], ["ar", "dark"]]) {
      await open(page, `/hydrate/?page=parts&lang=${lang}&theme=${theme}&look=${look}`);
      await page.evaluate(() => document.fonts.ready.then(() => true));
      await page.screenshot({ path: `${folder}/${browserName}-${theme}-${look}.png`, fullPage: true });
    }
  }
});
