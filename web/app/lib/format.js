// Text helpers of the page. No DOM: tested in Node
// (web/test/unit/format.test.mjs).

export const MHZ = 60;

export const esc = (s) =>
  String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

export const hex = (v, digits = 8) => "0x" + (v >>> 0).toString(16).padStart(digits, "0");

/** A time in µs below 1 ms, else in ms. */
export function formatTime(cycles) {
  const us = cycles / MHZ;
  return Math.abs(us) < 1000 ? `${us.toFixed(2)} µs` : `${(us / 1000).toFixed(3)} ms`;
}

/** What one step of a state machine lasts with this CLKDIV. */
export function stepTime(clkdiv) {
  const n = clkdiv + 1;
  const ns = (n * 1000) / MHZ;
  return `step = ${n} cycle${n > 1 ? "s" : ""} = ${ns < 1000 ? ns.toFixed(1) + " ns" : (ns / 1000).toFixed(2) + " µs"}`;
}
