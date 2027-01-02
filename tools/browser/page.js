// Testlerin ortak bölümü: konsolu denetlenen sayfa ve örnek uygulamayı açma.
// The shared part of the tests: a page whose console is checked and opening the example app.

import { test as base, expect } from "playwright/test";

// Her test, tarayıcının konsolu temizse geçer.
// Every test passes only if the browser's console is clean.
export const test = base.extend({
  page: async ({ page }, use) => {
    const problems = [];
    page.problems = problems;
    page.on("pageerror", (error) => problems.push(String(error)));
    page.on("console", (line) => {
      if (["error", "warning", "assert"].includes(line.type())) problems.push(line.text());
    });
    await use(page);
    expect(problems).toEqual([]);
  },
});

export const pressed = async (page) => Number((await page.locator("#count").textContent()).match(/\d+/)[0]);

// Örnek uygulama tuşlara hazır olunca sayfayı işaretler.
// The example app marks the page when it is ready for keys.
const ready = (page) => expect(page.locator("html[data-ready]")).toHaveCount(1, { timeout: 20_000 });

export const open = async (page, address) => {
  await page.goto(address);
  await ready(page);
};

export const reload = async (page) => {
  await page.reload();
  await ready(page);
};

// Mac'te Safari Tab ile yalnız yazı kutularına gider; her öğeye Option ile birlikte gidilir.
// On a Mac, Safari goes only to text boxes with Tab; with Option it goes to every item.
export const tab = (browserName) => (browserName === "webkit" && process.platform === "darwin" ? "Alt+Tab" : "Tab");
export const focused = (page) => page.locator("*:focus");
export const root = (page) => page.locator(".tv-root");
// Üst çubuktaki dil menüsünden seçer.
// Chooses from the language menu in the top bar.
export const language = async (page, from, name) => {
  await page.getByRole("button", { name: from, exact: true }).press("Enter");
  await page.getByRole("menuitemradio", { name }).press("Enter");
};

export { expect };
