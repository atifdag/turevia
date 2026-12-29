// Chrome'u açar ve yönetir. Başka paket gerektirmez.
// Opens and controls Chrome. It needs no other package.

import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as wait } from "node:timers/promises";

const PLACES = [
  process.env.CHROME,
  `${process.env.PROGRAMFILES}\\Google\\Chrome\\Application\\chrome.exe`,
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium",
];

const KEYS = {
  Backspace: 8, Tab: 9, Enter: 13, Escape: 27, " ": 32,
  PageUp: 33, PageDown: 34, End: 35, Home: 36,
  ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40,
};

/// Koşul sağlanana kadar bekler; sağlanmazsa neyin beklendiğini söyleyip durur.
/// Waits until the condition holds; if it does not, says what was awaited and stops.
export async function until(what, check, limit = 10_000) {
  for (const end = Date.now() + limit; Date.now() < end; await wait(25)) {
    const value = await check();
    if (value) return value;
  }
  throw new Error(`beklenen olmadı: ${what}`);
}

export async function launch() {
  const program = PLACES.find((place) => place && existsSync(place));
  if (!program) {
    console.error("Chrome bulunamadı; yerini CHROME değişkenine yazın.");
    process.exit(2);
  }
  const folder = mkdtempSync(join(tmpdir(), "turevia-chrome-"));
  const chrome = spawn(program, [
    "--headless=new", "--remote-debugging-port=0", `--user-data-dir=${folder}`,
    "--no-first-run", "--disable-gpu", "about:blank",
  ], { stdio: "ignore" });
  const closed = new Promise((done) => chrome.once("exit", done));
  const file = join(folder, "DevToolsActivePort");
  const [port, path] = await until("Chrome'un açılması", () =>
    existsSync(file) && readFileSync(file, "utf8").includes("\n") && readFileSync(file, "utf8").split("\n"));

  const socket = new WebSocket(`ws://127.0.0.1:${port}${path}`);
  await new Promise((done, fail) => { socket.onopen = done; socket.onerror = fail; });
  const answers = new Map();
  const listeners = new Map();
  let last = 0;
  socket.onmessage = ({ data }) => {
    const { id, result, error, method, params, sessionId } = JSON.parse(data);
    if (!id) return listeners.get(sessionId)?.(method, params);
    const { done, fail } = answers.get(id);
    answers.delete(id);
    error ? fail(new Error(error.message)) : done(result);
  };
  const send = (method, params = {}, sessionId) => new Promise((done, fail) => {
    answers.set(++last, { done, fail });
    socket.send(JSON.stringify({ id: last, method, params, sessionId }));
  });

  return {
    page: async () => {
      // Her sayfa kendi penceresindedir; arkada kalan sekmede tarayıcı çizimi durdurur.
      // Every page has its own window; in a tab left behind the browser stops drawing.
      const { targetId } = await send("Target.createTarget", { url: "about:blank", newWindow: true });
      const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
      const page = new Page(
        (method, params) => send(method, params, sessionId),
        () => send("Target.closeTarget", { targetId }),
      );
      listeners.set(sessionId, (method, params) => page.heard(method, params));
      for (const part of ["Page", "Runtime", "Log", "Accessibility"]) await page.send(`${part}.enable`);
      return page;
    },
    close: async () => {
      await send("Browser.close").catch(() => {});
      await closed;
      rmSync(folder, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
    },
  };
}

class Page {
  problems = [];
  loaded = false;

  constructor(send, close) {
    this.send = send;
    this.close = close;
  }

  heard(method, params) {
    if (method === "Page.loadEventFired") this.loaded = true;
    if (method === "Runtime.exceptionThrown") {
      this.problems.push(params.exceptionDetails.exception?.description ?? params.exceptionDetails.text);
    }
    if (method === "Runtime.consoleAPICalled" && ["error", "warning", "assert"].includes(params.type)) {
      this.problems.push(params.args.map((one) => one.value ?? one.description).join(" "));
    }
    if (method === "Log.entryAdded" && params.entry.level === "error") {
      this.problems.push(`${params.entry.text} ${params.entry.url ?? ""}`);
    }
  }

  async open(address) {
    this.loaded = false;
    await this.send("Page.navigate", { url: address });
    await until(address, () => this.loaded);
  }

  async run(code) {
    const { result, exceptionDetails } = await this.send("Runtime.evaluate", {
      expression: code, returnByValue: true, awaitPromise: true,
    });
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
  }

  async key(key, modifiers = 0) {
    const about = {
      key, modifiers, code: key === " " ? "Space" : key, windowsVirtualKeyCode: KEYS[key],
      text: { Enter: "\r", " ": " " }[key],
    };
    await this.send("Input.dispatchKeyEvent", { type: about.text ? "keyDown" : "rawKeyDown", ...about });
    await this.send("Input.dispatchKeyEvent", { type: "keyUp", ...about, text: undefined });
  }

  /// Harfleri tek tek yazar; her harften sonra sayfa kendi işini yapar.
  /// Types the letters one by one; the page does its own work after each.
  async type(text) {
    for (const letter of text) {
      await this.send("Input.dispatchKeyEvent", { type: "keyDown", key: letter, text: letter });
      await this.send("Input.dispatchKeyEvent", { type: "keyUp", key: letter });
    }
  }

  async mouse(type, selector, more = {}) {
    const place = await this.run(`(() => {
      const box = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect();
      return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
    })()`);
    await this.send("Input.dispatchMouseEvent", { type, ...place, ...more });
  }

  async click(selector) {
    for (const type of ["mousePressed", "mouseReleased"]) {
      await this.mouse(type, selector, { button: "left", clickCount: 1 });
    }
  }

  /// Ekran okuyucunun gördüğü, verilen türdeki öğeler.
  /// The items of the given kind that the screen reader sees.
  async reader(role) {
    const { nodes } = await this.send("Accessibility.getFullAXTree");
    return nodes.filter((node) => !node.ignored && node.role?.value === role).map((node) => ({
      name: node.name?.value,
      description: node.description?.value,
      ...Object.fromEntries((node.properties ?? []).map(({ name, value }) => [name, value.value])),
    }));
  }

  async picture() {
    return Buffer.from((await this.send("Page.captureScreenshot", { captureBeyondViewport: true })).data, "base64");
  }
}
