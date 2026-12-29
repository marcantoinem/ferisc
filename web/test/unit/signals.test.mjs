import { test } from "node:test";
import assert from "node:assert/strict";
import { TRACE_WORDS } from "../../app/ferisc.js";
import { SIGNALS, signal, sortRows, defaultRows, value, driven, traceRange, pinsNow, tickStep, runs } from "../../app/lib/signals.js";

/** A trace of `capacity` cycles filled by `fill(cycle) -> [w0, w1, w2]`, `written` cycles recorded. */
function trace(capacity, written, fill) {
  const words = new Uint32Array(capacity * TRACE_WORDS);
  for (let c = Math.max(0, written - capacity); c < written; c++) words.set(fill(c), (c % capacity) * TRACE_WORDS);
  return { capacity, written, words };
}

test("signal ids are unique and sorted rows follow the table", () => {
  assert.equal(new Set(SIGNALS.map((s) => s.id)).size, SIGNALS.length);
  assert.deepEqual(sortRows([400, 8, 200, 8, 9999]), [8, 200, 400]);
  assert.equal(signal(401).label, "SM1 PC");
});

test("default rows: the example's, a PC per used state machine, the host", () => {
  const state = { rows: [8], sms: [{ sm: 0, used: true }, { sm: 1, used: false }, { sm: 2, used: true }, { sm: 3, used: false }] };
  assert.deepEqual(defaultRows(state), [8, 400, 402]);
});

test("values, wrap-around and drive", () => {
  // GPIO 3 toggles every cycle, driven on even cycles; SM1 PC = cycle.
  const t = trace(16, 40, (c) => [(c & 1) << 3, (c & 0xff) << 8, (c & 1 ? 0 : 1) << 3]);
  assert.deepEqual(traceRange(t), [24, 40]);
  assert.equal(value(t, 33, signal(3)), 1);
  assert.equal(value(t, 34, signal(3)), 0);
  assert.equal(value(t, 39, signal(401)), 39);
  assert.equal(driven(t, 34, signal(3)), 1);
  assert.equal(driven(t, 35, signal(3)), 0);
  assert.equal(driven(t, 35, signal(8)), true, "outputs are always driven");
});

test("pins now", () => {
  assert.equal(pinsNow({ capacity: 4, written: 0, words: new Uint32Array(12) }), null);
  // GPIO 0 high and driven, GPIO 1 high not driven, output 8 high, input 9 high, CS high.
  const t = trace(4, 3, () => [1 | 2 | (1 << 8) | (1 << 16) | (1 << 21), 0, 1]);
  const { pins, host } = pinsNow(t);
  assert.deepEqual(pins[0], { gpio: 0, name: "uio0", level: 1, driven: true, input: false });
  assert.deepEqual(pins[1], { gpio: 1, name: "uio1", level: 1, driven: false, input: false });
  assert.equal(pins[8].name, "uo0");
  assert.equal(pins[8].level, 1);
  assert.deepEqual(pins.find((p) => p.input && p.gpio === 9), { gpio: 9, name: "ui4", level: 1, driven: true, input: true });
  assert.deepEqual(host.map((h) => h.level), [0, 1, 0, 0]);
});

test("time axis steps", () => {
  assert.equal(tickStep(1000, 1100), 100);
  assert.equal(tickStep(1000, 550), 200);
  assert.equal(tickStep(3, 1100, 110), 0.5);
});

test("runs of equal values", () => {
  const t = trace(64, 20, (c) => [0, (c < 5 ? 1 : c < 12 ? 2 : 3), 0]);
  const pc0 = signal(400);
  assert.deepEqual(runs(t, pc0, 0, 20), [[0, 5, 1], [5, 12, 2], [12, 20, 3]]);
  assert.deepEqual(runs(t, pc0, 0, 20, 4), [[0, 4, 1], [4, 5, 1], [5, 9, 2], [9, 12, 2], [12, 16, 3], [16, 20, 3]]);
  const fast = trace(64, 20, (c) => [0, c, 0]);
  assert.deepEqual(runs(fast, pc0, 0, 10, Infinity, 4), [[0, 4, 0], [4, 8, 4], [8, 10, 8]]);
});

test("activity: which state machines took instructions, which stalled, the host's clock", async () => {
  const { activity } = await import("../../app/lib/signals.js");
  // 4 cycles: SM0 enabled and moving, SM1 enabled and stalled, SCK toggles once.
  const rows = [
    [0, 0x00000001, 0x0300 | 0x2000],
    [1 << 20, 0x00000002, 0x0300 | 0x2000],
    [0, 0x00000003, 0x0300 | 0x2000],
    [0, 0x00000003, 0x0300 | 0x2000],
  ];
  const t = { words: Uint32Array.from(rows.flat()), capacity: 4, written: 4 };
  const a = activity(t, 3, 8);
  assert.deepEqual(a.sms.map((s) => [s.on, s.moving, s.stalled]), [[true, true, false], [true, false, true], [false, false, false], [false, false, false]]);
  assert.equal(a.sms[0].pc, 3);
  assert.equal(a.host, true);
  assert.equal(activity(t, 3, 1).host, false, "SCK did not move in the last cycle");
  assert.equal(activity(t, 9), null);
});
