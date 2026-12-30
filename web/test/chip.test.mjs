// The simulator without a page, in Node: the real chip (chip.wasm) driven
// by the core (ferisc_web.wasm) the way the page drives it. Every example
// runs its test bench, and the pins are checked independently of the
// core's decoders where it matters. Needs web/dist (make -C web):
//   node --test test/chip.test.mjs
import { test } from "node:test";
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
const dist = new URL("../dist/", import.meta.url);
const { default: createChip } = await import(new URL("chip.js", dist));
const { loadFerisc, TRACE_WORDS } = await import(new URL("ferisc.js", dist));
const { chip, core } = await loadFerisc(createChip, (name) => readFile(new URL(name, dist)));
const { fromExample, runConfig } = await import(new URL("lib/state.js", dist));
const examples = Object.fromEntries(core.call("examples").map((e) => [e.id, e]));

/** Runs an example's test bench as the page does without a build server. */
function run(id, change = (state) => state) {
  const state = change(fromExample(examples[id]));
  return { state, ...core.call("run", { config: runConfig(state, examples[id]) }) };
}

const lines = (answer) => answer.map((l) => l.text);
const consoleLine = (text) => lines(core.call("console", { text }).lines).join("\n");
const rx = (sm) => lines(core.call("rx", { sm })).map((l) => parseInt(l.match(/→ (0x[0-9a-f]+)/)?.[1] ?? "NaN", 16));

/** (level, length) runs of trace bit `bit` over the last `n` cycles. */
function runs(bit, n) {
  const t = chip.trace();
  const out = [];
  for (let c = Math.max(0, t.written - Math.min(n, t.capacity)); c < t.written; c++) {
    const v = (t.words[(c % t.capacity) * TRACE_WORDS] >>> bit) & 1;
    if (out.length && out[out.length - 1][0] === v) out[out.length - 1][1]++;
    else out.push([v, 1]);
  }
  return out;
}

test("every example builds, runs and passes its checks", () => {
  for (const id of Object.keys(examples)) {
    const r = run(id);
    assert.deepEqual(r.errors, [], id);
    assert.equal(r.cycles, examples[id].run, id);
    for (const c of r.checks) assert.ok(c.ok, `${id}: ${c.title}: expected ${c.expected}, got ${c.got} ${c.note}`);
  }
  const checked = Object.values(examples).filter((e) => e.checks.length).map((e) => e.id);
  assert.deepEqual(checked, ["four", "blink", "counter", "uart", "uart-rx", "spi", "ws2812", "ps2", "nec", "dmx512", "i2c", "i2c-eeprom", "ethernet", "ethernet-rx"]);
});

test("the host reads the chip's id over SPI", () => {
  run("blink");
  assert.equal(consoleLine("read id"), "0x26 → 0x4652000c  (1179779084)");
  assert.equal(consoleLine("read crcpoly1"), "0x51 → 0x04c11db7  (79764919)", "the reset value: CRC-32 of IEEE 802.3");
});

test("blink: the period follows the call and CLKDIV", () => {
  run("blink");
  chip.run(1000);
  // set pins with [31]: 32 steps of 4 cycles high, 32 low.
  const r = runs(8, 2000).slice(1, -1);
  assert.ok(r.length >= 6);
  for (const [, len] of r) assert.equal(len, 128);
});

test("ws2812: pulse widths on the pin", () => {
  run("ws2812");
  // High pulses: 3 steps (24 cycles) for a 0, 7 steps (56 cycles) for a 1.
  const highs = runs(8, 1e6).filter(([l]) => l === 1).map(([, n]) => n);
  const bits = highs.map((n) => (n === 56 ? 1 : n === 24 ? 0 : `bad ${n}`)).join("");
  assert.equal(bits, [0x00ff00, 0xff0000, 0x0000ff].map((w) => w.toString(2).padStart(24, "0")).join(""));
});

test("timing rules: the datasheet's limits on every bit, and the first bit out of them", () => {
  const timing = (expect) => (s) => ({ ...s, checks: [{ kind: "timing", row: 8, expect }] });
  let [c] = run("ws2812", timing("")).checks;
  assert.equal(c.ok, false);
  assert.equal(c.accept, "high 400ns..934ns; low 400ns..934ns", "a run proposes the times it gave");
  [c] = run("ws2812", timing(c.accept)).checks;
  assert.ok(c.ok, c.note);
  // T1H of the WS2812 (first version): 0.7 us ± 150 ns. Ours is 0.93 us.
  const r = run("ws2812", timing("T0H: shortest high = 400ns ± 150ns\nT1H: longest high = 700ns ± 150ns"));
  [c] = r.checks;
  assert.equal(c.ok, false);
  assert.equal(c.got, "1 of 2 rules hold");
  assert.deepEqual(c.rules.map((x) => x.ok), [true, false]);
  assert.match(c.note, /^T1H: 933.3 ns at [\d.]+ µs after the start, needs 550..850 ns$/);
  // at and span are the first long pulse on the trace: a 1 bit, high 56 cycles.
  const t = chip.trace();
  const level = (cy) => (t.words[(cy % t.capacity) * TRACE_WORDS] >>> 8) & 1;
  const [a, b] = c.span;
  assert.equal(c.at, a);
  assert.equal(b - a, 56);
  assert.deepEqual([level(a - 1), level(a), level(b - 1), level(b)], [0, 1, 1, 0]);
  assert.equal(c.rules[1].at, a);
  [c] = run("ws2812", timing("high >= 4 parsecs")).checks;
  assert.equal(c.note, "rule 1: 'parsecs' is not a unit (cycles, ns, us, ms, Hz, kHz, MHz)");
});

test("a device that answers: the EEPROM acknowledges its address only, stores and sends back", () => {
  let r = run("i2c-eeprom");
  assert.deepEqual(r.device.log, ["write [0x00] = 0x48", "read [0x00] → 0x48", "read [0x01] → 0x65, NACK: the last"]);
  assert.equal(r.device.memory, "48 65 72 69 73 63  'Herisc'");
  // At another address nothing answers: every byte NACKed, the memory as it was.
  r = run("i2c-eeprom", (s) => { s.device.address = 0x51; return s; });
  const [frames, fifo, memory] = r.checks;
  assert.ok(frames.ok === false && fifo.ok === false && memory.ok === false);
  assert.deepEqual(r.device.log, []);
  assert.equal(memory.got, "66 65 72 69 73 63  'ferisc'");
  // Written bytes NACKed; read bytes all ones (nothing drives SDA), the controller's own ACK then NACK.
  assert.equal(fifo.got, "00000141 00000001 00000091 00000141 00000001 00000143 000001fe 000001ff");
  // The device lets go of SDA when the run ends: the bus is high again.
  run("i2c-eeprom");
  chip.run(10);
  assert.deepEqual(runs(0, 5), [[1, 5]]);
});

test("timing contracts: certified as shipped, refused one step late, with the path", () => {
  let r = run("ws2812");
  const contract = r.checks.find((c) => c.title === "SM0 timing contract");
  assert.ok(contract.ok, contract.note);
  // Make it late: one more delay where a pin moves, as the page's experiment does.
  const late = core.call("late", { built: r.programs[0] });
  assert.match(late.listing, /\.side_set|side/);
  r = run("ws2812", (s) => {
    Object.assign(s.sms[0], { lang: "asm", program: late.listing });
    return s;
  });
  assert.deepEqual(r.errors, []);
  const c = r.checks.find((x) => x.title === "SM0 timing contract");
  assert.equal(c.ok, false);
  assert.match(c.note, /^refused: events \d+ steps apart, not in the contract \(path [\d -> ]+\)/);
  assert.ok(c.path.includes(late.address), `${c.path} has ${late.address}`);
  assert.equal(c.accept.length > 0, true, "Accept takes the new timing");
  // The datasheet rules see it too: the late pulses leave their limits.
  assert.ok(r.checks.some((x) => x.title === "timing" && !x.ok), "a timing rule fails");
  // Every example's experiments are well formed.
  for (const ex of Object.values(examples)) {
    for (const x of ex.experiments) assert.ok(x.title && x.look && (x.set || x.late != null), `${ex.id}: ${x.title}`);
  }
});

test("ethernet: the frame and its FCS come back", () => {
  run("ethernet", (s) => ({ ...s, checks: [] })); // a check on RX FIFO 1 would empty it
  const frame = [...Array(16)].map((_, i) => (i * 37 + 5) & 0xff);
  const words = rx(1);
  // The count word sits at index (n + 1) / 32 + 1; n = 8 * (16 + 4).
  const count = 8 * (frame.length + 4);
  const at = Math.floor((count + 1) / 32) + 1;
  assert.equal(words[at], count, `count word at ${at}: ${words.map((x) => x.toString(16))}`);
  const bytes = words.slice(0, at).flatMap((w) => [w & 0xff, (w >>> 8) & 0xff, (w >>> 16) & 0xff, w >>> 24]);
  let crc = 0xffffffff;
  for (const b of frame) {
    crc ^= b;
    for (let k = 0; k < 8; k++) crc = crc & 1 ? (crc >>> 1) ^ 0xedb88320 : crc >>> 1;
  }
  const fcs = ~crc >>> 0;
  assert.deepEqual(bytes.slice(0, 20), [...frame, fcs & 0xff, (fcs >>> 8) & 0xff, (fcs >>> 16) & 0xff, fcs >>> 24]);
});

test("quadrature: the count follows the encoder", () => {
  run("quadrature");
  rx(0); // the count at enable
  // Two samples: one count per 40 cycles (a quarter period of A) between
  // the moments the host queued their words.
  const sample = (wait) => {
    chip.run(wait);
    core.call("tx", { sm: 0, text: "0" });
    const at = chip.cycle();
    chip.run(200);
    return [rx(0)[0], at];
  };
  const [first, t0] = sample(0);
  const [second, t1] = sample(3000);
  const delta = (second - first) | 0;
  assert.ok(Math.abs(delta - (t1 - t0) / 40) <= 2, `forward count ${delta}, expected ${(t1 - t0) / 40}`);
});

test("decoders read the lines of the examples", () => {
  const frames = (id) => {
    const r = run(id);
    return core.call("decode", { setup: r.state.decoders[0], begin: 0, end: chip.trace().written }).map((f) => f.text);
  };
  assert.deepEqual(frames("spi"), ["a5 / a5", "3c / 3c", "81 / 81"]);
  assert.deepEqual(frames("i2c"), ["S", "W 42 A", "10 A", "a5 A", "P"]);
  assert.deepEqual(frames("ws2812"), ["#ff0000", "#00ff00", "#0000ff"]);
  assert.deepEqual(frames("dmx512"), ["00 no stop", "00", "ff", "80", "10", "01"]);
  assert.deepEqual(frames("uart").join(" "), "66 'f' 65 'e' 72 'r' 69 'i' 73 's' 63 'c' 21 '!' 0a");
});

// A protocol the simulator has no decoder or device for is tested with the
// generic ones: bits in a line code, and reference waveforms.

test("no decoder: the Bits decoder reads the Ethernet frame on the wire", () => {
  const r = run("ethernet");
  const wire = r.checks[0];
  assert.equal(wire.title, "Bits frames");
  assert.match(wire.got, /^55 55 55 55 55 55 55 d5 05 2a 4f /, "preamble, start of frame, then the bytes");
  assert.equal(wire.got.split(" ").length, 8 + 16 + 4);
  assert.ok(wire.ok && r.checks[1].ok);
  // Read as most significant bit first, the same line gives other bytes: the check says so.
  const msb = run("ethernet", (s) => { s.decoders[0].order = "msb first"; return s; });
  assert.match(msb.checks[0].got, /^aa aa aa aa aa aa aa ab a0 54 /);
  assert.equal(msb.checks[0].note, "differs at #1");
});

test("no device: the Bits device sends an Ethernet frame to the receiver alone", () => {
  const loop = run("ethernet");
  const r = run("ethernet", (s) => {
    s.sms[0].used = false; // no transmitter: the board sends
    s.pads[12] = { ...s.pads[12], mode: "low" };
    s.device = { type: "line", pin: 12, bit: 6, code: "manchester", bits: 8, order: "lsb first", idle: "low", data: s.checks[0].expect };
    s.device_auto = true;
    s.decoders[0].line = 112; // what the receiver's pin reads
    return s;
  });
  assert.equal(r.programs[0], null);
  assert.deepEqual([r.checks[0].ok, r.checks[0].got], [true, loop.checks[0].got], "the same bytes on the wire");
  // The same words back, but for the bits left over after the frame: the
  // transmitter ends with a pulse, the device with a low line.
  assert.equal(r.checks[1].got, loop.checks[1].got.replace("80000000", "00000000"));
});

test("no device: the Bits device as a UART sender, start and stop bits in the word", () => {
  // 10 bits a word, idle high: a 0, eight data bits from bit 0, a 1.
  const frame = (ch) => 0x200 | (ch.charCodeAt(0) << 1);
  const r = run("uart-rx", (s) => {
    s.device = { type: "line", pin: 8, bit: 16, code: "nrz", bits: 10, order: "lsb first", idle: "high", data: [..."Bits"].map(frame).join(" ") };
    s.checks[0].expect = "'Bits'";
    return s;
  });
  assert.equal(r.checks[0].got, "42 69 74 73  'Bits'");
  assert.ok(r.checks[0].ok);
});

test("a reference waveform: accepted it passes, and a change says where the pin left it", () => {
  const pin = (expect, change = (s) => s) => run("counter", (s) => change({ ...s, checks: [{ kind: "wave", row: 8, expect }] })).checks[0];
  // No reference yet: not a pass, and what the run got can be accepted.
  const none = pin("");
  assert.deepEqual([none.ok, none.note, none.at], [false, "no reference yet: accept records this waveform", null]);
  assert.match(none.got, /^\d+ edges in 400 cycles$/);
  assert.match(none.accept, /^1 \d, 0 9, 1 9, 0 9, /, "level and cycles: what the Levels device plays");
  assert.equal(pin(none.accept).ok, true);
  // A shorter delay in the program, 5 cycles a count for 9: the pin falls 4 cycles early.
  const faster = (s) => { s.sms[0].program = s.sms[0].program.replace("[7]", "[3]"); return s; };
  const first = +none.accept.match(/^1 (\d)/)[1] - 4;
  const changed = run("counter", (s) => faster({ ...s, checks: [{ kind: "wave", row: 8, expect: none.accept }] }));
  const c = changed.checks[0];
  assert.equal(c.ok, false);
  assert.equal(c.note, `differs ${(first / 60).toFixed(2)} µs after the start (cycle ${first}): 0, expected 1`);
  assert.equal(c.at, changed.start + first);
  assert.equal(pin(c.accept, faster).ok, true);
  // A reference shorter than the run checks only its length.
  assert.equal(pin(`1 ${first}, 0 9`, faster).ok, false);
  assert.equal(pin(`1 ${first}, 0 5`, faster).ok, true);
});

test("a failing check says what it got", () => {
  const r = run("uart", (s) => {
    s.checks[0].expect = "'ferisk!' 10";
    s.tx[0].text = "'fer'";
    return s;
  });
  assert.deepEqual(r.checks.map((c) => [c.ok, c.got, c.note]), [
    [false, "66 65 72  'fer'", "3 of 8 received"],
    [false, "66 65 72  'fer'", "3 of 8 received"],
    [true, "steps between events: 8 (266.7 ns)", "certified: every path keeps the contract"],
  ]);
  assert.equal(r.checks[0].accept, "'fer'");
});

test("a board device that does not send: the check fails", () => {
  const r = run("uart-rx", (s) => ({ ...s, device_auto: false }));
  assert.deepEqual(r.checks.map((c) => [c.ok, c.got]), [[false, "nothing"]]);
});

test("edited Rust needs the build server; build errors carry the state machine and line", () => {
  const rust = run("blink", (s) => {
    s.sms[0].call = "blink(9)";
    return s;
  });
  assert.equal(rust.errors.length, 1);
  assert.match(rust.errors[0].message, /build server/);
  const asm = run("counter", (s) => {
    s.sms[0].program = s.sms[0].program.replace(".wrap_target", ".wrap_target\n    frobnicate pins");
    return s;
  });
  const line = asm.state.sms[0].program.split("\n").findIndex((l) => l.includes("frobnicate")) + 1;
  assert.deepEqual(asm.errors.map((e) => [e.sm, e.line]), [[0, line]]);
  assert.equal(asm.checks, undefined, "nothing ran");
});

test("the console: tx, rx, exec, write, run, errors", () => {
  run("counter");
  rx(0);
  assert.equal(consoleLine("tx 0 7"), "TX0 ← 0x00000007");
  assert.equal(core.call("console", { text: "run 400" }).stopped, null);
  assert.equal(consoleLine("rx 0"), "RX0 → 0x00000007   low byte 7    top byte 0");
  assert.equal(consoleLine("rx 0"), "RX0: empty");
  assert.equal(consoleLine("exec 0 set pins, 1"), "EXEC SM0 0xe001  set pins, 1");
  assert.equal(consoleLine("write clkdiv0 3"), "0x30 ← 0x00000003");
  assert.equal(consoleLine("frobnicate"), "unknown command frobnicate: try help");
  assert.equal(consoleLine("rx 7"), "which state machine? 0 to 3");
  assert.equal(core.call("console", { text: "clear" }).clear, true);
  assert.match(consoleLine("help"), /tx <sm> <words>/);
});

test("speed", (t) => {
  run("blink");
  const t0 = performance.now();
  chip.run(1_000_000);
  t.diagnostic(`${(1e6 / (performance.now() - t0) / 1e3).toFixed(2)} M cycles/s`);
});
