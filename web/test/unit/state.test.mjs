import { test } from "node:test";
import assert from "node:assert/strict";
import { fromExample, sourceKey, runConfig, wordsText, setupOf, txText, setTxText, checkTitle, checkChoices, removeDecoder, waveRuns, smName, smLabel, switchLang, Store, ASM_TEMPLATE } from "../../app/lib/state.js";

const example = {
  id: "uart", title: "UART", about: "",
  sms: [
    { sm: 0, title: "uart::tx", lang: "rust", program: "fn tx() {}", call: "tx(8)", clkdiv: 1, init: ["set pins, 1"], pins: { out_base: 8, set_base: 8, side_base: 0, in_base: 0, jmp_pin: 0 } },
    { sm: 1, title: "", lang: "asm", program: "nop", call: "", clkdiv: 0, init: [], pins: { out_base: 0, set_base: 0, side_base: 0, in_base: 8, jmp_pin: 8 } },
  ],
  pads: [{ gpio: 8, mode: "wire", source: 8 }],
  tx: [{ sm: 0, words: [1] }, { sm: 2, words: [2] }],
  run: 5000, rows: [8, 108],
  decoders: [{ type: "uart", rx: 8, bit: 16 }], device: null, device_auto: false,
  checks: [{ kind: "frames", decoder: 0, expect: "1" }],
};

test("an example becomes four state machines and sixteen pads", () => {
  const s = fromExample(example);
  assert.equal(s.sms.length, 4);
  assert.deepEqual(s.sms.map((x) => x.used), [true, true, false, false]);
  assert.equal(s.pads.length, 16);
  assert.deepEqual(s.pads[8], { gpio: 8, mode: "wire", source: 8, half: 100, phase: 0 });
  assert.equal(s.pads[0].mode, "high");
  // A copy: editing the state leaves the example alone.
  s.sms[0].init.push("nop");
  s.sms[0].pins.out_base = 3;
  assert.deepEqual(example.sms[0].init, ["set pins, 1"]);
  assert.equal(example.sms[0].pins.out_base, 8);
});

test("runConfig keeps used machines, their TX words and the test bench", () => {
  const state = fromExample(example);
  const c = runConfig(state, example);
  assert.deepEqual(c.sms.map((s) => s.sm), [0, 1]);
  assert.deepEqual(c.tx, [{ sm: 0, text: "1" }]);
  assert.equal(c.run, 5000);
  assert.deepEqual(c.checks, [{ kind: "frames", decoder: 0, expect: "1" }]);
  assert.equal(c.device_auto, false);
  // The test bench is a copy too.
  state.checks[0].expect = "2";
  assert.equal(example.checks[0].expect, "1");
  // A program from the build server goes with its state machine.
  const built = runConfig(state, example, { built: (s) => (s.sm === 0 ? { ok: true, words: [7] } : null) });
  assert.deepEqual(built.sms.map((s) => s.built?.words), [[7], undefined]);
});

test("words as text, and setups from a catalog", () => {
  assert.equal(wordsText([5, 12, 3]), "5 12 3");
  assert.equal(wordsText([102, 101, 114, 10]), "'fer' 10");
  assert.equal(wordsText([0xa5000000, 65]), "0xa5000000 65");
  assert.equal(wordsText([]), "");
  const catalog = [{ type: "uart", params: [{ key: "rx", kind: "row" }, { key: "bit", kind: "num", value: 16 }] }];
  assert.deepEqual(setupOf(catalog, "uart"), { type: "uart", rx: 8, bit: 16 });
  assert.deepEqual(setupOf(catalog, "uart", { rx: 108 }), { type: "uart", rx: 108, bit: 16 });
});

test("sourceKey changes with what a build depends on", () => {
  const s = fromExample(example).sms[0];
  const k = sourceKey(s);
  assert.equal(sourceKey({ ...s, init: ["nop"] }), k, "start-up instructions are not part of the program");
  assert.notEqual(sourceKey({ ...s, call: "tx(9)" }), k);
  assert.notEqual(sourceKey({ ...s, pins: { ...s.pins, out_base: 1 } }), k);
});

test("names", () => {
  const sms = fromExample(example).sms;
  assert.deepEqual(sms.map(smName), ["uart::tx", "assembly", "idle", "idle"]);
  sms[0].title = "";
  assert.equal(smName(sms[0]), "tx");
  assert.equal(smLabel(sms[0]), "tx(8)");
});

test("switching language keeps the built listing or starts from a template", () => {
  const s = fromExample(example).sms[0];
  switchLang(s, "asm", "set pins, 1\n");
  assert.equal(s.lang, "asm");
  assert.equal(s.program, "; built from tx(8)\nset pins, 1\n");
  switchLang(s, "rust");
  assert.equal(s.call, "square(8)");
  switchLang(s, "asm");
  assert.equal(s.program, ASM_TEMPLATE);
});

test("Store keeps one state per example and survives bad data", () => {
  const map = new Map();
  const storage = { getItem: (k) => map.get(k) ?? null, setItem: (k, v) => map.set(k, v) };
  const store = new Store(storage, "k");
  assert.equal(store.last(), null);
  store.put(fromExample(example));
  assert.equal(store.last(), "uart");
  assert.equal(store.get("uart").run, 5000);
  map.set("k", "{not json");
  assert.equal(store.get("uart"), null);
  assert.equal(new Store(undefined).last(), null, "no storage at all");
  new Store({ getItem: () => null, setItem: () => { throw new Error("full"); } }).put(fromExample(example));
});

test("an unchanged Rust example uses what the macro built", async () => {
  const { prebuilt } = await import("../../app/lib/state.js");
  const pins = { out_base: 8, set_base: 8, side_base: 0, in_base: 0, jmp_pin: 0 };
  const ex = { sms: [{ sm: 0, lang: "rust", program: "fn tx() {}", call: "tx(8)", clkdiv: 1, pins, built: { ok: true, words: [1] } }] };
  const s = { sm: 0, lang: "rust", program: "fn tx() {}", call: "tx(8)", clkdiv: 1, pins: { ...pins }, used: true };
  assert.deepEqual(prebuilt(s, ex), { ok: true, words: [1] });
  assert.equal(prebuilt({ ...s, call: "tx(7)" }, ex), null);
  assert.equal(prebuilt({ ...s, clkdiv: 2 }, ex), null);
  assert.equal(prebuilt({ ...s, program: "fn tx() { }" }, ex), null);
  assert.equal(prebuilt({ ...s, sm: 1 }, ex), null);
  assert.equal(prebuilt({ ...s, lang: "asm" }, ex), null);
});

test("the #[program] functions of a source, for the call list", async () => {
  const { rustPrograms } = await import("../../app/lib/state.js");
  assert.deepEqual(rustPrograms("#[program(set_count = 1)]\nfn blink(half: u8) {}\n#[fragment]\nfn f() {}\n#[program(\n    shift(autopull, out_right = false),\n    crc_poly = 0x4599 << 1,\n    timing(steps = [8, 9]),\n)]\npub fn tx(bit_steps: u8, len: u32) {}\n#[program] pub(crate) fn rx() {}"), [
    { name: "blink", params: [{ name: "half", type: "u8" }] },
    { name: "tx", params: [{ name: "bit_steps", type: "u8" }, { name: "len", type: "u32" }] },
    { name: "rx", params: [] },
  ]);
  // Every program of the library is found.
  const { readdir, readFile } = await import("node:fs/promises");
  const dir = new URL("../../../software/ferisc/src/programs/", import.meta.url);
  for (const f of await readdir(dir)) {
    const src = await readFile(new URL(f, dir), "utf8");
    assert.equal(rustPrograms(src).length, (src.match(/^#\[program/gm) ?? []).length, f);
  }
});

const DECODERS = [{ type: "uart", name: "UART", params: [] }, { type: "spi", name: "SPI", params: [] }];

test("the host's TX words of a state machine are one line of text", () => {
  const s = fromExample(example);
  assert.equal(txText(s, 0), "1");
  assert.equal(txText(s, 1), "");
  setTxText(s, 1, "'hi'");
  setTxText(s, 0, "2 3");
  assert.equal(txText(s, 1), "'hi'");
  assert.equal(txText(s, 0), "2 3");
  assert.equal(s.tx.filter((t) => t.sm === 0).length, 1);
});

test("checks: titles, what can be added, and a removed decoder takes its checks", () => {
  const s = fromExample(example);
  s.decoders.push({ type: "spi" });
  assert.deepEqual(checkChoices(s, DECODERS).map((c) => c.title), [
    "UART frames", "SPI frames",
    "RX FIFO 0", "RX FIFO 0 top bytes", "RX FIFO 0 low bytes",
    "RX FIFO 1", "RX FIFO 1 top bytes", "RX FIFO 1 low bytes",
    "SM0 timing contract", "SM1 timing contract",
    "GPIO 8 out timing", "GPIO 8 in timing",
    "GPIO 8 out waveform", "GPIO 8 in waveform",
  ]);
  s.shown = [9, 200, 400];
  assert.deepEqual(checkChoices(s, DECODERS).map((c) => c.title).slice(-3), ["GPIO 9 out timing", "host SCK timing", "GPIO 9 out waveform"],
    "pins among the rows shown; the host's lines have timing rules, no reference waveform");
  assert.deepEqual(waveRuns("1 123, 0 128, 1 5"), [[1, 123], [0, 128], [1, 5]]);
  assert.deepEqual(waveRuns(""), []);
  s.checks.push({ kind: "frames", decoder: 1, expect: "2" }, { kind: "rx", sm: 1, field: "top", expect: "3" });
  removeDecoder(s, 0);
  assert.deepEqual(s.decoders, [{ type: "spi" }]);
  assert.deepEqual(s.checks, [{ kind: "frames", decoder: 0, expect: "2" }, { kind: "rx", sm: 1, field: "top", expect: "3" }]);
  assert.deepEqual(s.checks.map((c) => checkTitle(c, s, DECODERS)), ["SPI frames", "RX FIFO 1 top bytes"]);
  assert.equal(checkTitle({ kind: "frames", decoder: 5 }, s, DECODERS), "removed decoder frames");
});

test("setPath sets a value by a dotted path", async () => {
  const { setPath } = await import("../../app/lib/state.js");
  const s = { device: { bit: 16 }, tx: [{ sm: 0, text: "" }] };
  setPath(s, "device.bit", 12);
  setPath(s, "tx.0.text", "'hi'");
  setPath(s, "new.key", 1);
  assert.deepEqual(s, { device: { bit: 12 }, tx: [{ sm: 0, text: "'hi'" }], new: { key: 1 } });
});
