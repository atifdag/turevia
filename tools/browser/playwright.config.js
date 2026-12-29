import { chrome, firefox } from "./browsers.cjs";

const port = 4319;

export default {
  outputDir: "../../target/browser-tests",
  fullyParallel: true,
  // Sayfaların hepsi birden açılsaydı bilgisayar yetişemez, testler yavaşlıktan düşerdi.
  // If all pages opened at once the computer could not keep up and tests would fail from slowness.
  workers: 5,
  forbidOnly: true,
  reporter: "list",
  use: { baseURL: `http://127.0.0.1:${port}`, trace: "retain-on-failure" },
  projects: [
    { name: "chrome", use: { browserName: "chromium", launchOptions: { executablePath: chrome } } },
    {
      name: "firefox",
      use: {
        browserName: "firefox",
        // Bilgisayarda kurulu Firefox bu adla yönetilir.
        // The Firefox installed on the computer is controlled under this name.
        channel: firefox && "moz-firefox",
        launchOptions: { executablePath: firefox },
      },
    },
    { name: "webkit", use: { browserName: "webkit" } },
  ],
  webServer: {
    command: "node site.mjs",
    env: { PORT: String(port) },
    url: `http://127.0.0.1:${port}/csr/`,
  },
};
