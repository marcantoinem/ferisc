// The trace as a VCD file, for PulseView (and its sigrok decoders), GTKWave
// or any logic analyser software. No DOM: tested in Node.
import { value } from "./signals.js";

const PS_PER_CYCLE = 1e6 / 60; // 60 MHz

/** A VCD identifier: printable characters from '!'. */
const ident = (i) => (i < 94 ? String.fromCharCode(33 + i) : ident(Math.floor(i / 94) - 1) + String.fromCharCode(33 + (i % 94)));

/** A VCD name: letters, digits and underscores (`GPIO 8 out` → `gpio8_out`). */
const vcdName = (label) => label.toLowerCase().replace(/^gpio (\d+)/, "gpio$1").replace(/[^a-z0-9]+/g, "_").replace(/^_|_$/g, "");

/**
 * Signals `sigs` (from SIGNALS) of trace `t` over cycles [begin, end), with
 * time 0 at `begin`, in picoseconds.
 */
export function vcd(t, sigs, begin, end, comment = "") {
  const ids = sigs.map((_, i) => ident(i));
  const fmt = (s, v) => (s.width === 1 ? `${v}` : `b${v.toString(2)} `);
  const out = [
    `$date ${new Date().toISOString()} $end`,
    `$version ferisc simulator (real RTL, Verilator) $end`,
    ...(comment ? [`$comment ${comment} $end`] : []),
    "$timescale 1ps $end",
    "$scope module ferisc $end",
    ...sigs.map((s, i) => `$var wire ${s.width} ${ids[i]} ${vcdName(s.label)} $end`),
    "$upscope $end",
    "$enddefinitions $end",
  ];
  const last = sigs.map(() => -1);
  for (let c = begin; c < end; c++) {
    let changes = "";
    sigs.forEach((s, i) => {
      const v = value(t, c, s);
      if (v !== last[i]) {
        changes += `${fmt(s, v)}${ids[i]}\n`;
        last[i] = v;
      }
    });
    if (changes) out.push(`#${Math.round((c - begin) * PS_PER_CYCLE)}`, changes.trimEnd());
  }
  out.push(`#${Math.round((end - begin) * PS_PER_CYCLE)}`);
  return out.join("\n") + "\n";
}
