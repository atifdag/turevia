// Testlerin kullanacağı tarayıcıları bulur. Bilgisayarda kurulu olan PATH'te aranır, olmayanın adı
// `missing` listesine girer ve indirilir.
// Finds the browsers the tests use. The one installed on the computer is looked for in PATH; the
// name of the one that is not there goes into the `missing` list and is downloaded.

const { existsSync } = require("node:fs");
const { delimiter, join } = require("node:path");

const folders = (process.env.PATH ?? "").split(delimiter).filter(Boolean);
const find = (...names) =>
  names
    .map((name) => (process.platform === "win32" ? `${name}.exe` : name))
    .flatMap((name) => folders.map((folder) => join(folder, name)))
    .find((file) => existsSync(file));

const chrome = find("google-chrome", "chrome", "chromium");
const firefox = find("firefox");

module.exports = {
  chrome,
  firefox,
  // WebKit, Safari'nin sayfayı çizen bölümüdür. Safari'nin kendisi testlerle yönetilemez.
  // WebKit is the part of Safari that draws the page. Safari itself cannot be controlled by tests.
  missing: [chrome ? [] : "chromium", firefox ? [] : "firefox", "webkit"].flat(),
};
