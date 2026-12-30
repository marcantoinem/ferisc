// A guided tour: a few steps, each pointing at a part of the page with
// what it is for. From Start here, the help dialog, or #tour in the address.
import { esc } from "../lib/format.js";

const KEY = "ferisc-tour-done";

const STEPS = [
  { at: "#example", title: "An example", text: "Each example is a protocol running on the real chip: the RTL of ferisc, compiled to WebAssembly, cycle for cycle at 60 MHz. Pick one; your edits are kept per example." },
  { at: ".code-area", title: "The program", text: "Each state machine runs a program, in Rust (built by cargo on the server) or in assembly. Type: with Live on, it builds and the test runs again half a second later." },
  { at: "#verdict", title: "The verdict", text: "What the last run gave: each check green or red, with what it got. A click on one opens where to look." },
  { at: ".wave-box", title: "The waveforms", text: "The pins from the start of the programs. Wheel: zoom, drag: pan, click: measure from an edge. Decoders read the protocol; VCD saves it for PulseView." },
  { at: "#checks", tab: "test", title: "What to expect", text: "Frames a decoder reads, RX FIFO words, timing rules from a datasheet, the timing contract of a program, a reference waveform. Leave one empty, run, and Accept what it got." },
  { at: "#experiments", tab: "test", title: "Try", text: "One-click experiments: a sender too fast, a bit flipped on the wire, a program one step late. The note says what to look at; Reset in the example list undoes them." },
  { at: "#share", title: "Share", text: "Copies a link that opens the page as it is now. The ? button has the rest, and this tour again." },
];

export function tour(app) {
  let el = null;
  let i = 0;

  function close() {
    el?.remove();
    el = null;
    try { localStorage.setItem(KEY, "1"); } catch { /* private mode */ }
    removeEventListener("resize", draw);
  }

  function draw() {
    if (!el) return;
    const step = STEPS[i];
    if (step.tab) app.tab(step.tab);
    let target = document.querySelector(step.at);
    if (!target || !target.getClientRects().length) target = document.querySelector("#verdict");
    target.scrollIntoView({ block: "nearest" });
    const r = target.getBoundingClientRect();
    const box = el.querySelector(".tour-box");
    Object.assign(box.style, { left: `${r.left - 4}px`, top: `${r.top - 4}px`, width: `${r.width + 8}px`, height: `${r.height + 8}px` });
    const tip = el.querySelector(".tour-tip");
    tip.innerHTML = `<b>${esc(step.title)}</b><small>${i + 1} / ${STEPS.length}</small><p>${esc(step.text)}</p>` +
      `<div><button class="ghost small" data-t="skip">Skip</button>` +
      (i ? `<button class="small" data-t="back">Back</button>` : "") +
      `<button class="primary small" data-t="next">${i + 1 < STEPS.length ? "Next" : "Done"}</button></div>`;
    // Below the target when there is room, else above; kept on screen.
    const w = Math.min(360, innerWidth - 24);
    const below = r.bottom + 12 + 190 < innerHeight;
    tip.style.width = `${w}px`;
    tip.style.left = `${Math.max(12, Math.min(r.left, innerWidth - w - 12))}px`;
    tip.style.top = below ? `${r.bottom + 12}px` : "";
    tip.style.bottom = below ? "" : `${Math.max(12, innerHeight - r.top + 12)}px`;
  }

  function start() {
    close();
    i = 0;
    el = document.createElement("div");
    el.className = "tour";
    el.innerHTML = `<div class="tour-box"></div><div class="tour-tip" role="dialog" aria-label="tour"></div>`;
    el.addEventListener("click", (e) => {
      const t = e.target.dataset.t;
      if (t === "skip" || (t === "next" && i + 1 >= STEPS.length)) return close();
      if (t === "next") i++;
      if (t === "back") i--;
      draw();
    });
    document.body.append(el);
    addEventListener("resize", draw);
    draw();
  }

  addEventListener("keydown", (e) => {
    if (el && e.key === "Escape") close();
  });

  return {
    start,
    /** When the address asks for it. */
    maybe() {
      if (location.hash === "#tour") start();
    },
    get open() { return !!el; },
    steps: STEPS.length,
  };
}
