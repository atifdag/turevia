import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { chrome } from "./browsers.cjs";

const port = 4319;

// macOS, Firefox'un kullanıcı klasöründeki verisini başka programlardan korur; oraya yazamayan Firefox
// açılmaz. Testlerin Firefox'u bu yüzden kendi klasörünü kullanır. Alt klasörler baştan açılır, çünkü
// sistemin açtıkları silinmeye karşı korunur.
// macOS protects Firefox's data in the user folder from other programs, and a Firefox that cannot write
// there does not open. So the Firefox of the tests uses a folder of its own. The folders inside are made
// beforehand, because those made by the system are protected from being deleted.
function firefoxOptions() {
  if (process.platform !== "darwin") return {};
  const home = join(__dirname, "../../src/target/browser-home");
  for (const name of ["Desktop", "Documents", "Downloads", "Library"]) {
    mkdirSync(join(home, name), { recursive: true });
  }
  return { env: { ...process.env, CFFIXED_USER_HOME: home } };
}

export default {
  outputDir: "../../src/target/browser-tests",
  fullyParallel: true,
  // Sayfaların hepsi birden açılsaydı bilgisayar yetişemez, testler yavaşlıktan düşerdi.
  // If all pages opened at once the computer could not keep up and tests would fail from slowness.
  workers: 5,
  forbidOnly: true,
  reporter: "list",
  use: { baseURL: `http://127.0.0.1:${port}`, trace: "retain-on-failure" },
  projects: [
    { name: "chrome", use: { browserName: "chromium", launchOptions: { executablePath: chrome } } },
    { name: "firefox", use: { browserName: "firefox", launchOptions: firefoxOptions() } },
    { name: "webkit", use: { browserName: "webkit" } },
  ],
  webServer: {
    command: "node site.mjs",
    env: { PORT: String(port) },
    url: `http://127.0.0.1:${port}/csr/`,
  },
};
