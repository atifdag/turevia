// Veri parçalarını gerçek tarayıcılarda sınar.
// Tests the data parts in real browsers.

import { readFileSync } from "node:fs";

import { expect, focused, open, reload, test } from "./page.js";

test.describe("tablo", () => {
  const table = (page) => page.getByRole("table", { name: "Müşteriler" });
  const names = (page) => table(page).locator("tbody th");
  const heading = (page, name) => table(page).getByRole("columnheader", { name });

  test("kayıt pencerede eklenir ve düzenlenir, yarım kalan iş sorulur", async ({ page }) => {
    await open(page, "/hydrate/?page=data&lang=tr");
    const add = page.getByRole("button", { name: "Müşteri ekle" });
    await add.press("Enter");
    const adding = page.getByRole("dialog", { name: "Müşteri ekle" });
    const name = adding.getByLabel("Ad soyad");
    await expect(name).toBeFocused();
    await adding.getByRole("button", { name: "Kaydet" }).press("Enter");
    await expect(name).toHaveAttribute("aria-invalid", "true");
    await name.fill("Ayla Tuna");
    await adding.getByLabel("Şehir").selectOption({ label: "Bursa" });
    await adding.getByRole("button", { name: "Kaydet" }).press("Enter");
    await expect(adding).toBeHidden();
    await expect(names(page).first()).toHaveText("Ayla Tuna");
    await expect(add).toBeFocused();

    const row = page.locator("#customers tbody tr").first();
    await row.hover();
    await page.getByRole("button", { name: "Düzenle: Ayla Tuna" }).click();
    const editing = page.getByRole("dialog", { name: "Müşteriyi düzenle" });
    await editing.getByLabel("Ad soyad").fill("Ayla Deniz");
    await page.keyboard.press("Escape");
    const asking = page.getByRole("dialog", { name: "Değişiklikler bırakılsın mı?" });
    await asking.getByRole("button", { name: "Vazgeç" }).press("Enter");
    await expect(editing.getByLabel("Ad soyad")).toHaveValue("Ayla Deniz");
    await editing.getByRole("button", { name: "Kaydet" }).press("Enter");
    await expect(names(page).first()).toHaveText("Ayla Deniz");
    await expect(row).toContainText("Bursa");
  });

  test("başlık sıralar, Shift ikinci sütunu ekler, sayfa ve satır sayısı değişir", async ({ page }) => {
    await open(page, "/hydrate/?page=data&lang=tr");
    await expect(names(page)).toHaveCount(10);
    await heading(page, "Ad soyad").getByRole("button").click();
    await expect(heading(page, "Ad soyad")).toHaveAttribute("aria-sort", "ascending");
    await expect(names(page).first()).toHaveText("Arda Acar");
    await heading(page, "Ad soyad").getByRole("button").click();
    await expect(names(page).first()).toHaveText("Umut Yalman");
    await heading(page, "Durum").getByRole("button").click({ modifiers: ["Shift"] });
    await expect(heading(page, "Durum")).toContainText("2");
    await page.getByRole("button", { name: "Son sayfa" }).click();
    await expect(page.locator("#customers .tv-page-place")).toHaveText("51-60 / 60");
    await expect(page.getByRole("button", { name: "Sonraki sayfa" })).toBeDisabled();
    await page.getByLabel("Sayfa başına satır").selectOption("25");
    await expect(page.locator("#customers .tv-page-place")).toHaveText("1-25 / 60");
  });

  test("arama ve filtreler listeyi daraltır, klavyeyle seçilir ve kaldırılır", async ({ page }) => {
    await open(page, "/hydrate/?page=data&lang=tr");
    const customers = page.locator("#customers");
    await customers.getByRole("searchbox").fill("IŞIK");
    await expect(names(page)).toHaveCount(5);
    await page.getByRole("button", { name: "Filtre ekle" }).press("Enter");
    await expect(focused(page)).toHaveText("Şehir");
    await page.keyboard.press("Enter");
    await expect(page.getByRole("checkbox", { name: "Ankara" })).toBeFocused();
    await page.getByRole("checkbox", { name: "Edirne" }).check();
    await page.keyboard.press("Escape");
    const tag = customers.getByRole("button", { name: "Şehir: Edirne", exact: true });
    await expect(tag).toBeFocused();
    await expect(names(page)).toHaveCount(2);
    await customers.getByRole("searchbox").fill("yok böyle biri");
    await expect(table(page)).toContainText("Sonuç yok");
    await table(page).getByRole("button", { name: "Temizle" }).click();
    await expect(names(page)).toHaveCount(10);
    await page.getByRole("button", { name: "Filtre ekle" }).click();
    await page.locator(".tv-window").getByRole("button", { name: "Sipariş" }).click();
    await page.getByRole("textbox", { name: "En az" }).fill("90");
    await expect(customers.getByRole("button", { name: "Sipariş: ≥ 90", exact: true })).toBeVisible();
    await expect(names(page)).toHaveCount(4);
  });

  test("satırlar aralıkla seçilir, seçim sayfa değişince kalır", async ({ page }) => {
    await open(page, "/hydrate/?page=data&lang=tr");
    const customers = page.locator("#customers");
    await page.getByRole("checkbox", { name: "Seç: Defne Aydan" }).click();
    await page.getByRole("checkbox", { name: "Seç: Kerem Yalman" }).click({ modifiers: ["Shift"] });
    await expect(customers).toContainText("4 seçili");
    const all = page.getByRole("checkbox", { name: "Sayfadakilerin hepsini seç" });
    expect(await all.evaluate((one) => one.indeterminate)).toBe(true);
    await all.click();
    await page.getByRole("button", { name: "Sonraki sayfa" }).click();
    await expect(customers).toContainText("10 seçili");
    await customers.locator(".tv-table-picked").getByRole("button").click();
    await expect(customers).not.toContainText("seçili");
  });

  test("sütun gizlenir, taşınır, genişler ve ayarlar yenilenince kalır", async ({ page }) => {
    await open(page, "/hydrate/?page=data&lang=tr");
    await page.getByRole("button", { name: "Sütunlar" }).click();
    const menu = page.getByRole("dialog", { name: "Sütunlar" });
    await menu.getByRole("checkbox", { name: "Şehir" }).uncheck();
    await menu.getByRole("checkbox", { name: "Tutar" }).check();
    await menu.getByRole("button", { name: "Durum: Yukarı taşı" }).click();
    await page.keyboard.press("Escape");
    const heads = table(page).locator("thead th");
    await expect(heads).toHaveText(["Ad soyad", "Sipariş", "Tutar", "Durum", "Kayıt tarihi"]);
    const handle = page.getByRole("separator", { name: "Sütun genişliği: Ad soyad" });
    const width = () => heads.first().evaluate((one) => one.offsetWidth);
    await handle.focus();
    const before = await width();
    await page.keyboard.press("ArrowRight");
    await expect.poll(width).toBeGreaterThan(before + 8);
    const wide = await width();
    await reload(page);
    await expect(heads).toHaveText(["Ad soyad", "Sipariş", "Tutar", "Durum", "Kayıt tarihi"]);
    expect(Math.abs((await width()) - wide)).toBeLessThan(3);
  });

  test("satır klavyeyle ve fareyle taşınır, satır düğmesi siler", async ({ page }) => {
    await open(page, "/hydrate/?page=data&lang=tr");
    const first = () => names(page).first();
    await page.getByRole("button", { name: "Taşı: Defne Aydan" }).focus();
    await page.keyboard.press("ArrowUp");
    await expect(first()).toHaveText("Defne Aydan");
    await expect(page.getByRole("button", { name: "Taşı: Defne Aydan" })).toBeFocused();
    await page.getByRole("button", { name: "Taşı: Ekin Kaya" }).dragTo(first());
    await expect(first()).toHaveText("Ekin Kaya");
    await first().hover();
    await page.getByRole("button", { name: "Sil: Ekin Kaya" }).click();
    const asking = page.getByRole("dialog", { name: "Ekin Kaya silinsin mi?" });
    await expect(asking.getByRole("button", { name: "Vazgeç" })).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(asking).toBeHidden();
    await expect(first()).toHaveText("Ekin Kaya");
    await first().hover();
    await page.getByRole("button", { name: "Sil: Ekin Kaya" }).click();
    await asking.getByRole("button", { name: "Sil", exact: true }).click();
    await expect(first()).toHaveText("Defne Aydan");
    await first().getByRole("button").click();
    await expect(page.getByRole("dialog", { name: "Müşteriyi düzenle" }).getByLabel("Ad soyad")).toHaveValue("Defne Aydan");
  });
});

test.describe("grafik", () => {
  test("ok tuşlarıyla ve fareyle okunur, tablo olarak gösterilir", async ({ page }) => {
    await open(page, "/hydrate/?page=overview&lang=tr");
    await page.locator("#overview-1").click();
    const sales = page.locator("#charts").getByRole("slider", { name: "Satışlar" });
    // Sütunlar aynı çizgiden yukarı çıkar; büyük değerin sütunu daha uzundur.
    // The columns rise from the same line and the bigger value has the longer one.
    const bars = await sales.locator(".tv-bar").evaluateAll((all) =>
      all.slice(0, 2).map((one) => one.getBoundingClientRect()).map(({ bottom, height }) => ({ bottom, height })));
    expect(bars[0].bottom).toBeCloseTo(bars[1].bottom, 0);
    expect(bars[1].height).toBeGreaterThan(bars[0].height + 5);
    await sales.focus();
    await expect(sales).toHaveAttribute("aria-valuetext", /^Temmuz, Geçen yıl: ₺184\.000,00/);
    await page.keyboard.press("ArrowRight");
    await expect(sales).toHaveAttribute("aria-valuetext", /^Ağustos/);
    await expect(sales.locator(".tv-chart-tip")).toContainText("₺250.000,00");
    await page.keyboard.press("End");
    await expect(sales).toHaveAttribute("aria-valuetext", /^Aralık/);
    await page.keyboard.press("Escape");
    await expect(sales.locator(".tv-chart-tip")).toHaveCount(0);

    const visits = page.locator("#charts").getByRole("slider", { name: "Ziyaretler" });
    await visits.locator(".tv-band").nth(2).hover();
    await expect(visits.locator(".tv-chart-tip")).toContainText("3.800");
    const ring = page.locator("#charts").getByRole("slider", { name: "Taleplerin konusu" });
    await expect(ring).toContainText("402");
    await ring.locator("path").first().hover({ position: { x: 20, y: 6 } });
    await expect(ring).toContainText("Destek");

    const card = page.locator("#charts .tv-chart").filter({ has: page.getByRole("slider", { name: "Taleplerin konusu" }) });
    await card.getByRole("button", { name: "Tablo olarak göster" }).press("Enter");
    const sheet = page.getByRole("table", { name: "Taleplerin konusu" });
    await expect(sheet.getByRole("row", { name: "Fatura 58" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Grafik olarak göster" })).toBeFocused();
  });

  test("sağdan sola dilde baştan sona gider", async ({ page }) => {
    await open(page, "/hydrate/?page=overview&lang=ar");
    await page.locator("#overview-1").click();
    const sales = page.locator("#charts").getByRole("slider", { name: "المبيعات" });
    await sales.focus();
    const first = await sales.locator(".tv-band.tv-active").boundingBox();
    await page.keyboard.press("ArrowLeft");
    await expect(sales).toHaveAttribute("aria-valuenow", "2");
    const second = await sales.locator(".tv-band.tv-active").boundingBox();
    expect(second.x).toBeLessThan(first.x);
  });
});

test.describe("ağaç", () => {
  test("oklarla açılır ve gezilir, yolu seçimle değişir, dal açılınca yüklenir", async ({ page }) => {
    await open(page, "/hydrate/?page=data&lang=tr");
    await page.locator("#data-2").click();
    const tree = page.getByRole("tree", { name: "Belgeler" });
    const path = page.getByRole("navigation", { name: "Konum" });
    await expect(path).toContainText(/Arşiv\s*2026\s*Aralık\s*Fatura-1042\.pdf/);
    await tree.getByRole("treeitem", { name: "Fatura-1042.pdf" }).focus();
    await page.keyboard.press("ArrowLeft");
    await expect(focused(page)).toHaveText("Aralık");
    await page.keyboard.press("ArrowLeft");
    await expect(focused(page)).toHaveAttribute("aria-expanded", "false");
    await expect(tree.getByRole("treeitem", { name: "Fatura-1042.pdf" })).toHaveCount(0);
    await page.keyboard.press("End");
    await expect(focused(page)).toHaveText("Yedekler");
    await page.keyboard.press("ArrowRight");
    await expect(tree).toContainText("Yükleniyor");
    await expect(tree.getByRole("treeitem", { name: "Fatura-1.pdf" })).toBeVisible();
    await tree.getByText("Fatura-1.pdf").click();
    await expect(path.locator("strong")).toHaveText("Fatura-1.pdf");
    await path.getByRole("button", { name: "Yedekler" }).click();
    await expect(tree.getByRole("treeitem", { name: "Yedekler" })).toHaveAttribute("aria-selected", "true");
  });

  test("dar yerde yolun ortası menüye girer", async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 700 });
    await open(page, "/hydrate/?page=data&lang=tr");
    await page.locator("#data-2").click();
    const path = page.getByRole("navigation", { name: "Konum" });
    await expect(path.locator("strong")).toHaveText("Fatura-1042.pdf");
    await path.getByRole("button", { name: "Ara adımlar" }).press("Enter");
    await path.getByRole("button", { name: "2026" }).press("Enter");
    await expect(path.locator("strong")).toHaveText("2026");
  });
});

test.describe("pano", () => {
  const tile = (page, id) => page.locator(`[data-tile=${id}]`);
  const box = (one) => one.evaluate((one) => one.style.cssText.replaceAll(" ", ""));

  test("kutu fareyle taşınır ve boyutlanır, yeri saklanır", async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await open(page, "/hydrate/?page=overview&lang=tr");
    const sales = tile(page, "sales");
    await sales.scrollIntoViewIfNeeded();
    const before = await box(sales);
    const drag = async (from, x, y) => {
      const { x: left, y: top, width, height } = await from.boundingBox();
      await page.mouse.move(left + width / 2, top + height / 2);
      await page.mouse.down();
      const end = [left + width / 2 + x, top + height / 2 + y];
      await page.mouse.move(...end, { steps: 6 });
      return end;
    };
    const { width } = await sales.boundingBox();
    // Başlık kutunun üstünde boydan boya durur, içi onun altındadır.
    // The title runs across the top of the tile and the inside is below it.
    const [head, body] = await Promise.all([".tv-tile-head", ".tv-tile-body"].map((one) => sales.locator(one).boundingBox()));
    expect(head.width).toBeGreaterThan(width - 4);
    expect(body.y).toBeGreaterThanOrEqual(head.y + head.height - 1);
    const [left, top] = await drag(sales.locator("h3"), width, 0);
    await expect(page.locator(".tv-tile-target")).toBeVisible();
    // Kutu bir sütuna oturmayı beklemez, imleçle birlikte gider.
    // The box does not wait to sit in a column, it goes with the pointer.
    const held = await sales.locator("h3").boundingBox();
    await page.mouse.move(left + 7, top);
    const moved = await sales.locator("h3").boundingBox();
    expect(Math.abs(moved.x - held.x - 7)).toBeLessThan(1);
    await page.keyboard.press("Escape");
    await expect.poll(() => box(sales)).toBe(before);
    await page.mouse.up();
    await drag(sales.locator("h3"), width, 0);
    await page.mouse.up();
    await expect.poll(() => box(sales)).toContain("--x:6;--y:1");
    // Çekilen yol iki sütundan biraz uzundur; en yakın sütuna yuvarlanır.
    // The pull is a little longer than two columns; it is rounded to the nearest column.
    await drag(sales.locator(".tv-tile-edge.tv-to-end.tv-to-bottom"), -width / 3, 0);
    await page.mouse.up();
    expect(await box(sales)).toBe("--x:6;--y:1;--wide:5;--tall:7;");
    // Baştaki kenar çekilince karşı kenar yerinde kalır.
    // When the start edge is pulled, the opposite edge stays in place.
    const old = await sales.boundingBox();
    await drag(sales.locator(".tv-tile-edge.tv-to-start:not(.tv-to-top, .tv-to-bottom)"), -width / 3, 0);
    await page.mouse.up();
    const wider = await sales.boundingBox();
    expect(wider.x).toBeLessThan(old.x - 50);
    expect(Math.abs(wider.x + wider.width - old.x - old.width)).toBeLessThan(2);
    const after = await box(sales);
    expect(after).toBe("--x:4;--y:1;--wide:7;--tall:7;");
    await open(page, "/hydrate/?page=overview&lang=tr");
    await expect.poll(() => box(sales)).toBe(after);
  });

  test("menüyle taşınır, gizlenir, geri eklenir, başlığından kapanır", async ({ page }) => {
    await open(page, "/hydrate/?page=overview&lang=tr");
    const requests = tile(page, "requests");
    await requests.getByRole("button", { name: "Taleplerin konusu seçenekleri" }).press("Enter");
    const menu = requests.getByRole("dialog");
    await menu.getByRole("button", { name: "Başa doğru taşı" }).press("Enter");
    await menu.getByRole("button", { name: "Genişlet" }).press("Enter");
    await expect.poll(() => box(requests)).toContain("--x:7;");
    await expect(menu).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(focused(page)).toHaveAccessibleName("Taleplerin konusu seçenekleri");
    const fold = requests.getByRole("button", { name: "Taleplerin konusu", exact: true });
    await fold.press("Enter");
    await expect(fold).toHaveAttribute("aria-expanded", "false");
    await expect(requests.getByRole("slider")).toBeHidden();
    await requests.getByRole("button", { name: "Taleplerin konusu seçenekleri" }).press("Enter");
    await menu.getByRole("button", { name: "Gizle" }).press("Enter");
    await expect(requests).toHaveCount(0);
    await page.getByRole("button", { name: "Kutu ekle" }).press("Enter");
    await page.getByRole("button", { name: "Taleplerin konusu" }).press("Enter");
    await expect(requests).toBeVisible();
  });

  test("dar ekranda kutular alt alta iner ve sırası menüden değişir", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 800 });
    await open(page, "/hydrate/?page=overview&lang=tr");
    const [sales, requests] = [tile(page, "sales"), tile(page, "requests")];
    const top = async (one) => (await one.boundingBox()).y;
    expect(await top(sales)).toBeLessThan(await top(requests));
    await sales.getByRole("button", { name: "Satışlar seçenekleri" }).press("Enter");
    await expect(sales.getByRole("button", { name: "Genişlet" })).toHaveCount(0);
    await sales.getByRole("button", { name: "Aşağı taşı" }).press("Enter");
    await expect.poll(async () => (await top(sales)) > (await top(requests))).toBe(true);
  });
});

test.describe("hesap tablosu", () => {
  const start = async (page, lang = "tr") => {
    await open(page, `/hydrate/?page=data&lang=${lang}`);
    await page.locator("#data-1").click();
    const sheet = page.locator("#prices .tv-sheet");
    const cell = (row, column) => sheet.locator("tbody tr").nth(row).getByRole("gridcell").nth(column);
    return { sheet, cell, grid: sheet.getByRole("grid") };
  };

  test("yazınca üstüne yazar, Enter alta, Tab yana geçer, Esc geri verir", async ({ page }) => {
    const { sheet, cell } = await start(page);
    await cell(0, 1).click();
    await page.keyboard.type("99,5");
    await page.keyboard.press("Enter");
    await expect(cell(0, 1)).toHaveText("₺99,50");
    await expect(cell(1, 1)).toBeFocused();
    await page.keyboard.press("F2");
    await expect(cell(1, 1).getByRole("textbox")).toHaveValue("319,00");
    await page.keyboard.type("1");
    await page.keyboard.press("Escape");
    await expect(cell(1, 1)).toHaveText("₺319,00");
    await expect(cell(1, 1)).toBeFocused();
    await page.keyboard.press("ArrowUp");
    await expect(sheet.getByRole("status")).toHaveText("Önceki değer: ₺42,50 · Kaydedilmemiş satır: 1");
    await page.keyboard.type("5");
    await page.keyboard.press("Tab");
    await expect(cell(0, 2)).toBeFocused();
    await page.keyboard.press("ControlOrMeta+z");
    await expect(cell(0, 1)).toHaveText("₺99,50");
    await sheet.getByRole("button", { name: "Değişiklikleri bırak" }).press("Enter");
    await expect(cell(0, 1)).toHaveText("₺42,50");
  });

  test("sayı hücresine harf yazılmaz, hatanın yeri başka hücredeyken de yazar", async ({ page }) => {
    const { sheet, cell } = await start(page);
    await cell(0, 1).click();
    await page.keyboard.press("F2");
    await page.keyboard.type("fhf");
    await expect(cell(0, 1).getByRole("textbox")).toHaveValue("42,50");
    await page.keyboard.type("1,");
    await page.keyboard.press("Tab");
    await cell(1, 0).click();
    await expect(cell(0, 1)).toHaveAttribute("aria-invalid", "true");
    await expect(sheet.getByRole("status")).toContainText("Fiyat, 1: Sayıyı");
  });

  test("yarım kalan değişiklik sekme değişince durur", async ({ page }) => {
    const { cell } = await start(page);
    await cell(0, 1).click();
    await page.keyboard.type("99");
    await page.keyboard.press("Enter");
    await page.locator("#data-1").press("ArrowLeft");
    await expect(page.locator("#data-0")).toHaveAttribute("aria-selected", "true");
    await expect(cell(0, 1)).toBeHidden();
    await page.keyboard.press("ArrowRight");
    await expect(cell(0, 1)).toHaveText("₺99,00");
  });

  test("boş satır kayıt olur, hatalıyken kaydetmez, düzelince kaydeder", async ({ page }) => {
    const { sheet, cell } = await start(page);
    await expect(sheet.locator("tbody tr")).toHaveCount(4);
    await cell(3, 1).click();
    await page.keyboard.type("12");
    await page.keyboard.press("Enter");
    await expect(sheet.locator("tbody tr")).toHaveCount(5);
    const save = sheet.getByRole("button", { name: "Kaydet" });
    await save.press("Enter");
    await expect(cell(3, 0)).toBeFocused();
    await expect(cell(3, 0)).toHaveAttribute("aria-invalid", "true");
    await expect(sheet.getByRole("status")).toContainText("Bu alanı doldurun");
    await page.keyboard.type("Kova");
    await page.keyboard.press("Enter");
    await cell(0, 0).click();
    await sheet.getByRole("button", { name: "Satırı sil" }).press("Enter");
    await expect(sheet.getByRole("button", { name: "Satırı geri getir" })).toBeVisible();
    await save.press("Enter");
    await expect(sheet.locator("tbody tr")).toHaveCount(4);
    await expect(cell(2, 0)).toHaveText("Kova");
    await expect(save).toBeDisabled();
  });

  test("seçenek, tarih ve açma kapama hücresi", async ({ page }) => {
    const { cell } = await start(page);
    await cell(0, 3).dblclick();
    await expect(cell(0, 3).getByRole("combobox")).toBeFocused();
    await cell(0, 3).getByRole("option", { name: "Kutu" }).click();
    await expect(cell(0, 3)).toHaveText("Kutu");
    await page.keyboard.type("ad");
    await expect(cell(0, 3).getByRole("option")).toHaveText(["Adet"]);
    await page.keyboard.press("Enter");
    await expect(cell(0, 3)).toHaveText("Adet");
    await cell(0, 4).dblclick();
    await cell(0, 4).getByRole("button", { name: "Tarih seç" }).press("Enter");
    await cell(0, 4).getByRole("button", { name: "24 Aralık 2026" }).press("Enter");
    await expect(cell(0, 4)).toHaveText("24.12.2026");
    const on = cell(0, 5).getByRole("switch");
    await on.click();
    await expect(on).not.toBeChecked();
    await expect(cell(0, 5)).toBeFocused();
    await page.keyboard.press("Space");
    await expect(on).toBeChecked();
  });

  test("birkaç hücre seçilir, kopyalanır, yapıştırılır ve boşaltılır", async ({ page }) => {
    const { sheet, cell, grid } = await start(page);
    // Panoya izin istememek için olaylar elle verilir.
    // The events are given by hand so that no permission is asked for the clipboard.
    const board = (kind, text = "") => grid.evaluate((grid, [kind, text]) => {
      const data = new DataTransfer();
      if (text) data.setData("text/plain", text);
      const event = new ClipboardEvent(kind, {
        // Firefox içeriği ayrı alanlarla alır.
        // Firefox takes the content with separate fields.
        ...(text && { data: text, dataType: "text/plain" }),
        clipboardData: data, bubbles: true, cancelable: true,
      });
      grid.querySelector("[tabindex='0']").dispatchEvent(event);
      return event.clipboardData.getData("text/plain");
    }, [kind, text]);
    await cell(0, 1).click();
    await cell(1, 2).click({ modifiers: ["Shift"] });
    await expect(sheet.locator(".tv-chosen")).toHaveCount(4);
    expect(await board("copy")).toBe("₺42,50\t1.200\n₺319,00\t85");
    await cell(2, 0).click();
    await board("paste", "Fincan\t85,00\tçok\nTabak\t70\t40\tkoli");
    await expect(cell(2, 0)).toHaveText("Fincan");
    await expect(cell(3, 1)).toHaveText("₺70,00");
    await expect(cell(2, 2)).toHaveText("çok");
    await expect(cell(2, 2)).toHaveAttribute("aria-invalid", "true");
    await expect(sheet.getByRole("status")).toContainText("Yapıştırılamayan hücre: 1");
    await page.keyboard.press("ControlOrMeta+z");
    await expect(cell(2, 0)).toHaveText("Çaydanlık");
    await cell(0, 1).click();
    await page.keyboard.press("Shift+ArrowDown");
    await page.keyboard.press("Delete");
    await expect(cell(1, 1)).toHaveText("");
  });

  test("sağdan sola dilde sol ok sonraki hücreye geçer", async ({ page }) => {
    const { cell } = await start(page, "ar");
    await cell(0, 0).click();
    await page.keyboard.press("ArrowLeft");
    await expect(cell(0, 1)).toBeFocused();
  });
});

test.describe("dar ekranda tablo", () => {
  test.use({ viewport: { width: 390, height: 800 } });

  test("kayıtlar liste olur, sütun adı değerin yanında yazar, sıralanır ve seçilir", async ({ page }) => {
    await open(page, "/hydrate/?page=data&lang=tr");
    const customers = page.locator("#customers");
    const first = customers.locator(".tv-record").first();
    const city = first.locator("td[data-label=Şehir]");
    await expect(customers.getByRole("table")).toBeVisible();
    await expect(city).toHaveText("Ankara");
    const [name, value, edge] = await Promise.all([first.getByRole("rowheader"), city, first].map((one) => one.boundingBox()));
    expect(value.y).toBeGreaterThanOrEqual(name.y + name.height);
    expect(edge.x + edge.width).toBeLessThanOrEqual(390);
    const label = await city.evaluate((one) => getComputedStyle(one, "::before").content);
    // Firefox özniteliğin değerini değil adını söyler.
    // Firefox tells the name of the attribute, not its value.
    expect(['"Şehir"', "attr(data-label)"]).toContain(label);
    await first.getByRole("checkbox").check();
    await expect(first).toHaveClass(/tv-picked/);
  });
});

test.describe("dışa aktarma", () => {
  test("Excel dosyası tablonun adıyla iner", async ({ page }) => {
    await open(page, "/hydrate/?page=data&lang=tr");
    const customers = page.locator("#customers");
    await customers.getByRole("button", { name: "Dışa aktar" }).press("Enter");
    const waiting = page.waitForEvent("download");
    await customers.getByRole("button", { name: "Excel (.xlsx)" }).press("Enter");
    const file = await waiting;
    expect(file.suggestedFilename()).toBe("Müşteriler.xlsx");
    const bytes = readFileSync(await file.path()).toString("utf8");
    expect(bytes.startsWith("PK")).toBe(true);
    expect(bytes).toContain('<autoFilter ref="A1:E61"/>');
  });

  test("PDF için yalnız rapor yazdırılır, sonra sayfa eski hâline döner", async ({ page }) => {
    await page.addInitScript(() => { window.print = () => { window.printed = document.title; }; });
    await open(page, "/hydrate/?page=data&lang=tr");
    await page.locator("#data-1").click();
    const title = await page.title();
    const prices = page.locator("#prices");
    await prices.getByRole("button", { name: "Dışa aktar" }).press("Enter");
    await prices.getByRole("button", { name: "PDF (.pdf)" }).press("Enter");
    await expect.poll(() => page.evaluate(() => window.printed)).toBe("Fiyat listesi");
    await page.emulateMedia({ media: "print" });
    const paper = page.locator(".tv-print");
    await expect(paper.getByRole("row")).toHaveCount(4);
    await expect(paper.getByRole("row").nth(1)).toHaveText(/₺42,50.*Evet/);
    await expect(prices).toBeHidden();
    await page.evaluate(() => dispatchEvent(new Event("afterprint")));
    await expect(paper).toHaveCount(0);
    expect(await page.title()).toBe(title);
  });
});
