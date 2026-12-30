// A static server for the simulator, with no dependencies:
//   node serve.mjs            serves dist/ on http://localhost:8000
//   node serve.mjs --dev      serves app/ over dist/: edits to the page's
//                             files show on reload, no make needed (the
//                             wasm files still come from dist/)
//   node serve.mjs --port 0   any free port (the address is printed)
// Also used by test/e2e.test.mjs (import { serve }).
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL(".", import.meta.url));
const TYPES = {
  ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm",
  ".json": "application/json", ".svg": "image/svg+xml", ".png": "image/png",
};

/** Starts a server over these folders (first match wins); resolves to {server, url}. */
export function serve({ roots = [join(here, "dist")], port = 8000, host = "127.0.0.1" } = {}) {
  const server = createServer(async (req, res) => {
    const path = normalize(decodeURIComponent(new URL(req.url, "http://x").pathname)).replace(/^([/\\])+/, "");
    if (path.startsWith("..")) return void res.writeHead(403).end();
    // A static host has no build server: say so instead of a 404 the
    // browser would log (the page then builds Rust itself).
    if (path === "api/info") {
      return void res.writeHead(200, { "content-type": "application/json" }).end('{"state":"none"}');
    }
    const file = path === "" || path === "." ? "index.html" : path;
    for (const root of roots) {
      try {
        const body = await readFile(join(root, file));
        res.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream", "cache-control": "no-store" });
        return void res.end(body);
      } catch { /* next root */ }
    }
    res.writeHead(404).end("not found");
  });
  return new Promise((resolve) => server.listen(port, host, () =>
    resolve({ server, url: `http://${host}:${server.address().port}/` })));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const args = process.argv.slice(2);
  const at = args.indexOf("--port");
  const roots = args.includes("--dev") ? [join(here, "app"), join(here, "dist")] : [join(here, "dist")];
  const { url } = await serve({ roots, port: at >= 0 ? +args[at + 1] : 8000 });
  console.log(`ferisc simulator on ${url}${args.includes("--dev") ? " (app/ over dist/)" : ""}`);
}
