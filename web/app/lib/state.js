// What the page edits: per example, the four state machines (language,
// source, call, pins), the board pads, and the test bench: what the host
// and a board device send, how long to run, the decoders and what to
// expect. Kept per example in a Storage (localStorage in the page). The
// core (web/core) runs it. No DOM: tested in Node.

import { signal } from "./signals.js";

export const PIN_FIELDS = ["out_base", "set_base", "side_base", "in_base", "jmp_pin"];

export const RUST_TEMPLATE = `use ferisc::prelude::*;

/// Toggles the SET pin every \`half\` steps.
#[program(set_count = 1)]
fn square(half: u8) {
    loop {
        set(pins, 1).delay(half - 1);
        set(pins, 0).delay(half - 1);
    }
}
`;

export const ASM_TEMPLATE = "; assembly\n.wrap_target\n    set pins, 1 [7]\n    set pins, 0 [7]\n.wrap\n";

/** A state machine that runs nothing yet; `used` makes it run the Rust template. */
export const blankSm = (sm) => ({
  sm, used: false, lang: "rust", title: "", program: RUST_TEMPLATE, call: "square(8)", clkdiv: 0, init: [],
  pins: { out_base: 0, set_base: 8 + sm, side_base: 0, in_base: 0, jmp_pin: 0 },
});

/**
 * Words as text the core reads back (`0x41 66 'hi'`): runs of characters
 * quoted, small numbers in decimal, the rest in hex.
 */
export function wordsText(words) {
  const plain = (w) => w >= 32 && w < 127 && w !== 39;
  const out = [];
  for (let i = 0; i < words.length;) {
    let j = i;
    while (j < words.length && plain(words[j])) j++;
    if (j - i >= 2) {
      out.push(`'${String.fromCharCode(...words.slice(i, j))}'`);
      i = j;
    } else {
      out.push(words[i] < 256 ? String(words[i]) : "0x" + (words[i] >>> 0).toString(16).padStart(8, "0"));
      i++;
    }
  }
  return out.join(" ");
}

const copy = (v) => JSON.parse(JSON.stringify(v ?? null));

/** The editable state of an example (as the core's `examples` gives it). */
export function fromExample(ex) {
  const sms = [0, 1, 2, 3].map(blankSm);
  for (const { built, ...s } of ex.sms) sms[s.sm] = { ...blankSm(s.sm), ...s, used: true, init: s.init.slice(), pins: { ...s.pins } };
  const pads = [...Array(16)].map((_, g) => ({ gpio: g, mode: "high", source: 0, half: 100, phase: 0 }));
  for (const p of ex.pads) pads[p.gpio] = { ...pads[p.gpio], ...p };
  return {
    example: ex.id, sms, pads, rows: ex.rows, run: ex.run,
    tx: ex.tx.map((t) => ({ sm: t.sm, text: wordsText(t.words) })),
    device: copy(ex.device), device_auto: !!ex.device_auto,
    decoders: copy(ex.decoders) ?? [], checks: copy(ex.checks) ?? [],
  };
}

/** A decoder or device setup of `type` with the defaults of its catalog entry. */
export function setupOf(catalog, type, given = {}) {
  const p = { type };
  for (const q of catalog.find((e) => e.type === type).params) p[q.key] = given[q.key] ?? q.value ?? 8;
  return p;
}

/** The words the host sends to state machine `sm` before the start, as text. */
export const txText = (state, sm) => state.tx.find((t) => t.sm === sm)?.text ?? "";

export function setTxText(state, sm, text) {
  const t = state.tx.find((t) => t.sm === sm);
  if (t) t.text = text;
  else state.tx.push({ sm, text });
}

const FIELD = { word: "", top: " top bytes", low: " low bytes" };

/** What a check looks at, in words: `UART frames`, `RX FIFO 1 top bytes`, `GPIO 8 out waveform`. */
export function checkTitle(check, state, decoders) {
  if (check.kind === "rx") return `RX FIFO ${check.sm}${FIELD[check.field ?? "word"]}`;
  if (check.kind === "wave") return `${signal(check.row)?.label ?? "?"} waveform`;
  if (check.kind === "timing") return `${signal(check.row)?.label ?? "pins"} timing`;
  if (check.kind === "memory") return "device memory";
  if (check.kind === "contract") return `SM${check.sm} timing contract`;
  const type = state.decoders[check.decoder]?.type;
  return `${decoders.find((d) => d.type === type)?.name ?? "removed decoder"} frames`;
}

/**
 * The checks that can be added now: the frames of each decoder, the RX
 * FIFO and the timing contract of each state machine in use, the memory of a board device that
 * answers, and timing rules and a reference waveform for each pin among
 * the rows shown.
 */
export function checkChoices(state, decoders, devices = []) {
  const out = state.decoders.map((_, k) => ({ kind: "frames", decoder: k, expect: "" }));
  if (devices.find((d) => d.type === state.device?.type)?.answers) out.push({ kind: "memory", expect: "" });
  for (const s of state.sms.filter((s) => s.used)) {
    for (const field of ["word", "top", "low"]) out.push({ kind: "rx", sm: s.sm, field, expect: "" });
  }
  for (const s of state.sms.filter((s) => s.used)) out.push({ kind: "contract", sm: s.sm, expect: "" });
  const rows = state.shown ?? state.rows;
  for (const row of rows) if (row < 300) out.push({ kind: "timing", row, expect: "" });
  for (const row of rows) if (row < 200) out.push({ kind: "wave", row, expect: "" });
  return out.map((check) => ({ check, title: checkTitle(check, state, decoders) }));
}

/** A reference waveform, `level cycles, ..`, as [[level, cycles]]. */
export function waveRuns(text) {
  const n = (text.match(/\d+/g) ?? []).map(Number);
  const runs = [];
  for (let i = 0; i + 1 < n.length; i += 2) runs.push([n[i] & 1, n[i + 1]]);
  return runs;
}

/** Removes decoder `k`, with the checks on its frames. */
export function removeDecoder(state, k) {
  state.decoders.splice(k, 1);
  state.checks = state.checks.filter((c) => c.kind !== "frames" || c.decoder !== k);
  for (const c of state.checks) if (c.kind === "frames" && c.decoder > k) c.decoder--;
}

/** What a built program depends on: a loaded program is stale when this changes. */
export const sourceKey = (s) => JSON.stringify([s.used, s.lang, s.program, s.call, s.clkdiv, s.pins]);

/**
 * The program the macro built for an example's Rust state machine, while
 * `s` is still that example's code, call, divider and pins; else null.
 * Without a build server, unchanged Rust examples still load.
 */
export function prebuilt(s, ex) {
  const orig = ex?.sms.find((o) => o.sm === s.sm);
  if (!orig?.built || s.lang !== "rust") return null;
  const same = (k) => JSON.stringify(s[k]) === JSON.stringify(orig[k]);
  return ["program", "call", "clkdiv", "pins"].every(same) ? orig.built : null;
}

/** The `#[program]` functions of a Rust source: [{name, params: [{name, type}]}], for the call's suggestions. */
export function rustPrograms(source) {
  const out = [];
  const head = /#\[(?:ferisc::)?program\b/g;
  const fn = /^\s*(?:\/\/[^\n]*\s*|#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?fn\s+([A-Za-z_]\w*)\s*\(([^)]*)\)/;
  for (const h of source.matchAll(head)) {
    // The attribute ends at its matching bracket: it can hold some, as in `timing(steps = [8, 9])`.
    let depth = 0;
    let at = h.index + 1;
    for (; at < source.length; at++) {
      if (source[at] === "[") depth++;
      else if (source[at] === "]" && --depth === 0) break;
    }
    const m = source.slice(at + 1).match(fn);
    if (!m) continue;
    const params = m[2].split(",").map((p) => p.trim()).filter(Boolean).map((p) => {
      const colon = p.indexOf(":");
      return { name: p.slice(0, colon).trim(), type: p.slice(colon + 1).trim() };
    });
    out.push({ name: m[1], params });
  }
  return out;
}

/**
 * What the core's `run` takes: the state machines in use with their built
 * program when there is one (`built(s)`: from the build server; else what
 * the macro built for an unchanged example), and the test bench.
 */
export function runConfig(state, ex, { built = () => null, trace = 1 << 20, breakpoint = null } = {}) {
  const sms = state.sms.filter((s) => s.used).map((s) => {
    const program = built(s) ?? prebuilt(s, ex);
    return program ? { ...s, built: program } : s;
  });
  return {
    sms, trace, breakpoint,
    pads: state.pads,
    tx: state.tx.filter((t) => state.sms[t.sm]?.used && t.text.trim()),
    run: Math.max(1, state.run | 0),
    device: state.device, device_auto: state.device_auto && !!state.device,
    decoders: state.decoders, checks: state.checks,
  };
}

/** Short name of a state machine's program, for tabs and cards. */
export function smName(s) {
  if (!s.used) return "idle";
  if (s.title) return s.title;
  return s.lang === "rust" ? (s.call ?? "").split("(")[0] || "rust" : "assembly";
}

/** Longer name, with the call's arguments: `tx(8)`. */
export function smLabel(s) {
  if (!s.used) return "idle";
  return s.title || (s.lang === "rust" ? s.call || "rust" : "assembly");
}

/** Switches a state machine to `lang`; `listing` is the assembly of its built program, when current. */
export function switchLang(s, lang, listing = null) {
  if (s.lang === lang) return s;
  if (lang === "asm") {
    s.program = listing ? `; built from ${s.call}\n${listing}` : ASM_TEMPLATE;
  } else {
    s.program = RUST_TEMPLATE;
    s.call = "square(8)";
  }
  s.lang = lang;
  s.title = "";
  return s;
}

/** The edited examples, in a Storage under one key; bad or missing data reads as empty. */
export class Store {
  constructor(storage, key = "ferisc-sim-v3") {
    this.storage = storage;
    this.key = key;
  }

  all() {
    try {
      return JSON.parse(this.storage?.getItem(this.key) ?? "{}") ?? {};
    } catch {
      return {};
    }
  }

  get(id) {
    return this.all()[id] ?? null;
  }

  last() {
    return this.all().last ?? null;
  }

  put(state) {
    const all = this.all();
    all[state.example] = state;
    all.last = state.example;
    try {
      this.storage?.setItem(this.key, JSON.stringify(all));
    } catch { /* full or disabled: the page still works */ }
  }
}

/** Sets `value` at a dotted `path` of `state` (`device.bit`, `tx.0.text`). */
export function setPath(state, path, value) {
  const keys = path.split(".");
  let at = state;
  for (const k of keys.slice(0, -1)) at = at[k] ??= {};
  at[keys[keys.length - 1]] = value;
}
