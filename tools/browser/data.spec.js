// Veri parçalarını gerçek tarayıcılarda sınar.
// Tests the data parts in real browsers.

import { readFileSync } from "node:fs";

import { expect, focused, open, reload, test } from "./page.js";

test.describe("değişiklikler ve ayarlar", () => {
  const show = async (page, name) => {
    await open(page, "/hydrate/?page=data&lang=tr");
    await page.getByRole("tab", { name }).click();
  };

  // Neyi: izin sunucudan bölüm bölüm gelmesi ve işe göre süzülmesi. Niçin: aranamayan listede duran arama
  // kutusu hep boş sonuç verir; gelmeyen bölüm ise eski kayıtları gizler. Nasıl: eskiler düğmeyle istenir,
  // sonra yalnız silinenler seçilir ve süzgeç temizlenir.
  // What: the record of changes comes from the server part by part and is filtered by action. Why: a search
  // box in a list that cannot be searched always gives nothing, and a part that does not come hides the old
  // records. How: the older ones are asked for with the button, then only the deleted ones are chosen and
  // the filter is cleared.
  test("iz bölüm bölüm gelir ve işe göre süzülür", async ({ page }) => {
    await show(page, "Değişiklikler");
    const records = page.locator(".tv-history .tv-timeline li");
    await expect(records).toHaveCount(25);
    await expect(page.locator(".tv-history").getByRole("searchbox")).toHaveCount(0);
    await expect(page.locator(".tv-history h3").first()).toHaveText("Bugün");
    await page.getByRole("button", { name: "Daha fazla göster" }).click();
    await expect(records).toHaveCount(50);
    await page.getByRole("button", { name: "Filtre ekle" }).click();
    await page.locator(".tv-window").getByRole("button", { name: "İşlem" }).click();
    await page.getByRole("checkbox", { name: "Silme" }).check();
    await expect(records).toHaveCount(25);
    await expect(records.filter({ hasText: "kaydı sildi" })).toHaveCount(25);
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: "Temizle", exact: true }).click();
    await expect(records.filter({ hasText: "kaydı değiştirdi" }).first()).toBeVisible();
  });

  // Neyi: değerin nereden geldiği, varsayılana dönüş ve kurumlara sınır. Niçin: yönetici neyin kendi değeri
  // olduğunu göremezse yanlış ayarı değiştirir; düğme kalkınca odak da kaybolursa klavyeyle gezen kişi
  // sayfanın başına düşer. Nasıl: vade kaydedilir, klavyeyle geri bırakılır, sonra pencerede sınır çizilir.
  // What: where the value comes from, going back to the default and a limit for the tenants. Why: an
  // administrator who cannot see which values are their own changes the wrong setting; if the focus is lost
  // when the button goes away, someone using the keyboard falls to the top of the page. How: the due days
  // are saved, let go of with the keyboard, and then a limit is set in the window.
  test("ayarın kaynağı yazar, değeri bırakılır ve sınırı çizilir", async ({ page }) => {
    await show(page, "Kurum ayarları");
    const line = page.locator(".tv-setting-line").first();
    const due = line.getByRole("textbox", { name: "Vade günü" });
    await due.fill("400");
    await page.getByRole("button", { name: "Kaydet" }).click();
    await expect(due).toHaveAttribute("aria-invalid", "true");
    await due.fill("45");
    await page.getByRole("button", { name: "Kaydet" }).click();
    await expect(line.locator(".tv-setting-foot small")).toHaveText("Sistemin değeri");
    await line.getByRole("button", { name: "Varsayılana dön" }).press("Enter");
    await expect(line.locator(".tv-setting-foot small")).toHaveText("Varsayılan değer");
    await expect(due).toHaveValue("30");
    await expect(due).toBeFocused();

    await line.getByRole("button", { name: "Kurumlar için sınır" }).click();
    const window = page.getByRole("dialog", { name: "Kurumlar için sınır: Vade günü" });
    await window.getByRole("textbox", { name: "En az" }).fill("10");
    await window.getByRole("textbox", { name: "En çok" }).fill("60");
    await window.getByRole("button", { name: "Kaydet" }).click();
    await expect(window).toBeHidden();
    await expect(line.locator(".tv-setting-foot small")).toHaveText("Varsayılan değer · Kurumlarda 10 ile 60 arası");
  });
});

test.describe("tablo", () => {
  const table = (page) => page.getByRole("table", { name: "Müşteriler" });
  const names = (page) => table(page).locator("tbody th");
  const heading = (page, name) => table(page).getByRole("columnheader", { name });

  // Neyi: kaydın pencerede eklenip düzenlenmesi. Niçin: yanlış basılan Esc doldurulan formu
  // sormadan silmemelidir. Nasıl: eksik form gönderilir, tamamlanır, sonra düzenleme yarıda
  // bırakılıp vazgeçilir.
  // What: a record is added and edited in a window. Why: a mistaken Escape must not throw away a
  // filled form without asking. How: an incomplete form is sent, completed, then an edit is left
  // halfway and kept.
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

  // Neyi: başlıkla sıralama ve sayfa geçişi. Niçin: sıra yalnız görünen sayfaya uygulanırsa
  // kullanıcı yanlış kaydı ilk sanır. Nasıl: bir ve iki sütunla sıralanır, son sayfaya gidilir,
  // satır sayısı değiştirilir.
  // What: sorting by a heading and moving through pages. Why: if only the page on the screen were
  // sorted, the user would take a wrong record for the first. How: rows are sorted by one and two
  // columns, the last page is opened and the number of rows is changed.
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

  // Neyi: aramanın ve filtrelerin klavyeyle kullanılması. Niçin: filtre kapanınca odak kaybolursa
  // klavye kullanan sayfanın başına döner. Nasıl: büyük harfle aranır, filtre eklenir, sonuçsuz
  // arama temizlenir, sayı sınırı verilir.
  // What: the search and the filters are used by keyboard. Why: if the focus were lost when a
  // filter closes, a keyboard user would go back to the top of the page. How: a search in capitals,
  // an added filter, a search without results that is cleared and a number limit are tried.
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

  // Neyi: satır seçiminin aralıkla yapılması ve sayfa değişince kalması. Niçin: seçim sessizce
  // kaybolursa toplu iş eksik kayıtlara uygulanır. Nasıl: Shift ile dört satır, sonra bütün sayfa
  // seçilir ve sonraki sayfaya geçilir.
  // What: rows are chosen as a range and stay chosen on another page. Why: if the choice were lost
  // silently, work on many records would miss some. How: four rows are chosen with Shift, then the
  // whole page, and the next page is opened.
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

  // Neyi: sütun ayarlarının yapılması ve sayfa yenilenince kalması. Niçin: kullanıcı düzenini her
  // açılışta yeniden kurmamalıdır. Nasıl: sütunlar menüden ve klavyeyle değiştirilir, sayfa
  // yenilenip sıra ve genişlik okunur.
  // What: columns are set and stay after a reload. Why: the user must not build the same layout at
  // every start. How: columns are changed from the menu and by keyboard, the page is reloaded and
  // the order and width are read.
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

  // Neyi: satırın taşınması ve silinmeden önce sorulması. Niçin: soruda odak Sil düğmesinde olsaydı
  // alışkanlıkla basılan Enter kaydı silerdi. Nasıl: satır okla ve sürüklenerek taşınır; silme bir
  // kez vazgeçilip bir kez onaylanır.
  // What: a row is moved, and deleting asks first. Why: if the question put the focus on Delete,
  // Enter pressed out of habit would delete the record. How: a row is moved by arrow and by
  // dragging; deleting is given up once and confirmed once.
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
  // Neyi: grafiğin klavyeyle, fareyle ve tablo olarak okunması. Niçin: değerler yalnız farenin
  // altında çıkarsa grafiği herkes okuyamaz. Nasıl: sütunların boyu ölçülür, oklarla aylar gezilir,
  // halkada durulur ve tablo açılır.
  // What: a chart is read by keyboard, by mouse and as a table. Why: if the values came only under
  // the mouse, not everybody could read the chart. How: the columns are measured, the months are
  // walked with the arrows, the ring is hovered and the table is opened.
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

  // Neyi: Arapçada grafiğin sağdan başlaması ve okların yönü. Niçin: yalnız yazılar çevrilirse
  // aylar ters sırada okunur. Nasıl: sol oka basılır, seçilenin sola geçtiğine bakılır.
  // What: in Arabic a chart starts from the right, and the side of the arrows. Why: if only the
  // texts were turned, the months would be read in the wrong order. How: the left arrow is pressed
  // and the chosen one must move to the left.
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
  // Neyi: ağacın oklarla gezilmesi, dalın açılınca yüklenmesi ve konum yolunun uyması. Niçin: ağaç
  // ile yol ayrı yeri gösterirse kullanıcı nerede olduğunu bilemez. Nasıl: dallar klavyeyle
  // kapatılıp açılır, satır seçilir ve yoldan geri dönülür.
  // What: a tree is walked with the arrows, a branch loads when opened and the path follows. Why:
  // if the tree and the path showed different places, the user would not know where they are. How:
  // branches are closed and opened by keyboard, a row is chosen and the path is used to go back.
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

  // Neyi: dar ekranda yolun ara adımlarının menüye girmesi. Niçin: sığmayan yol bulunulan yeri
  // ekranın dışına iter. Nasıl: telefon genişliğinde menü klavyeyle açılır ve ara bir adım seçilir.
  // What: on a narrow screen the middle steps of the path go into a menu. Why: a path that does not
  // fit pushes the present place off the screen. How: at phone width the menu is opened by keyboard
  // and a middle step is chosen.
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

  // Neyi: pano kutusunun fareyle taşınması ve kenarından boyutlanması. Niçin: imleçten kopan veya
  // karşı kenarı kayan kutu istenen yere konamaz. Nasıl: kutu tutulur, Esc ile bırakılır, taşınır,
  // iki kenarından çekilir ve sayfa yeniden açılır.
  // What: a box of the board is moved with the mouse and resized from its edges. Why: a box that
  // leaves the pointer, or whose opposite edge moves, cannot be put where it is wanted. How: the
  // box is held, let go with Escape, moved, pulled from two edges, and the page is opened again.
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

  // Neyi: pano kutusunun menüden yönetilmesi. Niçin: fare kullanmayan için tek yol budur; menü her
  // adımda kapanırsa iş uzar. Nasıl: kutu klavyeyle taşınır, genişletilir, kapatılır, gizlenir ve
  // geri eklenir.
  // What: a box of the board is managed from its menu. Why: it is the only way without a mouse, and
  // a menu that closed at every step would make it long. How: the box is moved, widened, folded,
  // hidden and added again by keyboard.
  test("menüyle taşınır, gizlenir, geri eklenir, başlığından kapanır", async ({ page }) => {
    await open(page, "/hydrate/?page=overview&lang=tr");
    const requests = tile(page, "requests");
    await requests.getByRole("button", { name: "Taleplerin konusu seçenekleri" }).press("Enter");
    const menu = requests.getByRole("dialog");
    // Açılan menü odağı ilk işe götürür; o an beklenmeden basılan tuş kaybolur.
    // The menu takes the focus to its first item when it opens; a key pressed before that is lost.
    await expect(focused(page)).toHaveAccessibleName("Yukarı taşı");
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
    await expect(focused(page)).toHaveAccessibleName("Yukarı taşı");
    await menu.getByRole("button", { name: "Gizle" }).press("Enter");
    await expect(requests).toHaveCount(0);
    await page.getByRole("button", { name: "Kutu ekle" }).press("Enter");
    await page.getByRole("button", { name: "Taleplerin konusu" }).press("Enter");
    await expect(requests).toBeVisible();
  });

  // Neyi: dar ekranda kutuların alt alta inmesi. Niçin: tek sütunda genişletmek bir işe yaramaz,
  // menüde durursa kullanıcıyı şaşırtır. Nasıl: telefon genişliğinde menüye bakılır ve kutu aşağı
  // taşınır.
  // What: boxes stand one below another on a narrow screen. Why: widening does nothing in a single
  // column and would confuse the user in the menu. How: at phone width the menu is read and a box
  // is moved down.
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

  // Neyi: hesap tablosunun tuşları. Niçin: Excel'e alışan kullanıcı aynı tuşların aynı işi
  // yapmasını bekler. Nasıl: yazma, F2, Enter, Tab, Esc ve geri alma sırayla denenir; değer ve odak
  // okunur.
  // What: the keys of the sheet. Why: a user who knows Excel expects the same keys to do the same
  // work. How: typing, F2, Enter, Tab, Escape and undo are tried in turn, and the value and the
  // focus are read.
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

  // Neyi: sayı hücresinin harfi almaması ve hatanın yerinin yazması. Niçin: kullanıcı başka hücreye
  // geçince hatanın nerede kaldığını bilmelidir. Nasıl: harf yazılır, sonra yarım sayı bırakılıp
  // başka hücreye geçilir.
  // What: a number cell takes no letters and the place of an error is written. Why: after moving to
  // another cell the user must still know where the error is. How: letters are typed, then an
  // unfinished number is left and another cell is opened.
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

  // Neyi: kaydedilmemiş değişikliğin sekme değişince durması. Niçin: başka sekmeye bakmak yapılan
  // işi silmemelidir. Nasıl: hücre değiştirilir, klavyeyle öteki sekmeye gidilip dönülür.
  // What: an unsaved change stays when the tab changes. Why: looking at another tab must not throw
  // the work away. How: a cell is changed and the other tab is opened and left by keyboard.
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

  // Neyi: sondaki satırın kayıt olması ve hatalıyken kaydedilmemesi. Niçin: eksik kayıt sunucuya
  // gitmemeli, kullanıcı da eksiğin yerini aramamalıdır. Nasıl: yalnız fiyat yazılıp kaydedilir,
  // odağın boş ada gittiğine bakılır, düzeltilip yeniden kaydedilir.
  // What: the last row becomes a record and is not saved while wrong. Why: an incomplete record
  // must not reach the server, and the user must not search for what is missing. How: only a price
  // is written and saved, the focus must go to the empty name, then it is corrected and saved
  // again.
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

  // Neyi: liste, takvim ve anahtar olan hücreler. Niçin: bu parçalar kendi tuşlarını da dinler;
  // tablo ile çakışırsa seçim kaybolur. Nasıl: her biri fareyle ve klavyeyle değiştirilir,
  // hücredeki yazı ve odak okunur.
  // What: cells with a list, a calendar and a switch. Why: these parts listen to keys of their own,
  // and a clash with the sheet would lose the choice. How: each is changed by mouse and keyboard,
  // and the text and the focus of the cell are read.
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

  // Neyi: birkaç hücrenin kopyalanıp yapıştırılması. Niçin: Excel'den gelen okunmaz değer sessizce
  // atılırsa kullanıcı eksiği fark etmez. Nasıl: hücreler kopyalanır, biri yanlış dört sütunluk
  // değer yapıştırılır, geri alınır ve hücreler boşaltılır.
  // What: several cells are copied and pasted. Why: if a value from Excel that cannot be read were
  // dropped silently, the user would not notice. How: cells are copied, four columns with one wrong
  // value are pasted and undone, and cells are emptied.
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

  // Neyi: Arapçada sol okun sonraki hücreye geçmesi. Niçin: ok ekrandaki yönün tersine giderse
  // kullanıcı yanlış hücreye yazar. Nasıl: ilk hücrede sol oka basılır.
  // What: in Arabic the left arrow goes to the next cell. Why: if the arrow went against the
  // direction on the screen, the user would write in a wrong cell. How: the left arrow is pressed
  // in the first cell.
  test("sağdan sola dilde sol ok sonraki hücreye geçer", async ({ page }) => {
    const { cell } = await start(page, "ar");
    await cell(0, 0).click();
    await page.keyboard.press("ArrowLeft");
    await expect(cell(0, 1)).toBeFocused();
  });
});

test.describe("dar ekranda tablo", () => {
  test.use({ viewport: { width: 390, height: 800 } });

  // Neyi: dar ekranda tablonun listeye dönmesi. Niçin: başlık satırı kalkınca değerin neye ait
  // olduğu ancak yanındaki addan anlaşılır. Nasıl: telefon genişliğinde yerler ölçülür, etiket
  // okunur ve satır seçilir.
  // What: the table becomes a list on a narrow screen. Why: without the heading row only the name
  // next to a value tells what it is. How: at phone width the places are measured, the label is
  // read and a row is chosen.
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
  // Neyi: Excel dosyasının inmesi. Niçin: dosya tarayıcıda kurulur; adı veya içeriği bozuksa
  // kullanıcı ancak açınca anlar. Nasıl: dosya indirilir, adı, türü ve bütün satırları kapsadığı
  // okunur.
  // What: the Excel file is downloaded. Why: the file is built in the browser, and the user would
  // learn of a broken name or content only on opening it. How: the file is downloaded and its name,
  // its kind and the range of all the rows are read.
  test("Excel dosyası tablonun adıyla iner", async ({ page }) => {
    await open(page, "/hydrate/?page=data&lang=tr");
    const customers = page.locator("#customers");
    await customers.getByRole("button", { name: "Dışa aktar" }).press("Enter");
    const waiting = page.waitForEvent("download");
    await customers.getByRole("button", { name: "Excel dosyası (.xlsx)" }).press("Enter");
    const file = await waiting;
    // macOS dosya adındaki “ü” harfini iki parça yazar.
    // macOS writes a letter with an accent in a file name in two parts.
    expect(file.suggestedFilename().normalize("NFC")).toBe("Müşteriler.xlsx");
    const bytes = readFileSync(await file.path()).toString("utf8");
    expect(bytes.startsWith("PK")).toBe(true);
    expect(bytes).toContain('<autoFilter ref="A1:E61"/>');
  });

  // Neyi: PDF için yalnız raporun yazdırılması. Niçin: menüler kâğıda çıkmamalı, yazdırma bitince
  // de sayfa bozuk kalmamalıdır. Nasıl: yazdırma penceresinin yerine bir işlev konur, kâğıttaki ve
  // sonraki sayfa okunur.
  // What: only the report is printed for a PDF. Why: menus must not reach the paper and the page
  // must not stay broken after printing. How: a function stands in for the print window, and the
  // page on paper and the one after it are read.
  test("PDF için yalnız rapor yazdırılır, sonra sayfa eski hâline döner", async ({ page }) => {
    await page.addInitScript(() => { window.print = () => { window.printed = document.title; }; });
    await open(page, "/hydrate/?page=data&lang=tr");
    await page.locator("#data-1").click();
    const title = await page.title();
    const prices = page.locator("#prices");
    await prices.getByRole("button", { name: "Dışa aktar" }).press("Enter");
    await prices.getByRole("button", { name: "PDF belgesi (.pdf)" }).press("Enter");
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
