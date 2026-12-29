// Örnek uygulamayı gerçek tarayıcılarda baştan sona sınar.
// Tests the example app from end to end in real browsers.

import { test as base, expect } from "playwright/test";

// Her test, tarayıcının konsolu temizse geçer.
// Every test passes only if the browser's console is clean.
const test = base.extend({
  page: async ({ page }, use) => {
    const problems = [];
    page.on("pageerror", (error) => problems.push(String(error)));
    page.on("console", (line) => {
      if (["error", "warning", "assert"].includes(line.type())) problems.push(line.text());
    });
    await use(page);
    expect(problems).toEqual([]);
  },
});

const pressed = async (page) => Number((await page.locator("#count").textContent()).match(/\d+/)[0]);

const open = async (page, address) => {
  await page.goto(address);
  // Betik çalışınca düğme saymaya başlar; sayaç sınamadan önce sıfıra yakın bir sayıdır.
  // Once the script runs, the button starts counting; before the test the counter is a number close
  // to zero.
  await expect(async () => {
    await page.locator(".tv-button").nth(1).dispatchEvent("click", {}, { timeout: 500 });
    expect(await pressed(page)).toBeGreaterThan(0);
  }).toPass({ intervals: [100], timeout: 20_000 });
};

const box = (page, name) => page.locator(`#job-${name}`);
const note = (page, name) => page.locator(`#job-${name}-note`);
const focused = (page) => page.locator("*:focus");
const root = (page) => page.locator(".tv-root");
const language = (page, name) => page.getByRole("radio", { name, exact: true });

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
    await open(page, "/hydrate/?lang=tr");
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
    await open(page, "/hydrate/?lang=tr");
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
    await language(page, "English").check();
    await expect(box(page, "birthday")).toHaveValue("12/25/1990");
  });

  test("takvim klavyeyle gezilir, gün kutuya yazılır ve odak kutuya döner", async ({ page }) => {
    await open(page, "/hydrate/?lang=tr");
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
    await open(page, "/hydrate/?lang=tr");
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

  test("üç adım gezilir, gönderilir, özet görünür", async ({ page }) => {
    await open(page, "/hydrate/?lang=tr");
    await fillPerson(page);
    await page.getByRole("checkbox", { name: "Pazartesi" }).check();
    await next(page);
    await expect(note(page, "days")).toContainText("2");
    await page.getByRole("checkbox", { name: "Cuma", exact: true }).check();
    await type(page, "wage", "1234,5");
    await type(page, "languages", "eng");
    await page.keyboard.press("Enter");
    await page.locator("#job-teams select").first().selectOption({ index: 1 });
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
    await open(page, "/hydrate/?lang=tr");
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

test("program dosyası bir kez indirilir", async ({ page }) => {
  const asked = [];
  page.on("request", (one) => one.url().endsWith(".wasm") && asked.push(one.url()));
  await open(page, "/hydrate/?lang=tr");
  expect(asked).toHaveLength(1);
});

test("iki yolda aynı sayfa çıkar", async ({ page }) => {
  // Öznitelik sırası sayfayı değiştirmez; sayaç da sınamanın kaç kez bastığına bağlıdır.
  // The order of attributes does not change the page; the counter depends on how many times the
  // test pressed.
  const html = () => root(page).evaluate((start) => {
    const read = (one) => {
      if (one.nodeType === Node.TEXT_NODE) return one.data;
      if (one.nodeType !== Node.ELEMENT_NODE) return "";
      const about = [...one.attributes].map(({ name, value }) => `${name}=${value}`).sort();
      return `\n<${[one.localName, ...about].join(" ")}>${[...one.childNodes].map(read).join("")}`;
    };
    return read(start).replace(/: ?\d+/, "").split("\n");
  });
  await open(page, "/csr/?lang=tr&theme=autumn&look=light");
  const drawn = await html();
  await open(page, "/hydrate/?lang=tr&theme=autumn&look=light");
  expect(await html()).toEqual(drawn);
});

for (const [theme, font] of [["turevia", "Turevia Sans"], ["autumn", "Turevia Serif"]]) {
  test(`${theme} teması ${font} ile çizilir`, async ({ page }) => {
    await open(page, `/hydrate/?lang=tr&theme=${theme}`);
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
    await page.goto("/hydrate/?lang=ar&theme=spring&look=dark");
    await expect(root(page)).toHaveCSS("direction", "rtl");
    await expect(root(page)).toHaveCSS("background-color", "rgb(12, 18, 12)");
    await expect(root(page)).toContainText("الأزرار");
  });
});

test("düğme klavyeyle bir kez çalışır, beklerken odağı bırakmaz", async ({ page }) => {
  await open(page, "/hydrate/?lang=tr");
  const button = page.locator(".tv-primary").first();
  await page.locator("input[name=look]:checked").focus();
  await page.keyboard.press("Tab");
  await expect(button).toBeFocused();
  await expect(button).toHaveCSS("outline-style", "solid");
  const start = await pressed(page);
  await page.keyboard.press("Enter");
  await page.keyboard.press("Space");
  expect(await pressed(page)).toBe(start + 2);

  await page.locator(".tv-only-icon").first().dispatchEvent("click");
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
  await open(page, "/hydrate/?lang=tr&theme=turevia");
  await chosen.focus();
  await page.keyboard.press("ArrowRight");
  await expect(label).toHaveText("Bahar");
  await expect(root(page)).toHaveAttribute("data-theme", "spring");
  await expect(chosen).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(focused(page)).toHaveAttribute("name", "look");

  await open(page, "/hydrate/?lang=ar&theme=turevia");
  await chosen.focus();
  await page.keyboard.press("ArrowLeft");
  await expect(label).toHaveText("الربيع");
  for (const name of ["اللغة", "السمة", "المظهر"]) {
    await expect(page.getByRole("radiogroup", { name })).toBeVisible();
  }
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
  await open(page, "/hydrate/?lang=tr");
  await page.locator("input[name=language]:checked").focus();
  await page.keyboard.press("ArrowRight");
  await expect(page.locator("h1")).toHaveText("Turevia gallery");
  await expect(focused(page)).toHaveAttribute("name", "language");
  await expect(page).toHaveURL(/lang=en/);
});

test.describe("dar ekranda", () => {
  test.use({ viewport: { width: 360, height: 700 } });

  test("ipucu odakla açılır, Esc ile kapanır, pencereden taşmaz", async ({ page }) => {
    await open(page, "/hydrate/?lang=tr");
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

  for (const lang of ["tr", "ar"]) {
    test(`iki kat yazıda sayfa yana kaymaz: ${lang}`, async ({ page }) => {
      await open(page, `/hydrate/?lang=${lang}&theme=autumn`);
      for (const size of ["100%", "200%"]) {
        const cut = await page.evaluate((size) => {
          document.documentElement.style.fontSize = size;
          const all = document.querySelectorAll(".tv-button, .tv-segment, .tv-check, .tv-steps li");
          const cut = [...all].filter((one) => one.scrollWidth > one.clientWidth + 1);
          const page = document.documentElement.scrollWidth > innerWidth ? ["sayfa"] : [];
          return [...page, ...cut.map((one) => one.textContent)];
        }, size);
        expect(cut, size).toEqual([]);
      }
    });
  }
});

test.describe("dokunmatik ekranda", () => {
  test.use({ viewport: { width: 390, height: 800 }, hasTouch: true, contextOptions: { reducedMotion: "reduce" } });
  test.skip(({ channel }) => channel === "moz-firefox", "bilgisayardaki Firefox dokunmayı taklit edemez");
  test("dokunma alanı 48 birimdir ve azaltılmış harekette simge dönmez", async ({ page }) => {
    await open(page, "/hydrate/?lang=tr");
    const small = await page.evaluate(() => {
      const all = [...document.querySelectorAll(".tv-button, .tv-segment, .tv-check")];
      const seen = all.filter((one) => one.checkVisibility());
      return seen.filter((one) => one.offsetHeight < 48 || one.offsetWidth < 48).map((one) => one.textContent);
    });
    expect(small).toEqual([]);
    await page.locator(".tv-only-icon").first().dispatchEvent("click");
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
      await open(page, `/hydrate/?lang=${lang}&theme=${theme}&look=${look}`);
      await page.evaluate(() => document.fonts.ready.then(() => true));
      await page.screenshot({ path: `${folder}/${browserName}-${theme}-${look}.png`, fullPage: true });
    }
  }
});
