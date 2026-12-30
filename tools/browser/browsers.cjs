// Testlerin kullanacağı tarayıcıları bulur. Chrome PATH'te aranır; bulunmazsa adı `missing` listesine
// girer ve indirilir. Firefox ve WebKit hep Playwright'ın indirdiğidir: kurulu Firefox'ta testler
// çift tıklamayı, sürüklemeyi, dokunmayı ve yazdırma görünümünü güvenilir biçimde taklit edemez.
// Finds the browsers the tests use. Chrome is looked for in PATH; if it is not there, its name goes
// into the `missing` list and it is downloaded. Firefox and WebKit are always the ones Playwright
// downloads: in an installed Firefox the tests cannot reliably imitate double clicks, dragging,
// touch and the print view.

const { existsSync } = require("node:fs");
const { delimiter, join } = require("node:path");

const folders = (process.env.PATH ?? "").split(delimiter).filter(Boolean);
const find = (...names) =>
  names
    .map((name) => (process.platform === "win32" ? `${name}.exe` : name))
    .flatMap((name) => folders.map((folder) => join(folder, name)))
    .find((file) => existsSync(file));

const chrome = find("google-chrome", "chrome", "chromium");

module.exports = {
  chrome,
  // WebKit, Safari'nin sayfayı çizen bölümüdür. Safari'nin kendisi testlerle yönetilemez.
  // WebKit is the part of Safari that draws the page. Safari itself cannot be controlled by tests.
  missing: [chrome ? [] : "chromium", "firefox", "webkit"].flat(),
};
