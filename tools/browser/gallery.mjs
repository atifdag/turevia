// Örnek uygulamayı gerçek tarayıcıda sınar. İlk değer derlenen sayfaların klasörü, ikincisi sayfayı
// hazırlayan programdır. SHOTS değişkeni bir klasör gösterirse temaların görüntüleri oraya yazılır.
// Tests the example app in a real browser. The first value is the folder of the built pages, the
// second the program that prepares the page. If SHOTS names a folder, pictures of the themes go there.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, normalize } from "node:path";
import { gzipSync } from "node:zlib";
import { launch, until } from "./chrome.mjs";

const [pages, server] = process.argv.slice(2);
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".woff2": "font/woff2" };

// Dosyalar bir kez sıkıştırılır; sayfalar aynı anda açılınca büyük dosya testleri bekletmez.
// The files are compressed once, so a big file does not hold up tests that open pages together.
const files = new Map();
const load = (file) => {
  if (!files.has(file)) files.set(file, gzipSync(readFileSync(file), { level: 1 }));
  return files.get(file);
};

// /csr/ yalnız tarayıcıda çizilen, /hydrate/ sunucunun hazırladığı sayfadır.
// /csr/ is the page drawn only in the browser, /hydrate/ the one prepared by the server.
const site = createServer((request, answer) => {
  const { pathname, search } = new URL(request.url, "http://localhost");
  const file = join(pages, normalize(pathname.endsWith("/") ? `${pathname}index.html` : pathname));
  if (!existsSync(file)) return answer.writeHead(404).end();
  let body = load(file);
  if (pathname === "/hydrate/") {
    const html = execFileSync(server, [search.slice(1), request.headers["accept-language"] ?? ""], { encoding: "utf8" }).trim();
    body = gzipSync(readFileSync(file, "utf8").replace("<body>", () => `<body>${html}`));
  }
  const type = TYPES[extname(file)] ?? "text/plain";
  answer.writeHead(200, { "content-type": type, "content-encoding": "gzip" }).end(body);
});
await new Promise((done) => site.listen(0, "127.0.0.1", done));
const root = `http://127.0.0.1:${site.address().port}`;
const chrome = await launch();

const count = (page) => page.run(`Number(document.querySelector("#count").textContent.match(/\\d+/)[0])`);
const focused = (page) => page.run("document.activeElement.textContent || document.activeElement.ariaLabel");
const ready = async (page, address) => {
  await page.open(root + address);
  // Betik çalışınca düğme saymaya başlar; sayaç sınamadan önce sıfıra yakın bir sayıdır.
  // Once the script runs, the button starts counting; before the test the counter is a number close
  // to zero.
  const before = await until("sayfanın çizilmesi", () => page.run(`document.querySelector("#count") && 1`));
  assert(before);
  await until("betiğin çalışması", async () => {
    await page.run(`document.querySelectorAll(".tv-button")[1].click()`);
    return (await count(page)) > 0;
  });
};

// Formdaki kutuya odaklanır ve yazar.
// Focuses the box in the form and types.
const fill = async (page, name, text) => {
  await page.run(`document.querySelector("#job-${name}").focus()`);
  await page.type(text);
};
const box = (page, name) => page.run(`document.querySelector("#job-${name}").value`);
const note = (page, name) => page.run(`document.querySelector("#job-${name}-note").textContent.trim()`);
const active = (page) => page.run("document.activeElement.id");
const press = (page) => page.run(`document.querySelector("#job-name").form.requestSubmit()`);
const person = async (page) => {
  await fill(page, "name", "Ada Brook");
  await fill(page, "email", "ada@example.com");
  await fill(page, "password", "gizli söz");
  await fill(page, "again", "gizli söz");
  await fill(page, "city", "izm");
  await page.key("Enter");
};

const tests = {
  async "form: hata alandan çıkınca görünür, düzelince kalkar, gönderme ilk hatalıya gider"(page) {
    await ready(page, "/hydrate/?lang=tr");
    await fill(page, "email", "ada@");
    assert.equal(await note(page, "email"), "");
    await page.key("Tab");
    assert.match(await note(page, "email"), /ornek|example/);
    const seen = (await page.reader("textbox")).find(({ name }) => name === "E-posta");
    assert(seen.invalid === "true" && seen.required && seen.description, JSON.stringify(seen));
    await fill(page, "email", "example.com");
    assert.equal(await note(page, "email"), "");
    await press(page);
    await until("odağın ilk hatalı alana gitmesi", async () => (await active(page)) === "job-name");
    assert.equal(await page.run(`document.querySelector("#job-days").checkVisibility()`), false);
  },

  async "form: yazarken düzeltilir, imleç yerinde kalır, dil değişince yazım çevrilir"(page) {
    await ready(page, "/hydrate/?lang=tr");
    await fill(page, "phone", "03125000000");
    await page.key("Tab");
    assert.equal(await box(page, "phone"), "+90 312 500 00 00");
    await page.run(`{ const one = document.querySelector("#job-phone"); one.focus(); one.setSelectionRange(7, 7); }`);
    await page.key("Backspace");
    await page.type("4");
    assert.deepEqual(
      [await box(page, "phone"), await page.run("document.activeElement.selectionStart")],
      ["+90 314 500 00 00", 7],
    );
    await fill(page, "birthday", "25121990");
    assert.equal(await box(page, "birthday"), "25.12.1990");
    await page.run(`document.querySelectorAll("input[name=language]")[1].click()`);
    await until("tarihin çevrilmesi", async () => (await box(page, "birthday")) === "12/25/1990");
  },

  async "form: takvim klavyeyle gezilir, gün kutuya yazılır ve odak kutuya döner"(page) {
    await ready(page, "/hydrate/?lang=tr");
    await fill(page, "birthday", "25121990");
    await page.key("Tab");
    await page.key("Enter");
    const day = "document.activeElement.ariaLabel";
    await until("takvimin açılması", () => page.run(`${day} === "25 Aralık 1990, Salı"`));
    await page.key("ArrowRight");
    await until("sonraki gün", () => page.run(`${day} === "26 Aralık 1990, Çarşamba"`));
    await page.key("PageDown");
    await until("sonraki ay", () => page.run(`${day} === "26 Ocak 1991, Cumartesi"`));
    await page.key("Enter");
    assert.equal(await active(page), "job-birthday");
    assert.equal(await box(page, "birthday"), "26.01.1991");
    await page.key("Tab");
    await page.key("Enter");
    await until("takvim", () => page.run(`!!document.querySelector(".tv-calendar")`));
    await page.key("Escape");
    assert.equal(await page.run(`!document.querySelector(".tv-calendar")`), true);
    assert.equal(await page.run("document.activeElement.ariaLabel"), "Tarih seç");
  },

  async "form: aranan liste daralır, seçer ve kapanır"(page) {
    await ready(page, "/hydrate/?lang=tr");
    await fill(page, "city", "IS");
    const rows = `[...document.querySelectorAll("#job-city-search-list .tv-row")].map((one) => one.textContent)`;
    assert.deepEqual(await page.run(rows), ["Isparta", "İstanbul"]);
    await page.key("ArrowDown");
    const [current, expanded] = await page.run(`[
      document.getElementById(document.activeElement.getAttribute("aria-activedescendant")).textContent,
      document.activeElement.ariaExpanded]`);
    assert.deepEqual([current, expanded], ["İstanbul", "true"]);
    await page.key("Enter");
    assert.deepEqual([await box(page, "city"), await page.run("document.activeElement.ariaExpanded")], ["İstanbul", "false"]);
    await fill(page, "city", "x");
    assert.equal(await page.run(`document.querySelector(".tv-none:not([hidden])").textContent.trim()`), "Sonuç yok");
    await page.key("Escape");
    assert.equal(await box(page, "city"), "İstanbul");
  },

  async "form: üç adım gezilir, gönderilir, özet görünür"(page) {
    await ready(page, "/hydrate/?lang=tr");
    await person(page);
    await press(page);
    await until("ikinci adım", () => page.run(`document.querySelector("#job-days").checkVisibility()`));
    await page.run(`document.querySelector("#job-days input").click()`);
    await press(page);
    await until("az seçim hatası", async () => /2/.test(await note(page, "days")));
    await page.run(`document.querySelectorAll("#job-days input")[4].click()`);
    await fill(page, "wage", "1234,5");
    await fill(page, "languages", "eng");
    await page.key("Enter");
    await page.run(`(() => {
      const [from] = document.querySelectorAll("#job-teams select");
      from.options[1].selected = true;
      document.querySelector("#job-teams button").click();
    })()`);
    await press(page);
    await until("üçüncü adım", () => page.run(`document.querySelector("#job-terms").checkVisibility()`));
    await press(page);
    await until("onay hatası", async () => (await active(page)) === "job-terms");
    await page.key(" ");
    await press(page);
    await press(page);
    await until("gönderilmesi", () => page.run(`document.querySelector("#sent").textContent.trim() === "Form gönderildi."`));
    const rows = await page.run(`Object.fromEntries([...document.querySelectorAll(".tv-details > div")]
      .map((one) => [one.children[0].textContent, one.children[1].textContent]))`);
    assert.deepEqual(
      [rows["Şehir"], rows["Ücret beklentisi"], rows["Çalışma günleri"], rows["Ekipler"], rows["Bildiğiniz diller"], rows["Not"]],
      ["İzmir", "₺1.234,50", "Pazartesi, Cuma", "Destek", "English", "Boş"],
    );
    assert(!JSON.stringify(rows).includes("gizli"));
  },

  async "form: dosya bırakılır, uygun olmayan açıklanır, yeniden denenir, kaldırılır"(page) {
    await ready(page, "/hydrate/?lang=tr");
    await person(page);
    await press(page);
    await until("ikinci adım", () => page.run(`document.querySelector("#job-days").checkVisibility()`));
    await press(page);
    await until("üçüncü adım", () => page.run(`document.querySelector("#job-papers").offsetParent !== null`));
    const drop = (...names) => page.run(`(() => {
      const data = new DataTransfer();
      for (const name of ${JSON.stringify(names)}) data.items.add(new File(["x".repeat(2048)], name));
      document.querySelector(".tv-files").dispatchEvent(new DragEvent("drop", { dataTransfer: data, bubbles: true, cancelable: true }));
    })()`);
    await drop("a.pdf", "b.exe");
    const list = `[...document.querySelectorAll(".tv-file")].map((one) => one.innerText)`;
    await until("dosyanın listeye girmesi", async () => (await page.run(list)).length === 1);
    assert.match(await note(page, "papers"), /kabul edilmiyor/);
    const retry = `document.querySelector('[aria-label="Yeniden dene: a.pdf"]')`;
    await until("yeniden deneme düğmesi", () => page.run(`!!${retry}`));
    await page.run(`${retry}.click()`);
    await until("yüklenmesi", async () => /Yüklendi/.test((await page.run(list))[0]));
    await page.run(`document.querySelector('[aria-label="Kaldır: a.pdf"]').click()`);
    assert.deepEqual(await page.run(list), []);
    assert.equal(await active(page), "job-papers");
  },

  async "iki yolda aynı sayfa çıkar ve konsol temizdir"(page) {
    // Öznitelik sırası sayfayı değiştirmez; sayaç da sınamanın kaç kez bastığına bağlıdır.
    // The order of attributes does not change the page; the counter depends on how many times the
    // test pressed.
    const html = `(() => {
      const read = (one) => one.nodeType === 3 ? one.data : one.nodeType !== 1 ? "" :
        "\\n<" + [one.localName, ...[...one.attributes].map(({ name, value }) => name + "=" + value).sort()].join(" ") + ">" +
        [...one.childNodes].map(read).join("");
      return read(document.querySelector(".tv-root")).replace(/: ?\\d+/, "");
    })()`;
    await ready(page, "/csr/?lang=tr&theme=autumn&look=light");
    const drawn = await page.run(html);
    await ready(page, "/hydrate/?lang=tr&theme=autumn&look=light");
    assert.equal(await page.run(html), drawn);
  },

  async "her tema kendi yazı tipiyle çizilir"(page) {
    for (const [theme, font] of [["turevia", "Turevia Sans"], ["autumn", "Turevia Serif"]]) {
      await ready(page, `/hydrate/?lang=tr&theme=${theme}`);
      const [asked, loaded] = await page.run(`document.fonts.ready.then(() => [
        getComputedStyle(document.querySelector(".tv-root")).fontFamily,
        [...document.fonts].filter(({ status }) => status === "loaded").map(({ family }) => family),
      ])`);
      assert(asked.startsWith(`"${font}"`), asked);
      assert.deepEqual([...new Set(loaded.map((name) => name.replaceAll('"', "")))], [font]);
    }
  },

  async "betik kapalıyken sayfa seçilen dilde ve koyu görünür"(page) {
    await page.send("Emulation.setScriptExecutionDisabled", { value: true });
    await page.open(`${root}/hydrate/?lang=ar&theme=spring&look=dark`);
    const seen = await page.run(`(() => {
      const root = document.querySelector(".tv-root"), style = getComputedStyle(root);
      return [style.direction, style.colorScheme, style.backgroundColor, root.innerText.includes("الأزرار")];
    })()`);
    assert.deepEqual(seen, ["rtl", "dark", "rgb(12, 18, 12)", true]);
  },

  async "düğme klavyeyle bir kez çalışır, beklerken odağı bırakmaz"(page) {
    await ready(page, "/hydrate/?lang=tr");
    await page.run(`document.querySelector("input[name=look]:checked").focus()`);
    await page.key("Tab");
    assert.equal(await focused(page), "Kaydet");
    const outline = `getComputedStyle(document.activeElement).outlineStyle`;
    assert.equal(await page.run(outline), "solid");
    const start = await count(page);
    await page.key("Enter");
    await page.key(" ");
    assert.equal(await count(page), start + 2);

    await page.run(`document.querySelector(".tv-only-icon").click()`);
    await until("beklemenin başlaması", () => page.run(`document.activeElement.ariaBusy === "true"`));
    await page.key("Enter");
    await page.click(".tv-primary");
    assert.equal(await count(page), start + 2);
    assert.equal(await focused(page), "Kaydet");
    const save = (await page.reader("button")).find(({ name }) => name === "Kaydet");
    assert(save.busy && save.disabled, JSON.stringify(save));
  },

  async "ok tuşları seçer, sağdan sola dilde yer değiştirir"(page) {
    const chosen = `document.querySelector("input[name=theme]:checked").parentElement.textContent`;
    await ready(page, "/hydrate/?lang=tr&theme=turevia");
    await page.run(`document.querySelector("input[name=theme]:checked").focus()`);
    await page.key("ArrowRight");
    assert.equal(await page.run(chosen), "Bahar");
    assert.equal(await page.run(`document.querySelector(".tv-root").dataset.theme`), "spring");
    assert.equal(await page.run(`document.activeElement.checked`), true);
    await page.key("Tab");
    assert.equal(await page.run(`document.activeElement.name`), "look");

    await ready(page, "/hydrate/?lang=ar&theme=turevia");
    await page.run(`document.querySelector("input[name=theme]:checked").focus()`);
    await page.key("ArrowLeft");
    assert.equal(await page.run(chosen), "الربيع");
    const group = (await page.reader("radiogroup")).map(({ name }) => name);
    assert.deepEqual(group.slice(0, 3), ["اللغة", "السمة", "المظهر"]);
    const side = `getComputedStyle(document.querySelector("#job-birthday")).textAlign`;
    assert.equal(await page.run(side), "right");
  },

  async "dil seçilmemişse tarayıcının dili, hazır değilse İngilizce kullanılır"(page) {
    const userAgent = await page.run("navigator.userAgent");
    for (const [asked, used] of [["tr-TR,tr", "tr"], ["ar-EG,en", "ar"], ["de-DE,de", "en"]]) {
      await page.send("Emulation.setUserAgentOverride", { userAgent, acceptLanguage: asked });
      for (const way of ["csr", "hydrate"]) {
        await ready(page, `/${way}/`);
        assert.equal(await page.run(`document.querySelector(".tv-root").lang`), used, `${way} ${asked}`);
      }
    }
  },

  async "dil değişince odak yerinde kalır"(page) {
    await ready(page, "/hydrate/?lang=tr");
    await page.run(`document.querySelector("input[name=language]:checked").focus()`);
    await page.key("ArrowRight");
    assert.equal(await page.run(`document.querySelector("h1").textContent`), "Turevia gallery");
    assert.equal(await page.run(`document.activeElement.name`), "language");
    assert.match(await page.run("location.search"), /lang=en/);
  },

  async "ipucu odakla açılır, Esc ile kapanır, pencereden taşmaz"(page) {
    await page.send("Emulation.setDeviceMetricsOverride", { width: 360, height: 700, deviceScaleFactor: 1, mobile: false });
    await ready(page, "/hydrate/?lang=tr");
    const open = `[...document.querySelectorAll(".tv-tooltip")].find((tip) => tip.matches(":popover-open"))`;
    await page.run(`document.querySelector(".tv-danger").focus()`);
    await page.key("Tab");
    const box = await page.run(`(() => { const tip = ${open}, box = tip.getBoundingClientRect(); return [tip.textContent, box.left, box.right]; })()`);
    assert.equal(box[0], "Bekletme");
    assert(box[1] >= 0 && box[2] <= 360, String(box));
    await page.key("Escape");
    assert.equal(await page.run(`!${open}`), true);

    await page.mouse("mouseMoved", ".tv-quiet");
    await until("fareyle açılması", () => page.run(`${open}?.textContent === "Son değişiklikleri gösterir"`));
    await page.click(".tv-quiet");
    assert.equal(await page.run(`!${open}`), true);
    const details = (await page.reader("button")).find(({ name }) => name === "Ayrıntılar");
    assert.equal(details.description, "Son değişiklikleri gösterir");
  },

  async "dar ekranda ve iki kat yazıda sayfa yana kaymaz"(page) {
    await page.send("Emulation.setDeviceMetricsOverride", { width: 360, height: 700, deviceScaleFactor: 1, mobile: false });
    for (const lang of ["tr", "ar"]) {
      await ready(page, `/hydrate/?lang=${lang}&theme=autumn`);
      for (const size of ["100%", "200%"]) {
        await page.run(`document.documentElement.style.fontSize = "${size}"`);
        const cut = await page.run(`[
          document.documentElement.scrollWidth > innerWidth && "sayfa",
          ...[...document.querySelectorAll(".tv-button, .tv-segment, .tv-check, .tv-steps li")]
            .filter((one) => one.scrollWidth > one.clientWidth + 1).map((one) => one.textContent),
        ].filter(Boolean)`);
        assert.deepEqual(cut, [], `${lang} ${size}`);
      }
    }
  },

  async "dokunma alanı 48 birimdir ve azaltılmış harekette simge dönmez"(page) {
    await page.send("Emulation.setDeviceMetricsOverride", { width: 390, height: 800, deviceScaleFactor: 2, mobile: true });
    await page.send("Emulation.setTouchEmulationEnabled", { enabled: true });
    await page.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
    await ready(page, "/hydrate/?lang=tr");
    const small = await page.run(`[...document.querySelectorAll(".tv-button, .tv-segment, .tv-check")]
      .filter((one) => one.checkVisibility() && (one.offsetHeight < 48 || one.offsetWidth < 48)).map((one) => one.textContent)`);
    assert.deepEqual(small, []);
    await page.run(`document.querySelector(".tv-only-icon").click()`);
    const moving = await until("dönen simge", () => page.run(`(() => {
      const one = document.querySelector(".tv-spinner"); return one && getComputedStyle(one).animationName; })()`));
    assert.equal(moving, "none");
  },
};

let failed = 0;
// Sayfaların hepsi birden açılsaydı bilgisayar yetişemez, testler yavaşlıktan düşerdi.
// If all pages opened at once the computer could not keep up and tests would fail from slowness.
const AT_ONCE = 5;
const queue = Object.entries(tests);
const worker = async (run) => {
  for (let next = queue.shift(); next; next = queue.shift()) await run(next);
};
try {
  const run = async ([name, test]) => {
    const page = await chrome.page();
    try {
      await test(page);
      assert.deepEqual(page.problems, []);
      console.log(`geçti  ${name}`);
    } catch (error) {
      failed += 1;
      console.error(`düştü  ${name}\n${error.stack}\n${page.problems.join("\n")}`);
    } finally {
      // Açık kalan sayfalar bellekte birikir ve sonraki testleri yavaşlatır.
      // Pages left open pile up in memory and slow down the tests that follow.
      await page.close();
    }
  };
  await Promise.all(Array.from({ length: AT_ONCE }, () => worker(run)));
  if (process.env.SHOTS) {
    for (const theme of ["turevia", "spring", "summer", "autumn", "winter"]) {
      for (const [lang, look] of [["tr", "light"], ["ar", "dark"]]) {
        const page = await chrome.page();
        await page.send("Emulation.setDeviceMetricsOverride", { width: 760, height: 760, deviceScaleFactor: 1, mobile: false });
        await ready(page, `/hydrate/?lang=${lang}&theme=${theme}&look=${look}`);
        await page.run("document.fonts.ready.then(() => true)");
        writeFileSync(join(process.env.SHOTS, `${theme}-${look}.png`), await page.picture());
      }
    }
  }
} finally {
  await chrome.close();
  site.close();
}
process.exitCode = failed ? 1 : 0;
