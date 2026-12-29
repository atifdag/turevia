// Uygulama çerçevesini ve hazır ekranları gerçek tarayıcılarda sınar.
// Tests the app frame and the ready screens in real browsers.

import { expect, focused, open, reload, root, test } from "./page.js";

const at = (page, name, rest = "lang=tr") => open(page, `/hydrate/?page=${name}&${rest}`);

test.describe("çerçeve", () => {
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

  test("menü klavyeyle gezilir, pasif satır atlanır, sağ tık yerinde açılır", async ({ page }) => {
    await at(page, "frame");
    const button = page.getByRole("button", { name: "Seçenekler" });
    await button.press("ArrowDown");
    await expect(focused(page)).toHaveText("Aç");
    await page.keyboard.press("ArrowUp");
    await expect(focused(page)).toHaveText("SilDelete");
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

  test("sekme oklarla değişir, hakkında bölümü sürümü ve lisansı gösterir", async ({ page }) => {
    await at(page, "settings", "lang=ar");
    await page.getByRole("tab", { name: "عام" }).focus();
    await page.keyboard.press("ArrowLeft");
    await expect(page.getByRole("tab", { name: "حول" })).toBeFocused();
    const panel = page.getByRole("tabpanel");
    await expect(panel).toContainText("0.1.0");
    await panel.getByText("Turevia, MIT").click();
    await expect(panel.locator("pre")).toBeVisible();
  });
});

test.describe("yavaş bağlantı", () => {
  const speed = (page, name) => page.getByRole("radio", { name }).check();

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

  test("sayfanın gelen bölümü ötekini beklemez", async ({ page }) => {
    await at(page, "loads");
    await page.locator("#loads-1").click();
    await expect(page.getByText("Müşteri bilgileri getiriliyor")).toBeVisible();
    await expect(page.locator(".tv-details")).toBeVisible({ timeout: 8000 });
    await expect(page.getByText("Son işlemler getiriliyor")).toBeVisible();
    await expect(page.getByText("siparişi onayladı")).toBeVisible({ timeout: 8000 });
  });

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

test.describe("dar ekranda çerçeve", () => {
  test.use({ viewport: { width: 390, height: 760 } });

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

  test("parola yenileme adresin kayıtlı olduğunu söylemez", async ({ page }) => {
    await at(page, "reset");
    await page.getByLabel("E-posta").fill("ada@example.com");
    await page.getByRole("button", { name: "Bağlantı gönder" }).press("Enter");
    await expect(page.getByText("Bu adres kayıtlıysa bağlantı gönderildi.")).toBeVisible();
  });

  test("açılış ekranı ilerler, olmazsa yeniden dener ve uygulamayı açar", async ({ page }) => {
    await at(page, "splash");
    await expect(page.getByRole("alert")).toHaveText("Bağlantı kurulamadı.");
    await page.getByRole("button", { name: "Yeniden dene" }).press("Enter");
    await expect(page.locator("h1")).toHaveText("Özet panosu");
  });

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

  test("tanıtım sayfası her görünümde koyudur ve kayda götürür", async ({ page }) => {
    await at(page, "welcome", "lang=tr&look=light");
    const ground = page.locator(".tv-welcome-first");
    await expect(ground).toHaveCSS("color-scheme", "dark");
    await page.getByRole("link", { name: "Ücretsiz deneyin" }).click();
    await expect(page.locator("h1")).toHaveText("Kayıt ol");
  });
});
