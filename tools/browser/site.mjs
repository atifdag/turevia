// Derlenen örnek uygulamayı testlere sunar. PAGES sayfaların klasörü, SERVER sayfayı sunucuda
// hazırlayan programdır.
// Serves the built example app to the tests. PAGES is the folder of the pages, SERVER the program
// that prepares the page on the server.

import { execFile } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, normalize } from "node:path";
import { promisify } from "node:util";
import { gzipSync } from "node:zlib";

const { PAGES, SERVER, PORT } = process.env;
if (!PAGES || !SERVER) throw new Error("PAGES ve SERVER değerlerini verin.");
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".woff2": "font/woff2", ".mp4": "video/mp4", ".jpg": "image/jpeg", ".svg": "image/svg+xml" };
const draw = promisify(execFile);

// Dosyalar bir kez sıkıştırılır; sayfalar aynı anda açılınca büyük dosya testleri bekletmez.
// The files are compressed once, so a big file does not hold up tests that open pages together.
const files = new Map();
const load = (file) => {
  if (!files.has(file)) files.set(file, gzipSync(readFileSync(file), { level: 1 }));
  return files.get(file);
};

// Safari videoyu yalnız istediği parça gelince oynatır.
// Safari plays a video only when the part it asked for arrives.
const film = (body, range, answer) => {
  const headers = { "content-type": "video/mp4", "accept-ranges": "bytes" };
  const asked = /^bytes=(\d+)-(\d*)$/.exec(range ?? "");
  if (!asked) return answer.writeHead(200, headers).end(body);
  const [first, last] = [Number(asked[1]), Math.min(Number(asked[2] || Infinity), body.length - 1)];
  headers["content-range"] = `bytes ${first}-${last}/${body.length}`;
  answer.writeHead(206, headers).end(body.subarray(first, last + 1));
};

// /csr/ yalnız tarayıcıda çizilen, /hydrate/ sunucunun hazırladığı sayfadır.
// /csr/ is the page drawn only in the browser, /hydrate/ the one prepared by the server.
createServer(async (request, answer) => {
  const { pathname, search } = new URL(request.url, "http://localhost");
  const file = join(PAGES, normalize(pathname.endsWith("/") ? `${pathname}index.html` : pathname));
  if (!existsSync(file)) return answer.writeHead(404).end();
  if (extname(file) === ".mp4") return film(readFileSync(file), request.headers.range, answer);
  let body = load(file);
  if (pathname === "/hydrate/") {
    const { headers } = request;
    const languages = headers["test-language"] ?? headers["accept-language"] ?? "";
    const { stdout } = await draw(SERVER, [search.slice(1), languages]);
    body = gzipSync(readFileSync(file, "utf8").replace("<body>", () => `<body>${stdout.trim()}`));
  }
  const type = TYPES[extname(file)] ?? "text/plain";
  answer.writeHead(200, { "content-type": type, "content-encoding": "gzip" }).end(body);
}).listen(Number(PORT), "127.0.0.1");
