// "Start here": what ferisc is in a few lines, demos that open in one
// click, and the numbers of the project, each linked to where it is shown.
// Opens on a first visit (not in an automated browser), from the header's
// Start here button, and with #start in the address.
import { esc } from "../lib/format.js";

const KEY = "ferisc-welcome-seen";
/** Where the evidence is: the repository's documentation. */
export const REPO = "https://github.com/celidur/ferisc/blob/master/";

const DEMOS = [
  { hash: "#example=four", sms: [0, 1, 2, 3], title: "Four protocols at once",
    text: "UART, WS2812 LEDs, SPI and an I2C EEPROM on one chip, each state machine with its own program and clock. Six checks, one per protocol." },
  { hash: "#example=ethernet", sms: [0, 1], title: "10BASE-T Ethernet",
    text: "A frame sent in Manchester at 10 Mbit/s on one state machine, received on another with its CRC-32. 6 clocks a bit." },
  { hash: "#example=ws2812&try=0", sms: [0], title: "One step late: refused",
    text: "The program made one step late. The timing contract refuses it before it runs and points at the path; the datasheet's rules show which pulses left their limits." },
  { hash: "#example=ethernet-rx", sms: [0], title: "A protocol of your own",
    text: "No decoder needed: give the bits on the wire in a line code, check the words the receiver gives. Then flip one bit and watch." },
];

const FACTS = [
  { n: "108", what: "programs, 126 protocols", doc: "docs/programs.md" },
  { n: "106/108", what: "read by outside decoders (sigrok, Wireshark)", doc: "docs/verification.md" },
  { n: "16", what: "formal proofs, the whole instruction set included", doc: "docs/verification.md" },
  { n: "16/16", what: "protocols drawn after the freeze, read by sigrok", doc: "docs/verification.md" },
  { n: "=", what: "final netlist formally equivalent to the RTL", doc: "docs/verification.md" },
  { n: "60 MHz", what: "signoff and Tiny Tapeout precheck clean", doc: "docs/physical-design.md" },
];

export function welcome(app) {
  const dialog = document.getElementById("welcome");
  dialog.innerHTML = `<article>
    <header><div>
      <h1>ferisc, running from its own RTL</h1>
      <p class="lead">A Tiny Tapeout chip that speaks protocols: four small state machines, programmed in Rust or
      assembly, drive 16 pins with cycle-exact timing, so UART, I2C, CAN, USB or Ethernet are software.
      This page runs the chip's Verilog, compiled to WebAssembly, cycle for cycle at 60 MHz.</p>
    </div><form method="dialog"><button class="ghost" value="close" aria-label="close">✕</button></form></header>
    <figure class="die-shot"><img src="floorplan.png" alt="floorplan of the final layout: the four state machines, their FIFOs, the program SRAMs and the host port">
      <figcaption>The floorplan of the final layout (IHP 130 nm, 1,724 × 711 µm). The Chip tab lights its blocks as the simulation runs.</figcaption></figure>
    <h2>Open a demo</h2>
    <div class="demos">${DEMOS.map((d) => `<a class="demo" href="${d.hash}">
      <span class="dots">${d.sms.map((n) => `<i style="--c:var(--sm${n})"></i>`).join("")}</span>
      <b>${esc(d.title)}</b><span>${esc(d.text)}</span></a>`).join("")}</div>
    <h2>The evidence</h2>
    <div class="facts">${FACTS.map((f) => `<a href="${REPO}${f.doc}" target="_blank" rel="noopener"><b>${esc(f.n)}</b><span>${esc(f.what)}</span></a>`).join("")}</div>
    <footer><button value="tour" class="ghost" data-w="tour">Take the tour of the page</button>
      <button class="primary" data-w="close">Explore</button></footer>
  </article>`;
  dialog.addEventListener("click", (e) => {
    if (e.target === dialog) return dialog.close(); // the backdrop
    const a = e.target.closest("a.demo");
    if (a) {
      e.preventDefault();
      dialog.close();
      if (location.hash === a.getAttribute("href")) dispatchEvent(new HashChangeEvent("hashchange"));
      else location.hash = a.getAttribute("href");
      return;
    }
    const w = e.target.closest("[data-w]")?.dataset.w;
    if (w) {
      dialog.close();
      if (w === "tour") app.tour.start();
    }
  });
  dialog.addEventListener("close", () => {
    try { localStorage.setItem(KEY, "1"); } catch { /* private mode */ }
  });

  let seen = true;
  try { seen = !!localStorage.getItem(KEY); } catch { /* private mode */ }
  return {
    open: () => dialog.showModal(),
    /** On a first visit with no link (not in an automated browser), or when the address asks. */
    maybe(linked) {
      if (location.hash === "#start" || (!seen && !linked && !navigator.webdriver)) dialog.showModal();
    },
    demos: DEMOS,
  };
}
