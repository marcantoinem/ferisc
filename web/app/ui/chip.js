// The chip now: the level of each pin, the four state machines (PC,
// instruction, registers, FIFOs), the IRQ flags, and the program memory of
// the selected one, where a click sets a breakpoint.
import { esc, hex } from "../lib/format.js";
import { sourceKey, smLabel } from "../lib/state.js";
import { pinsNow } from "../lib/signals.js";
import { TRACE_WORDS } from "../ferisc.js";
import { dieView } from "./die.js";

const $ = (id) => document.getElementById(id);

export function chipView(app) {
  const { chip } = app;
  const texts = new Map(); // instruction word and side-set bits → text
  const die = dieView($("die"), app);

  function disasm(word, side) {
    const key = word * 8 + side;
    if (!texts.has(key)) texts.set(key, app.core.call("disassemble", { word, side }));
    return texts.get(key);
  }

  function pins() {
    const now = pinsNow(chip.trace());
    if (!now) return;
    const led = (on, float = false) => `<div class="led ${on ? "on" : ""} ${float ? "float" : ""}"></div>`;
    $("pinstrip").innerHTML = now.pins.map((p) => p.input
      ? `<div class="pin in" title="input GPIO ${p.gpio} (${p.name}), from the board"><b>in ${p.gpio}</b>${led(p.level)}<small>${p.name}</small></div>`
      : `<div class="pin" title="GPIO ${p.gpio} (${p.name})${p.driven ? "" : ": not driven, the board sets it"}"><b>${p.gpio}</b>${led(p.level, !p.driven)}<small>${p.name}</small></div>`)
      .concat(now.host.map((h) => `<div class="pin in" title="host SPI ${h.name}"><b>${h.name}</b>${led(h.level)}<small>spi</small></div>`))
      .join("");
  }

  function cards(p) {
    const f = p.fstat;
    const word = (v) => (v >>> 0).toString(16).padStart(8, "0");
    const fifo = (name, full, empty) =>
      `<span class="${full ? "full" : empty ? "" : "data"}">${name} ${full ? "full" : empty ? "empty" : "data"}</span>`;
    $("sm-cards").innerHTML = p.sms.map((s, n) => {
      const on = (p.enable >> n) & 1;
      const program = app.programs[n];
      const [status, cls] = !on ? ["off", ""] : s.stall ? ["stalled", "stall"] : s.delay ? [`delay ${s.delay}`, "run"] : ["running", "run"];
      return `<div class="card ${n === app.selected ? "sel" : ""} ${on ? "" : "off"}" style="--c:var(--sm${n})" data-sm="${n}">` +
        `<header>SM${n} <span>${esc(smLabel(app.state.sms[n]))}</span><em class="status ${cls}">${status}</em></header>` +
        `<div class="instr"><b>${s.pc}</b><span title="${hex(s.instr, 4)}">${esc(program ? disasm(s.instr, program.side_count) : "")}</span></div>` +
        `<dl class="regs"><dt>X</dt><dd>${word(s.x)}</dd><dt>Y</dt><dd>${word(s.y)}</dd>` +
        `<dt>ISR</dt><dd>${word(s.isr)} <small>${s.isrCount} in</small></dd>` +
        `<dt>OSR</dt><dd>${word(s.osr)} <small>${s.osrCount} out</small></dd></dl>` +
        `<div class="fifo">${fifo("TX", (f >> (16 + n)) & 1, (f >> (24 + n)) & 1)}${fifo("RX", (f >> n) & 1, (f >> (8 + n)) & 1)}</div></div>`;
    }).join("");
    $("irqs").innerHTML = "IRQ " + [...Array(8)].map((_, i) => `<b class="${(p.irq >> i) & 1 ? "on" : ""}">${i}</b>`).join("");
  }

  function listing(pc) {
    const el = $("listing");
    const n = app.selected;
    const program = app.programs[n];
    const s = app.state.sms[n];
    el.style.setProperty("--c", `var(--sm${n})`);
    $("mem-sub").textContent = "";
    if (!s.used || !program) {
      el.innerHTML = `<div class="meta">${s.used ? "not built yet" : `SM${n} runs nothing`}</div>`;
      return;
    }
    const stale = app.loaded[n] !== sourceKey(s);
    $("mem-sub").textContent = `SM${n} · ${program.words.length} words at ${program.origin} · ` +
      (stale ? "the last version that ran, not what the editor shows" : "click a line to stop there");
    // Where the timing contract of this state machine breaks, from the last run.
    const failed = app.result?.checks?.find((c, i) => c.path && app.state.checks[i]?.sm === n);
    const path = new Set(failed?.path ?? []);
    if (failed) $("mem-sub").textContent += ` · red: ${failed.note}`;
    const labels = new Map();
    for (const l of program.labels) labels.set(l.address, [...(labels.get(l.address) ?? []), l.name]);
    const html = [];
    program.words.forEach((word, i) => {
      const address = program.origin + i;
      if (address === program.wrap_bottom) html.push(`<div class="meta">.wrap_target</div>`);
      for (const name of labels.get(address) ?? []) html.push(`<div class="label">${esc(name)}:</div>`);
      let text = disasm(word, program.side_count);
      if (word >>> 13 === 0) {
        const name = labels.get((address & ~31) | (word & 31))?.[0];
        if (name) text += `   ; ${name}`;
      }
      const cls = [address === pc ? "pc" : "", app.breakpoint?.[0] === n && app.breakpoint[1] === address ? "bp" : "",
        path.has(address) ? "path" : "", address === cursorPc ? "cursor" : ""].join(" ");
      html.push(`<div class="${cls}" data-a="${address}"><span class="addr">${String(address).padStart(3)} ${hex(word, 4).slice(2)}</span>  ${esc(text)}</div>`);
      if (address === program.wrap_top) html.push(`<div class="meta">.wrap</div>`);
    });
    el.innerHTML = html.join("");
    const at = el.querySelector(".pc");
    if (at && (at.offsetTop < el.scrollTop || at.offsetTop > el.scrollTop + el.clientHeight - 20)) {
      el.scrollTop = at.offsetTop - el.clientHeight / 2;
    }
  }

  $("sm-cards").addEventListener("click", (e) => {
    const c = e.target.closest("[data-sm]");
    if (c && +c.dataset.sm !== app.selected) app.select(+c.dataset.sm);
  });

  $("listing").addEventListener("click", (e) => {
    const line = e.target.closest("[data-a]");
    if (!line) return;
    const at = [app.selected, +line.dataset.a];
    app.breakpoint = app.breakpoint?.join() === at.join() ? null : at;
    app.log([{ text: app.breakpoint ? `breakpoint on SM${at[0]} at ${at[1]}: the test and Run on stop there` : "breakpoint removed", cls: "note" }]);
    app.refresh();
  });

  let cursorPc = null; // the PC of the selected state machine at the waveforms' cursor
  let cursorAt = null; // the waveforms' cursor, as a cycle of the trace

  function lightDie() {
    const t = chip.trace();
    const c = cursorAt ?? t.written - 1;
    die.show(t, c);
    $("die-sub").textContent = cursorAt == null ? "the final layout, lit by what each block does now · hover the waveforms to go back in time"
      : `the final layout at the cursor, cycle ${(c - (app.result?.start ?? 0)).toLocaleString("en")}`;
  }

  function refresh() {
    if ($("pinstrip").closest("[hidden]")) return; // another tab is shown
    const p = chip.probes();
    lightDie();
    pins();
    cards(p);
    listing(p.sms[app.selected].pc);
  }

  return {
    refresh,
    /** The waveforms' cursor is on cycle `c` (null: off): its PC is outlined in the listing. */
    cursor(c) {
      const t = chip.trace();
      const [first, end] = [Math.max(0, t.written - t.capacity), t.written];
      const pc = c != null && c >= first && c < end ? (t.words[(c % t.capacity) * TRACE_WORDS + 1] >>> (8 * app.selected)) & 0xff : null;
      cursorAt = c;
      if (!$("die").closest("[hidden]")) lightDie();
      if (pc === cursorPc) return;
      cursorPc = pc;
      refresh();
    },
  };
}
