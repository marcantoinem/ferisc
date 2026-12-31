// A running build server (web/server), through its API and through the
// page it serves. Skipped unless FERISC_SERVER gives its address:
//   cargo run --release --manifest-path web/server/Cargo.toml   (once ready)
//   FERISC_SERVER=http://127.0.0.1:8080 node --test test/server.test.mjs
import { test, before, after } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { Remote } from "../app/lib/remote.js";

const base = process.env.FERISC_SERVER?.replace(/\/$/, "");
let chromium = null;
try {
  ({ chromium } = createRequire(import.meta.url)("playwright"));
} catch { /* the page test is skipped */ }
const skip = base ? false : "FERISC_SERVER is not set";
const programs = new URL("../../software/ferisc/src/programs/", import.meta.url);
const remote = new Remote(globalThis.fetch, base);

const SQUARE = `use ferisc::prelude::*;

#[program(set_count = 1)]
fn square(half: u8) {
    assert!(half >= 2, "square: half of 2 or more");
    let steps = (half as u32).leading_zeros(); // any Rust: it is rustc
    loop {
        set(pins, 1).delay(half - 1);
        set(pins, 0).delay((steps - 24) as u8);
    }
}
`;

before(async () => {
  if (skip) return;
  assert.equal(await remote.probe(), "ready", "the server is ready");
});

test("library programs build like the macro builds them", { skip }, async () => {
  // Every Rust example: the same answer as what the macro built into the page.
  const dist = new URL("../dist/", import.meta.url);
  const { default: createChip } = await import(new URL("chip.js", dist));
  const { loadFerisc } = await import(new URL("ferisc.js", dist));
  const { core } = await loadFerisc(createChip, (name) => readFile(new URL(name, dist)));
  for (const ex of core.call("examples")) {
    for (const sm of ex.sms.filter((x) => x.lang === "rust")) {
      const a = await remote.build(sm);
      assert.equal(a.cargo, true, `${ex.id} SM${sm.sm}: ${JSON.stringify(a.errors)}`);
      const { cargo, build_ms, ...rest } = a;
      assert.deepEqual(rest, sm.built, `${ex.id} SM${sm.sm}`);
    }
  }
  // Programs with full Rust.
  for (const [file, call] of [["ethernet.rs", "tx()"], ["quadrature.rs", "counter()"]]) {
    const r = await remote.build({ program: await readFile(new URL(file, programs), "utf8"), call });
    assert.equal(r.ok, true, `${file}: ${JSON.stringify(r.errors)}`);
  }
});

test("rustc errors, panics and the call point at their line", { skip }, async () => {
  const s = { program: SQUARE, call: "square(8)" };
  assert.equal((await remote.build(s)).ok, true);
  const panic = await remote.build({ ...s, call: "square(1)" });
  assert.deepEqual([panic.errors[0].line, panic.errors[0].message], [5, "square: half of 2 or more"]);
  const typo = await remote.build({ ...s, program: SQUARE.replace("set(pins, 0)", "set(pinz, 0)") });
  assert.equal(typo.errors[0].line, 9);
  assert.match(typo.errors[0].message, /`set` destination/);
  const call = await remote.build({ ...s, call: "squar(8)" });
  assert.equal(call.errors[0].line, 0);
  assert.match(call.errors[0].message, /in the call `squar\(8\)`/);
});

test("errors carry rustc's text, the spans and its fixes", { skip }, async () => {
  const s = { program: SQUARE, call: "square(8)", clkdiv: 0, pins: {} };
  const typed = await remote.build({ ...s, program: SQUARE.replace("let steps =", 'let _w: u8 = "x"; let steps =') });
  const e = typed.errors[0];
  assert.deepEqual([e.title, e.code, e.line], ["mismatched types", "E0308", 6]);
  assert.deepEqual(e.marks.map((m) => [m.line, m.primary, m.label]), [[6, true, "expected `u8`, found `&str`"], [6, false, "expected due to this"]]);
  assert.match(e.rendered, /\x1b\[/, "coloured");
  assert.match(e.rendered, /--> .*program\.rs:6:/);
  const semi = await remote.build({ ...s, program: SQUARE.replace("set(pins, 1).delay(half - 1);", "set(pins, 1).delay(half - 1)") });
  const fix = semi.errors[0].fixes[0];
  assert.equal(fix.label, "add `;` here");
  assert.deepEqual(fix.edits, [{ line: 8, column: 37, end_line: 8, end_column: 37, text: ";" }]);
});

test("the sandbox: no network, no writes, no home directories", { skip }, async () => {
  const probe = SQUARE.replace(
    'assert!(half >= 2, "square: half of 2 or more");',
    'let net = std::net::TcpStream::connect("1.1.1.1:80").is_ok(); let write = std::fs::write("/tmp/../etc/ferisc", "x").is_ok(); panic!("net {net} write {write}");',
  );
  const a = await remote.build({ program: probe, call: "square(8)" });
  assert.equal(a.errors[0].message, "net false write false");
});

let browser;
after(() => browser?.close());

test("the page builds Rust with cargo as it is typed, and runs it", { skip: skip || (chromium ? false : "playwright is not installed") }, async () => {
  browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  await page.goto(base + "/");
  await page.waitForSelector("body[data-ready=true]");
  const app = (fn, arg) => page.evaluate(fn, arg);
  /** Does `action` and waits for the build, and the run, that follows. */
  async function updated(action) {
    const n = await app(() => globalThis.ferisc.updates);
    await action();
    await page.waitForFunction((n) => globalThis.ferisc.updates > n, n);
  }
  const edit = (from, to) => app(([from, to]) => {
    const ed = document.getElementById("editor");
    ed.value = from === null ? to : ed.value.replace(from, to);
    ed.dispatchEvent(new Event("input"));
  }, [from, to]);
  const ran = () => app(() => globalThis.ferisc.status === "ran" && globalThis.ferisc.programs[0].words.length);

  assert.equal(await page.innerText("#builder span"), "cargo");
  await updated(() => page.selectOption("#example", "blink"));
  // A program only cargo builds: typed in, it builds and runs.
  await updated(async () => {
    await edit(null, SQUARE);
    await page.fill("#call", "square(8)");
  });
  assert.equal(await ran(), 2);
  assert.match(await page.innerText("#verdict"), /✓ SM0 2 w/);
  await updated(() => page.fill("#call", "square(1)"));
  assert.match(await page.innerText("#errors div"), /^line 5:5 · square: half of 2 or more/);
  assert.match(await page.innerText("#verdict"), /✗ 1 error in SM0/);
  // A rustc error: its text, a squiggle under the span, and a fix that applies.
  await page.fill("#call", "square(8)");
  await updated(() => edit("set(pins, 1).delay(half - 1);", "set(pins, 1).delay(half - 1)"));
  assert.match(await page.innerText("#errors .rustc"), /^line 8:37 · error: expected `;`, found `set`\n\s*--> program\.rs:8:37/);
  assert.equal(await page.locator("#hl > div:nth-child(8) .squiggle:not(.second)").count(), 1);
  assert.equal(await page.getAttribute("#gutter .bad", "title"), "expected `;`, found `set`");
  await updated(() => page.click("#errors .fix"));
  assert.match(await page.inputValue("#editor"), /delay\(half - 1\);\n/);
  assert.equal(await ran(), 2);
  assert.equal(await page.locator("#errors .error").count(), 0);
  // An edit that changes no word builds and runs again; a wrong one says so.
  await updated(() => edit("#[program(set_count = 1)]", "#[program(set_count = 1)] // same program"));
  assert.equal(await ran(), 2);
  await updated(() => edit("set(pins, 0).delay", "frob();\n        set(pins, 0).delay"));
  assert.match(await page.innerText("#errors .rustc"), /cannot find function `frob`/);
  await updated(() => page.selectOption("#example", "__reset"));
  assert.equal(await app(() => globalThis.ferisc.status), "ran");
  assert.deepEqual(errors, []);
});
