// Testlerin ortak bölümü: konsolu denetlenen sayfa ve örnek uygulamayı açma.
// The shared part of the tests: a page whose console is checked and opening the example app.

import { test as base, expect } from "playwright/test";

// Her test, tarayıcının konsolu temizse geçer.
// Every test passes only if the browser's console is clean.
export const test = base.extend({
  page: async ({ page }, use) => {
    const problems = [];
    page.on("pageerror", (error) => problems.push(String(error)));
    page.on("console", (line) => {
      if (["error", "warning", "assert"].includes(line.type())) problems.push(line.text());
    });
    await use(page);
    expect(problems).toEqual([]);
  },
});

export const pressed = async (page) => Number((await page.locator("#count").textContent()).match(/\d+/)[0]);

export const open = async (page, address) => {
  await page.goto(address);
  // Betik çalışınca düğme saymaya başlar; sayaç sınamadan önce sıfıra yakın bir sayıdır.
  // Once the script runs, the button starts counting; before the test the counter is a number close
  // to zero.
  await expect(async () => {
    await page.locator(".tv-button").nth(1).dispatchEvent("click", {}, { timeout: 500 });
    expect(await pressed(page)).toBeGreaterThan(0);
  }).toPass({ intervals: [100], timeout: 20_000 });
};

export const focused = (page) => page.locator("*:focus");
export const root = (page) => page.locator(".tv-root");
export const language = (page, name) => page.getByRole("radio", { name, exact: true });

export { expect };
