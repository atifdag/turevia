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
    const menu = page.getByRole("navigation", { name: "Gezinme paneli" });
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
  // panel kendi düğmesiyle inceltilir, sayfa yenilenir ve panel üst çubuktan gizlenir.
  // What: the navigation menu is used. Why: the back button of the browser, the search and the slim
  // menu look at the same place, and if one goes wrong the marked row is wrong. How: a page is
  // opened and left, a search is made, the pane is shrunk with its own button, the page is reloaded
  // and the pane is hidden from the title bar.
  test("menüden gidilir, geri dönülür, menüde aranır ve hâli hatırlanır", async ({ page }) => {
    await at(page, "overview");
    const menu = page.getByRole("navigation", { name: "Gezinme paneli" });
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

    await page.getByRole("button", { name: "Gezinme panelini incelt" }).press("Enter");
    await expect(page.getByRole("button", { name: "Gezinme panelini genişlet" })).toBeFocused();
    await expect(menu.getByRole("searchbox")).toHaveCount(0);
    await components.press("Enter");
    await expect(focused(page)).toHaveText("Parçalar");
    await page.keyboard.press("Escape");
    await expect(components).toBeFocused();
    await reload(page);
    await expect(page.locator(".tv-navigation-strip")).toHaveCount(1);
    await page.getByRole("button", { name: "Gezinme panelini gizle" }).press("Enter");
    await expect(menu).toBeHidden();
  });

  // Neyi: üç panelin aynı hareketleri tanıması. Niçin: biri başka davranırsa kullanıcı her paneli
  // ayrı öğrenir. Nasıl: her panel kısayoluyla gizlenip açılır, inceltilip genişletilir; kenarından
  // büyütülür, içeri çekilerek kapatılır, fare bırakılmadan geri açılır ve çift tıkla ilk boyutuna
  // döndürülür.
  // What: the three panes knowing the same moves. Why: if one behaves differently the user has to
  // learn each pane. How: every pane is hidden and shown with its shortcut, shrunk and widened; it is
  // grown by its edge, closed by pulling it in, opened again before the mouse is let go and brought
  // back to its first size with a double click.
  test("üç panel aynı biçimde gizlenir, incelir, sürüklenir ve geri açılır", async ({ page }) => {
    await page.setViewportSize({ width: 1400, height: 900 });
    await at(page, "data");
    // Örnek iki paneli kapalı başlatır.
    // The example starts the two panes closed.
    for (const keys of ["ControlOrMeta+Alt+b", "ControlOrMeta+j"]) await page.keyboard.press(keys);
    for (const [region, name, keys, size, strip, grow] of [
      ["navigation", "Gezinme panelini", "ControlOrMeta+b", 264, 60, [1, 0]],
      ["details", "Ayrıntı panelini", "ControlOrMeta+Alt+b", 300, 52, [-1, 0]],
      ["bottom", "Alt paneli", "ControlOrMeta+j", 168, 52, [0, -1]],
    ]) {
      const pane = page.locator(`[data-region=${region}]`);
      const button = (act) => page.getByRole("button", { name: `${name} ${act}` });
      await page.keyboard.press(keys);
      await expect(pane).toBeHidden();
      await button("göster").click();
      await expect(pane).toBeVisible();
      await button("incelt").press("Enter");
      await button("genişlet").press("Enter");
      await expect(button("incelt")).toBeFocused();
      const edge = page.locator(`:has(> [data-region=${region}]) > [role=separator]`);
      await expect(edge).toHaveAttribute("aria-valuenow", `${size}`);
      // Kayma bitince kenar yerindedir.
      // The edge is in its place when the sliding ends.
      await expect(page.locator(".tv-gliding")).toHaveCount(0);
      const place = await edge.boundingBox();
      const [x, y] = [place.x + place.width / 2, place.y + Math.min(place.height / 2, 200)];
      const pull = (by) => page.mouse.move(x + grow[0] * by, y + grow[1] * by, { steps: 3 });
      await page.mouse.move(x, y);
      await page.mouse.down();
      await pull(40);
      await expect(edge).toHaveAttribute("aria-valuenow", `${size + 40}`);
      await pull(strip - size);
      await expect(button("genişlet")).toBeVisible();
      // Fare pencerenin içinde kalır; dışarıdakini sınanan her tarayıcı bildirmez.
      // The mouse stays inside the window; not every tested browser reports one outside.
      await pull(10 - size);
      await expect(pane).toBeHidden();
      await pull(20);
      await expect(edge).toHaveAttribute("aria-valuenow", `${size + 20}`);
      await page.mouse.up();
      await edge.dblclick();
      await expect(edge).toHaveAttribute("aria-valuenow", `${size}`);
    }
  });

  // Neyi: üst çubuktakilerin alttaki bölgelere hizalanması ve yer daralınca davranışı. Niçin: çubuk
  // kendi başına dizilirse dağınık görünür; daralan ekranda bir düğme kaybolur veya ötekinin üstüne
  // binerse kullanıcı o işe ulaşamaz. Nasıl: geniş ekranda kurum menüsü sayfa başlığıyla, arama
  // çalışma alanının ortasıyla iki yönde karşılaştırılır; sonra ekran adım adım daraltılır ve her
  // adımda düğmelerin tek satırda, ekranın içinde ve birbirinden ayrı durduğu, sayfanın yana
  // kaymadığı ölçülür.
  // What: what is in the top bar being aligned to the regions below, and how it behaves when the
  // room shrinks. Why: a bar laid out on its own looks scattered; if a button is lost or goes over
  // another one on a screen getting narrower the user cannot reach that action. How: on a wide
  // screen the organization menu is compared with the page heading and the search with the middle of
  // the workspace, in both directions; then the screen is made narrower step by step and at each
  // step the buttons are measured to be in one row, inside the screen and apart from each other,
  // and the page not to scroll sideways.
  test("üst çubuk bölgelere hizalanır, daralınca düğmeleri kalır", async ({ page }) => {
    const box = (selector) => page.locator(selector).first().boundingBox();
    for (const lang of ["tr", "ar"]) {
      await page.setViewportSize({ width: 1600, height: 700 });
      await at(page, "data", `lang=${lang}`);
      await expect(page.locator(".tv-pane-tools button")).toHaveCount(2);
      const [menu, title] = [await box(".tv-switcher"), await box("h1")];
      const start = ({ x, width }) => (lang === "ar" ? x + width : x);
      expect(Math.abs(start(menu) - start(title))).toBeLessThan(2);
      const [search, area] = [await box(".tv-command-trigger"), await box("main")];
      expect(Math.abs(search.x + search.width / 2 - area.x - area.width / 2)).toBeLessThan(2);
    }
    for (const width of [1400, 1130, 1000, 900, 880, 760, 645, 560, 420, 360]) {
      await page.setViewportSize({ width, height: 700 });
      await expect(async () => {
        const boxes = await page.locator(".tv-top button:visible").evaluateAll((all) =>
          all
            .filter((one) => !one.closest(".tv-popup"))
            .map((one) => one.getBoundingClientRect().toJSON())
            .sort((a, b) => a.left - b.left),
        );
        expect(boxes.length, `${width}`).toBeGreaterThanOrEqual(6);
        const wide = await page.evaluate(() => document.documentElement.scrollWidth);
        expect(wide, `${width}`).toBeLessThanOrEqual(width);
        expect(boxes[0].left).toBeGreaterThanOrEqual(0);
        expect(boxes.at(-1).right).toBeLessThanOrEqual(width);
        for (const [at, one] of boxes.entries()) {
          expect(one.bottom).toBeLessThanOrEqual(64);
          if (at > 0) expect(one.left, `${width}`).toBeGreaterThanOrEqual(boxes[at - 1].right - 0.5);
        }
      }).toPass({ timeout: 3000 });
    }
  });

  // Neyi: uygulamanın üst çubuğa eklediği rozet ve simgeli düğmeyle çubuğun telefonda tek satırda
  // kalması. Niçin: ikinci satıra inen çubuk sayfadan yer alır, rozet düğmeye yapışınca ikisi tek
  // parça gibi okunur. Nasıl: çubuğa örnek rozet ve düğme konur; çubuğun yüksekliği, aradaki boşluk
  // ve yazısı gizlenen düğmenin adı okunur.
  // What: the bar staying in one row on a phone with a badge and a button with an icon added to it by
  // the app. Why: a bar that goes down to a second row takes room from the page, and a badge stuck to
  // the button reads as one part with it. How: a sample badge and button are put in the bar; its
  // height, the gap between them and the name of the button whose text is hidden are read.
  test("uygulamanın rozeti ve simgeli düğmesi telefonda çubuğu bölmez", async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 812 });
    await at(page, "parts");
    await page.evaluate(() => {
      const tools = document.querySelector(".tv-top-end > .tv-tools:not(.tv-pane-tools)");
      document.querySelector(".tv-switcher").remove();
      tools.firstElementChild.remove();
      const badge = document.querySelector(".tv-badge").cloneNode();
      badge.textContent = "Kilit açık";
      const button = [...document.querySelectorAll("main .tv-button")].find((one) => one.querySelector(".tv-icon"));
      const own = button.cloneNode(true);
      own.querySelector("span[dir]").textContent = "Kilidi kapat";
      tools.prepend(badge, own);
    });
    const own = page.locator(".tv-top").getByRole("button", { name: "Kilidi kapat" });
    const [bar, button] = [await page.locator(".tv-top").boundingBox(), await own.boundingBox()];
    const badge = await page.locator(".tv-top .tv-badge").boundingBox();
    expect(bar.height).toBeLessThanOrEqual(65);
    expect(button.width).toBeLessThan(60);
    expect(button.x - badge.x - badge.width).toBeGreaterThanOrEqual(4);
  });

  // Neyi: panellerin komut aramasından bulunması ve hâlinin hatırlanması. Niçin: üst çubuktaki
  // düğmeyi bilmeyen kullanıcı paneli yazarak bulur; her açılışta yeniden açmak bıktırır. Nasıl:
  // alt panel aramayla açılır, sayfa yenilenir ve yine açık olduğuna bakılır.
  // What: the panes being found in the command search and their state being remembered. Why: a user
  // who does not know the button in the title bar finds the pane by typing, and opening it again
  // at every visit is tiresome. How: the bottom pane is opened through the search, the page is
  // reloaded and the pane is seen to be open still.
  test("alt panel aramadan açılır, yenilenince açık kalır", async ({ page }) => {
    await page.setViewportSize({ width: 1400, height: 900 });
    await at(page, "data");
    const bottom = page.locator("[data-region=bottom]");
    await expect(bottom).toBeHidden();
    await page.keyboard.press("ControlOrMeta+k");
    await page.keyboard.type("alt panel");
    await page.keyboard.press("Enter");
    await expect(bottom).toBeVisible();
    await reload(page);
    await expect(page.getByRole("button", { name: "Alt paneli gizle" })).toBeVisible();
    await expect(bottom).toBeVisible();
  });

  // Neyi: panelin içinin sayfayı izlemesi ve klavyenin durduğu satırın görünmesi. Niçin: panel eski
  // kaydı gösterirse kullanıcı yanlış kayda bakar; satır alt panelin arkasında kalırsa nerede
  // olduğunu göremez. Nasıl: iki kayıt sırayla seçilir ve panelde okunur, son satıra odaklanılıp
  // yeri alt panelle karşılaştırılır.
  // What: the inside of the pane follows the page, and the row the keyboard is on is seen. Why: if
  // the pane shows an old record the user looks at the wrong one, and with the row behind the bottom
  // pane the user cannot see where they are. How: two records are chosen one after the other and read
  // in the pane, then the last row is focused and its place is compared with the bottom pane.
  test("ayrıntı paneli seçimi izler, odaktaki satır alt panelin arkasında kalmaz", async ({ page }) => {
    await page.setViewportSize({ width: 1400, height: 700 });
    await at(page, "data");
    for (const keys of ["ControlOrMeta+Alt+b", "ControlOrMeta+j"]) await page.keyboard.press(keys);
    const details = page.locator("[data-region=details]");
    const pick = (name) => page.getByRole("checkbox", { name: `Seç: ${name}` });
    await pick("Arda Acar").press("Space");
    await expect(details).toContainText("Arda Acar");
    await pick("Arda Acar").press("Space");
    await pick("Defne Aydan").press("Space");
    await expect(details).toContainText("Defne Aydan");
    await expect(page.locator(".tv-gliding")).toHaveCount(0);
    await page.evaluate(() => scrollTo(0, 0));
    const last = page.getByRole("checkbox", { name: /^Seç: / }).last();
    await last.focus();
    const [row, pane] = [await last.boundingBox(), await page.locator("[data-region=bottom]").boundingBox()];
    expect(row.y + row.height).toBeLessThanOrEqual(pane.y);
  });

  // Neyi: orta genişlikte panellerin yeri. Niçin: iki yan panel birden tam açık kalırsa tablo
  // okunmaz. Nasıl: gezinme panelinin kendiliğinden inceldiğine, genişletilince sayfanın üstünde
  // açıldığına ve ayrıntı paneli gizlenince yerine döndüğüne bakılır.
  // What: the places of the panes at medium width. Why: if both side panes stay fully open the
  // table cannot be read. How: the navigation pane is seen to get thin by itself, to open over the
  // page when widened and to come back when the details pane is hidden.
  test("orta ende gezinme paneli incelir, genişleyince sayfanın üstünde açılır", async ({ page }) => {
    await page.setViewportSize({ width: 1000, height: 800 });
    await at(page, "data");
    const app = page.locator(".tv-app");
    await page.keyboard.press("ControlOrMeta+Alt+b");
    await expect(app).toHaveClass(/tv-navigation-strip/);
    await page.getByRole("button", { name: "Gezinme panelini genişlet" }).press("Enter");
    await expect(app).toHaveClass(/tv-navigation-over/);
    await expect(page.locator("main")).toHaveAttribute("inert", "");
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: "Ayrıntı panelini gizle" }).press("Enter");
    await expect(app).toHaveClass(/tv-navigation-open/);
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
    const menu = page.getByRole("navigation", { name: "Gezinme paneli" });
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

  // Neyi: hesap menüsündeki ad. Niçin: başlık satır gibi davranırsa klavye boşa basar, bölümün adı
  // okunmazsa hangi hesap olduğu bilinmez. Nasıl: menü açılır, odağın ilk satırda olduğuna ve yukarı
  // okun başlığı atladığına bakılır.
  // What: the name in the account menu. Why: if the heading acts like a row the keyboard presses for
  // nothing, and if the name of the section is not read it is not known which account it is. How: the
  // menu is opened; the focus must be on the first row and the up arrow must skip the heading.
  test("hesap menüsünün başlığı okunur ama basılmaz", async ({ page }) => {
    await at(page, "frame");
    await page.getByRole("button", { name: "Ada Brook" }).press("ArrowDown");
    const section = page.getByRole("menu").getByRole("group", { name: "Ada Brook, ada@example.com" });
    await expect(section.getByRole("menuitem")).toHaveCount(3);
    await expect(focused(page)).toHaveText("Profil");
    await page.keyboard.press("ArrowUp");
    await expect(focused(page)).toHaveText("Çıkış yap");
  });

  // Neyi: “sayfaya geç” bağlantısı ve geniş amblem. Niçin: yolunu adresin sonunda taşıyan uygulamada
  // bağlantı sayfayı değiştirir; kareye sıkışan amblem okunmaz. Nasıl: bağlantıya basılıp adresin
  // aynı kaldığına ve odağa bakılır, logonun biçimi genişletilip eni ölçülür.
  // What: the “skip to page” link and a wide emblem. Why: in an app that carries its route at the end
  // of the address the link changes the page; an emblem squeezed into a square cannot be read. How:
  // the link is pressed and the address and the focus are checked, then the shape of the logo is
  // made wider and its width is measured.
  test("sayfaya geçmek adresi değiştirmez, geniş amblem ezilmez", async ({ page }) => {
    await open(page, "/hydrate/?page=frame&lang=tr#/orders");
    await page.locator(".tv-skip").press("Enter");
    await expect(page.locator("#tv-page")).toBeFocused();
    expect(new URL(page.url()).hash).toBe("#/orders");
    const logo = page.locator(".tv-top .tv-brand > svg");
    const size = async () => {
      const { width, height } = await logo.boundingBox();
      return [Math.round(width), Math.round(height)];
    };
    expect(await size()).toEqual([32, 32]);
    await logo.evaluate((svg) => svg.setAttribute("viewBox", "0 0 96 32"));
    expect(await size()).toEqual([96, 32]);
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
    await expect(panel).toContainText("0.1.4");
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
  await expect(rows).toHaveText(["Sistem", "Açık", "Koyu", "Sade", "Turevia", "Bahar", "Yaz", "Güz", "Kış"]);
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
    const button = page.getByRole("button", { name: /Gezinme panelini (göster|gizle)/ }).first();
    const menu = page.getByRole("navigation", { name: "Gezinme paneli" });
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

  // Neyi: dar ekranda ayrıntı paneli. Niçin: yan panel dar sayfada yer kaplarsa tablo okunmaz. Nasıl:
  // panelin kapalı geldiğine, düğmesiyle sayfanın üstünde açıldığına, dışarı basınca kapandığına ve
  // sayfanın yana kaymadığına bakılır.
  // What: the details pane on a narrow screen. Why: if a side pane took room on a narrow page the
  // table could not be read. How: the pane is seen to come closed, to open over the page with its
  // button, to close when pressed outside, and the page not to scroll sideways.
  test("ayrıntı paneli sayfanın üstünde açılır, dışarı basınca kapanır", async ({ page }) => {
    await at(page, "data");
    const details = page.locator("[data-region=details]");
    await expect(details).toBeHidden();
    const button = page.getByRole("button", { name: "Ayrıntı panelini göster" });
    await button.press("Enter");
    await expect(details).toBeVisible();
    await page.locator(".tv-shade").click({ position: { x: 10, y: 300 } });
    await expect(details).toBeHidden();
    await expect(button).toBeFocused();
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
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

  // Neyi: giriş ekranlarındaki düğmelerin yüksekliği. Niçin: metin kutusundan ince düğme formun
  // devamı gibi durmaz ve zor basılır. Nasıl: üç ekranda formun ve altındaki seçeneğin düğmeleri
  // ilk metin kutusuyla karşılaştırılır.
  // What: the height of the buttons on the entry screens. Why: a button thinner than the text box
  // does not look like a part of the form and is harder to press. How: on three screens the buttons
  // of the form and of the choice below it are compared with the first text box.
  test("giriş düğmeleri metin kutusuyla aynı yüksekliktedir", async ({ page }) => {
    for (const name of ["sign-in", "sign-up", "reset"]) {
      await at(page, name);
      const height = (one) => one.getBoundingClientRect().height;
      const box = await page.locator(".tv-entry-card .tv-box").first().evaluate(height);
      const buttons = page.locator(".tv-entry-card .tv-form > .tv-button, .tv-entry-more > .tv-button");
      await expect(buttons).toHaveCount(name === "sign-in" ? 2 : 1);
      for (const button of await buttons.all()) {
        expect(Math.abs((await button.evaluate(height)) - box), name).toBeLessThan(1);
      }
    }
  });

  // Neyi: giriş ekranlarında hata yazısının görünmesi. Niçin: alttaki kutunun altında kalan yazı
  // okunmaz, kullanıcı neyi düzelteceğini bilemez. Nasıl: üç form boş, kayıt formu bir de koşullar
  // onaylanmadan gönderilir; her hata yazısının alt kenarında duran öğenin yazının kendisi olduğuna
  // bakılır.
  // What: the error text being seen on the entry screens. Why: a text left under the box below
  // cannot be read, and the user cannot know what to correct. How: three forms are sent empty, and
  // the sign-up form once more without accepting the terms; what stands at the bottom edge of each
  // error text is seen to be the text itself.
  test("giriş ekranlarında hata yazısının üstü örtülmez", async ({ page }) => {
    const errors = page.locator(".tv-entry-card .tv-wrong > .tv-note");
    const clear = async (count) => {
      await expect(errors).toHaveCount(count);
      const covered = await errors.evaluateAll((all) =>
        all.flatMap((note) => {
          const { left, right, bottom } = note.firstElementChild.getBoundingClientRect();
          const top = document.elementFromPoint((left + right) / 2, bottom - 1);
          return note.contains(top) ? [] : [note.innerText];
        }),
      );
      expect(covered).toEqual([]);
    };
    for (const [name, count] of Object.entries({ "sign-in": 2, reset: 1, "sign-up": 4 })) {
      await at(page, name);
      await page.locator(".tv-entry-card .tv-form > .tv-button").press("Enter");
      await clear(count);
    }
    await page.getByLabel("Ad soyad").fill("Ada Brook");
    await page.getByLabel("E-posta").fill("ada@example.com");
    await page.getByLabel("Parola", { exact: true }).fill("uzun bir parola");
    await page.getByRole("button", { name: "Kayıt ol" }).press("Enter");
    await clear(1);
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
