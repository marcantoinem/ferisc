// The trace (see web/sim/sim.cpp): 3 words per cycle. Word 0: GPIO 0..7 at
// bit 0, outputs 8..14 at 8, inputs 8..12 at 15, host SCK, CS, MOSI at 20,
// MISO at 23, IRQ flags at 24. Word 1: the four PCs, 8 bits each. Word 2:
// uio_oe at 0, enable at 8, stalls at 12. No DOM: tested in Node.
import { TRACE_WORDS } from "../ferisc.js";

export const SIGNALS = [];
for (let g = 0; g < 8; g++) SIGNALS.push({ id: g, label: `GPIO ${g}`, word: 0, shift: g, width: 1, oe: g });
for (let g = 8; g < 15; g++) SIGNALS.push({ id: g, label: `GPIO ${g} out`, word: 0, shift: g, width: 1 });
for (let g = 8; g < 13; g++) SIGNALS.push({ id: 100 + g, label: `GPIO ${g} in`, word: 0, shift: g + 7, width: 1 });
["SCK", "CS", "MOSI", "MISO"].forEach((name, i) =>
  SIGNALS.push({ id: 200 + i, label: `host ${name}`, word: 0, shift: 20 + i, width: 1, host: true }));
for (let i = 0; i < 8; i++) SIGNALS.push({ id: 300 + i, label: `IRQ ${i}`, word: 0, shift: 24 + i, width: 1 });
for (let n = 0; n < 4; n++) SIGNALS.push({ id: 400 + n, label: `SM${n} PC`, word: 1, shift: 8 * n, width: 8, sm: n });
for (let n = 0; n < 4; n++) SIGNALS.push({ id: 500 + n, label: `SM${n} stall`, word: 2, shift: 12 + n, width: 1, sm: n });

const ORDER = new Map(SIGNALS.map((s, i) => [s.id, i]));
export const signal = (id) => SIGNALS[ORDER.get(id)];

/** Row ids in the order of SIGNALS, without duplicates or unknown ids. */
export const sortRows = (ids) => [...new Set(ids)].filter((id) => ORDER.has(id)).sort((a, b) => ORDER.get(a) - ORDER.get(b));

/** The rows shown for an example: its own and the PC of each state machine it runs (the host's SPI is in Signals). */
export function defaultRows(state) {
  return sortRows([...state.rows, ...state.sms.filter((s) => s.used).map((s) => 400 + s.sm)]);
}

/** Value of `sig` at cycle `c` of trace `t` ({words, capacity}). */
export function value(t, c, sig) {
  const w = t.words[(c % t.capacity) * TRACE_WORDS + sig.word];
  return (w >>> sig.shift) & ((1 << sig.width) - 1);
}

/** Whether the chip drives `sig` at cycle `c` (always for outputs). */
export function driven(t, c, sig) {
  if (sig.oe === undefined) return true;
  return (t.words[(c % t.capacity) * TRACE_WORDS + 2] >>> sig.oe) & 1;
}

/** Cycles still in the trace: [first, end). */
export const traceRange = (t) => [Math.max(0, t.written - t.capacity), t.written];

/** Pins at the last cycle traced: [{gpio, name, level, driven, input}] and the host lines. */
export function pinsNow(t) {
  if (!t.written) return null;
  const i = ((t.written - 1) % t.capacity) * TRACE_WORDS;
  const w0 = t.words[i], oe = t.words[i + 2] & 0xff;
  const pins = [];
  for (let g = 0; g < 15; g++) {
    pins.push({ gpio: g, name: g < 8 ? `uio${g}` : `uo${g - 8}`, level: (w0 >>> g) & 1, driven: g >= 8 || ((oe >> g) & 1) === 1, input: false });
  }
  for (let g = 8; g < 13; g++) pins.push({ gpio: g, name: `ui${g - 5}`, level: (w0 >>> (g + 7)) & 1, driven: true, input: true });
  const host = ["SCK", "CS", "MOSI", "MISO"].map((name, k) => ({ name, level: (w0 >>> (20 + k)) & 1 }));
  return { pins, host };
}

/** Grid step of the time axis: 1, 2 or 5 times a power of ten, about `px` pixels apart. */
export function tickStep(span, width, px = 110) {
  const raw = span / Math.max(2, width / px);
  const p = Math.pow(10, Math.floor(Math.log10(raw)));
  return [1, 2, 5, 10].map((m) => m * p).find((s) => s >= raw) ?? raw;
}

/**
 * Runs of equal values of `sig` in [begin, end): [[start, end, value]].
 * A run longer than `limit` cycles is cut, and a run of one cycle covers
 * `skip` cycles (a pixel when zoomed out), so a long trace stays cheap.
 */
export function runs(t, sig, begin, end, limit = Infinity, skip = 1) {
  const out = [];
  let c = begin;
  while (c < end) {
    const v = value(t, c, sig);
    let e = c + 1;
    const stop = Math.min(end, c + limit);
    while (e < stop && value(t, e, sig) === v) e++;
    if (e === c + 1) e = Math.min(end, c + Math.max(1, skip));
    out.push([c, e, v]);
    c = e;
  }
  return out;
}

/**
 * What each block did over the `window` cycles up to cycle `c`: per state
 * machine whether it is enabled, took instructions (its PC moved), is
 * stalled at `c` and its PC there; whether the host clocked SPI; which
 * GPIOs moved. Null when `c` is not in the trace.
 */
export function activity(t, c, window = 64) {
  const [first, end] = traceRange(t);
  if (c == null || c < first || c >= end) return null;
  const at = (k, w) => t.words[(k % t.capacity) * TRACE_WORDS + w];
  const w1 = at(c, 1), w2 = at(c, 2);
  const moved = [0, 0, 0, 0];
  let sck = 0, pins = 0;
  for (let k = Math.max(first + 1, c - window + 1); k <= c; k++) {
    const pc = at(k, 1) ^ at(k - 1, 1);
    for (let n = 0; n < 4; n++) if ((pc >>> (8 * n)) & 0xff) moved[n] = 1;
    const w0 = at(k, 0) ^ at(k - 1, 0);
    sck |= (w0 >>> 20) & 1;
    pins |= w0 & 0xfffff;
  }
  return {
    sms: moved.map((m, n) => ({ on: !!((w2 >>> (8 + n)) & 1), moving: !!m, stalled: !!((w2 >>> (12 + n)) & 1), pc: (w1 >>> (8 * n)) & 0xff })),
    host: !!sck,
    pins,
  };
}
