// Örnek uygulamayı gerçek tarayıcıda sınar. İlk değer derlenen sayfaların klasörü, ikincisi sayfayı
// hazırlayan programdır. SHOTS değişkeni bir klasör gösterirse temaların görüntüleri oraya yazılır.
// Tests the example app in a real browser. The first value is the folder of the built pages, the
// second the program that prepares the page. If SHOTS names a folder, pictures of the themes go there.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, normalize } from "node:path";
import { launch, until } from "./chrome.mjs";

const [pages, server] = process.argv.slice(2);
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".woff2": "font/woff2" };

// /csr/ yalnız tarayıcıda çizilen, /hydrate/ sunucunun hazırladığı sayfadır.
// /csr/ is the page drawn only in the browser, /hydrate/ the one prepared by the server.
const site = createServer((request, answer) => {
  const { pathname, search } = new URL(request.url, "http://localhost");
  const file = join(pages, normalize(pathname.endsWith("/") ? `${pathname}index.html` : pathname));
  if (!existsSync(file)) return answer.writeHead(404).end();
  let body = readFileSync(file);
  if (pathname === "/hydrate/") {
    const html = execFileSync(server, [search.slice(1), request.headers["accept-language"] ?? ""], { encoding: "utf8" }).trim();
    body = body.toString().replace("<body>", () => `<body>${html}`);
  }
  answer.writeHead(200, { "content-type": TYPES[extname(file)] ?? "text/plain" }).end(body);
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

const tests = {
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
    assert.deepEqual(group, ["اللغة", "السمة", "المظهر"]);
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
          ...[...document.querySelectorAll(".tv-button, .tv-segment")]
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
    const small = await page.run(`[...document.querySelectorAll(".tv-button, .tv-segment")]
      .filter((one) => one.offsetHeight < 48 || one.offsetWidth < 48).map((one) => one.textContent)`);
    assert.deepEqual(small, []);
    await page.run(`document.querySelector(".tv-only-icon").click()`);
    const moving = await until("dönen simge", () => page.run(`(() => {
      const one = document.querySelector(".tv-spinner"); return one && getComputedStyle(one).animationName; })()`));
    assert.equal(moving, "none");
  },
};

let failed = 0;
try {
  await Promise.all(Object.entries(tests).map(async ([name, test]) => {
    const page = await chrome.page();
    try {
      await test(page);
      assert.deepEqual(page.problems, []);
      console.log(`geçti  ${name}`);
    } catch (error) {
      failed += 1;
      console.error(`düştü  ${name}\n${error.stack}\n${page.problems.join("\n")}`);
    }
  }));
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
