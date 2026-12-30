// The die: the floorplan of the final layout (docs/images/floorplan.png,
// made from the routed design), its blocks lit by what the simulation
// does at the waveforms' cursor, or now: a state machine that takes
// instructions glows in its colour with its program memory, a stalled one
// is outlined, one that is off stays dark; the host port lights while SCK
// runs. Block outlines are those of the picture, in its pixels.
import { activity } from "../lib/signals.js";

const W = 1724, H = 711;
/** [x0, y0, x1, y1] rectangles of each block, from the floorplan picture. */
const BLOCKS = {
  sm: [
    [[150, 0, 360, 320]],
    [[210, 320, 360, 585], [90, 585, 465, 708], [715, 575, 720, 708]],
    [[1320, 380, 1590, 708], [960, 575, 1320, 708], [1320, 320, 1410, 380]],
    [[1290, 0, 1590, 260], [1320, 260, 1410, 320]],
  ],
  sram: [[5, 590, 245, 705], [465, 575, 715, 705], [940, 575, 1190, 705], [1410, 575, 1660, 705]],
  tx: [[0, 0, 150, 320], [0, 320, 210, 590], [1590, 380, 1724, 708], [1590, 0, 1724, 260]],
  rx: [[360, 0, 720, 50], [720, 560, 960, 708], [1410, 260, 1724, 380], [960, 0, 1290, 50]],
  host: [720, 0, 960, 230],
  link: [360, 50, 1320, 560],
};
/** Where each state machine's status is written. */
const TAG = [[160, 300], [100, 545], [1000, 545], [1000, 240]];

const rect = ([x0, y0, x1, y1], cls) => `<rect class="${cls}" x="${x0}" y="${y0}" width="${x1 - x0}" height="${y1 - y0}"/>`;

export function dieView(el, app) {
  el.innerHTML = `<svg viewBox="0 0 ${W} ${H}" role="img" aria-label="the die, its blocks lit by the simulation">
    <image href="floorplan.png" width="${W}" height="875" preserveAspectRatio="xMinYMin slice"/>
    <rect class="veil" width="${W}" height="${H}"/>
    <g class="b link">${rect(BLOCKS.link, "core")}</g>
    ${BLOCKS.sm.map((rs, n) => `<g class="b sm" data-sm="${n}" style="--c:var(--sm${n})">` +
      rs.map((r) => rect(r, "core")).join("") + rect(BLOCKS.sram[n], "sram") +
      rect(BLOCKS.tx[n], "fifo") + rect(BLOCKS.rx[n], "fifo") + `</g>`).join("")}
    <g class="b host">${rect(BLOCKS.host, "core")}</g>
    ${TAG.map(([x, y], n) => `<text class="tag" data-tag="${n}" x="${x}" y="${y}"></text>`).join("")}
  </svg>`;
  const groups = [...el.querySelectorAll("g.sm")];
  const tags = [...el.querySelectorAll("text.tag")];
  const host = el.querySelector("g.host");
  el.addEventListener("click", (e) => {
    const g = e.target.closest("[data-sm]");
    if (g) app.select(+g.dataset.sm);
  });

  return {
    /** Lights the blocks for cycle `c` of the trace. */
    show(t, c) {
      const a = activity(t, c);
      el.classList.toggle("empty", !a);
      if (!a) return;
      a.sms.forEach((s, n) => {
        const state = !s.on ? "off" : s.stalled ? "stalled" : s.moving ? "running" : "idle";
        groups[n].dataset.state = state;
        groups[n].classList.toggle("sel", n === app.selected);
        tags[n].textContent = s.on ? `SM${n} ${state} @${s.pc}` : `SM${n} off`;
      });
      host.dataset.state = a.host ? "running" : "off";
    },
  };
}
