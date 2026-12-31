// Derlenmiş örnek sayfanın görüntülerini telefondan geniş ekrana beş genişlikte alır. Girdiler sırayla
// görüntülerin klasörü, sayfanın adı ve adrese eklenecek değerlerdir. Sayfada çıkan hatalar yazılır ve
// komutu başarısız yapar.
// Takes pictures of the built example page at five widths, from a phone to a wide screen. The inputs
// are the folder of the pictures, the name of the page and the values to add to the address. Errors on
// the page are written and make the command fail.

const { fork } = require("node:child_process");
const { join } = require("node:path");
const { chromium } = require("playwright");
const { chrome } = require("./browsers.cjs");

const PORT = "4321";
const SIZES = [
  [390, 800],
  [700, 900],
  [1000, 800],
  [1300, 850],
  [1920, 1000],
];
const [folder, name, values] = process.argv.slice(2);
const address = `http://127.0.0.1:${PORT}/hydrate/?page=${encodeURIComponent(name)}&${values ?? ""}`;

async function ready() {
  for (let left = 50; left > 0; left--) {
    if (await fetch(`http://127.0.0.1:${PORT}/csr/`).then((answer) => answer.ok, () => false)) return;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error("Sayfa sunulamadı; önce cargo xtask check web çalıştırılır.");
}

async function shot(browser, [width, height]) {
  const phone = width < 640;
  const page = await browser.newPage({ viewport: { width, height }, hasTouch: phone, isMobile: phone });
  page.on("pageerror", (error) => {
    console.error(`${width}: ${error.message}`);
    process.exitCode = 1;
  });
  await page.goto(address);
  await page.waitForSelector("html[data-ready]", { state: "attached" });
  // Açılış hareketleri bitsin.
  // Let the opening movements end.
  await page.waitForTimeout(400);
  await page.screenshot({ path: join(folder, `${name}-${width}.png`) });
  await page.close();
}

async function main() {
  const server = fork(join(__dirname, "site.mjs"), { env: { ...process.env, PORT } });
  try {
    await ready();
    const browser = await chromium.launch({ executablePath: chrome });
    await Promise.all(SIZES.map((size) => shot(browser, size)));
    await browser.close();
  } finally {
    server.kill();
  }
}

main().catch((error) => {
  console.error(error.message);
  process.exitCode = 1;
});
