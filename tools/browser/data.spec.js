// Veri parçalarını gerçek tarayıcılarda sınar.
// Tests the data parts in real browsers.

import { expect, focused, open, test } from "./page.js";

test.describe("tablo", () => {
  const table = (page) => page.getByRole("table", { name: "Müşteriler" });
  const names = (page) => table(page).locator("tbody th");
  const heading = (page, name) => table(page).getByRole("columnheader", { name });

  test("başlık sıralar, Shift ikinci sütunu ekler, sayfa ve satır sayısı değişir", async ({ page }) => {
    await open(page, "/hydrate/?lang=tr");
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
    await open(page, "/hydrate/?lang=tr");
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
    await open(page, "/hydrate/?lang=tr");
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
    await open(page, "/hydrate/?lang=tr");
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
    await page.reload();
    await expect(heads).toHaveText(["Ad soyad", "Sipariş", "Tutar", "Durum", "Kayıt tarihi"]);
    expect(Math.abs((await width()) - wide)).toBeLessThan(3);
  });

  test("satır klavyeyle ve fareyle taşınır, satır düğmesi siler", async ({ page }) => {
    await open(page, "/hydrate/?lang=tr");
    const first = () => names(page).first();
    await page.getByRole("button", { name: "Taşı: Defne Aydan" }).focus();
    await page.keyboard.press("ArrowUp");
    await expect(first()).toHaveText("Defne Aydan");
    await expect(page.getByRole("button", { name: "Taşı: Defne Aydan" })).toBeFocused();
    await page.getByRole("button", { name: "Taşı: Ekin Kaya" }).dragTo(first());
    await expect(first()).toHaveText("Ekin Kaya");
    await first().hover();
    await page.getByRole("button", { name: "Sil: Ekin Kaya" }).click();
    await expect(first()).toHaveText("Defne Aydan");
    await first().getByRole("button").click();
    await expect(page.locator(".tv-notice")).toContainText("Açılan kayıt: Defne Aydan");
  });
});
