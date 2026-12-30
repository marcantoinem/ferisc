// The waveforms: which rows are shown, the protocol decoders under them,
// and what part of the trace is in view after a test.
import { formatTime } from "../lib/format.js";
import { vcd } from "../lib/vcd.js";
import { setupOf, removeDecoder, waveRuns } from "../lib/state.js";
import { SIGNALS, defaultRows, sortRows, signal, traceRange } from "../lib/signals.js";
import { fields, readField, title } from "./fields.js";
import { WaveView } from "./waves.js";

const $ = (id) => document.getElementById(id);

export function scopeView(app, traceCycles) {
  const { decoders } = app.catalog;
  const entry = (p) => decoders.find((d) => d.type === p.type);
  const waves = new WaveView(app.chip, { canvas: $("wave"), cursor: $("wave-cursor"), follow: $("wave-follow") }, {
    maxSpan: traceCycles,
    decode: (setup, begin, end) => app.core.call("decode", { setup, begin, end }),
    title: (p) => title(entry(p), p),
  });
  let fitted = null; // the view the last fit gave: a new run fits again while the person has not moved it
  let origin = 0; // the cycle the programs of the last run started at

  /** Shows the whole test, with a little of what is around it. */
  function fit() {
    const r = app.result;
    if (!r) return;
    const margin = Math.max(10, Math.round((r.end - r.start) / 40));
    waves.view(r.start - margin, r.end + margin);
    fitted = [waves.start, waves.span];
  }

  function show() {
    app.state.shown ??= defaultRows(app.state);
    waves.setRows(app.state.shown);
    waves.setDecoders(app.state.decoders);
    fitted = null;
    signalList();
    decoderList();
  }

  /** After a run: the same part of the test stays in view, wherever the load ended. */
  function result() {
    if (app.status !== "ran") return;
    const moved = fitted && (waves.start !== fitted[0] || waves.span !== fitted[1]);
    const start = waves.start + app.result.start - origin;
    if (moved) waves.view(start, start + waves.span);
    else fit();
    origin = waves.origin = app.result.start;
    // Reference waveforms behind their rows, and where a check left its own.
    waves.refs = new Map(app.state.checks.filter((c) => c.kind === "wave" && c.expect).map((c) => [c.row, waveRuns(c.expect)]));
    waves.marks = app.result.checks.map((c) => c.at).filter((at) => at != null);
    waves.spans = app.result.checks.flatMap((c) => (c.rules ?? []).filter((r) => r.span).map((r) => r.span));
    waves.rerun();
  }

  // ---------------------------------------------------------------- rows

  function setRows(ids) {
    app.state.shown = sortRows(ids);
    waves.setRows(app.state.shown);
    signalList();
    app.store.put(app.state);
  }

  function signalList() {
    $("signal-list").innerHTML = SIGNALS.map((s) =>
      `<label><input type="checkbox" data-id="${s.id}" ${waves.rows.includes(s.id) ? "checked" : ""}> ${s.label}</label>`).join("");
  }
  $("signal-list").addEventListener("change", (e) => {
    const id = +e.target.dataset.id;
    setRows(e.target.checked ? [...waves.rows, id] : waves.rows.filter((r) => r !== id));
  });
  $("wave-fit").onclick = fit;
  $("wave-zoom-in").onclick = () => waves.zoom(0.5);
  $("wave-zoom-out").onclick = () => waves.zoom(2);

  // ---------------------------------------------------------------- decoders

  function decoderList() {
    const list = app.state.decoders;
    $("decoder-count").textContent = list.length || "";
    $("decoder-list").innerHTML = list.map((p, k) =>
      `<div class="decoder" data-k="${k}"><b>${entry(p).name}</b>${fields(entry(p), p)}<span class="grow"></span>` +
      `<button class="small ghost" data-act="frames" title="Print the frames of the view in the host console">frames</button>` +
      `<button class="small ghost" data-act="remove" title="Remove this decoder and its checks">✕</button></div>`).join("") +
      `<div class="decoder-add">Add <select id="decoder-type"><option value="">a decoder…</option>` +
      decoders.map((d) => `<option value="${d.type}">${d.name}</option>`).join("") + `</select>` +
      `<span class="muted">rows: GPIO n = what the chip drives, "in" = what it reads</span></div>`;
  }

  /** The decoders changed: the rows under the waveforms, the checks on their frames. */
  function decodersChanged() {
    waves.setDecoders(app.state.decoders);
    app.views.test.show();
    app.edited();
  }

  $("decoder-list").addEventListener("change", (e) => {
    if (e.target.id === "decoder-type") {
      if (!e.target.value) return;
      app.state.decoders.push(setupOf(decoders, e.target.value));
    } else {
      const p = app.state.decoders[+e.target.closest(".decoder").dataset.k];
      if (!readField(entry(p), p, e.target)) return;
    }
    decoderList();
    decodersChanged();
  });

  $("decoder-list").addEventListener("click", (e) => {
    const act = e.target.dataset.act;
    if (!act) return;
    const k = +e.target.closest(".decoder").dataset.k;
    if (act === "remove") {
      removeDecoder(app.state, k);
      decoderList();
      return decodersChanged();
    }
    const frames = (waves.decoded[k] ?? []).filter((f) => f.end >= waves.start && f.start <= waves.start + waves.span);
    app.log([{ text: `${waves.title(app.state.decoders[k])}: ${frames.length} frame${frames.length === 1 ? "" : "s"} in the view`, cls: "note" },
      ...frames.slice(0, 200).map((f) => ({ text: `${formatTime(f.start - origin).padStart(12)}  ${f.text}`, cls: f.kind === "err" || f.kind === "nack" ? "bad" : "" }))]);
    app.tab("host");
  });

  // A click outside closes the two lists.
  document.addEventListener("click", (e) => {
    for (const d of document.querySelectorAll("details.pop[open]")) if (!e.composedPath().includes(d)) d.open = false;
  });

  // The PC under the cursor, outlined in the Chip tab's listing.
  waves.onCursor = (c) => app.views?.chip.cursor(c);

  // The rows shown as a VCD file, from where the programs start.
  document.getElementById("wave-vcd").addEventListener("click", () => {
    const t = app.chip.trace();
    const [first, end] = traceRange(t);
    const begin = Math.max(first, origin);
    const sigs = waves.rows.map(signal).filter(Boolean);
    const text = vcd(t, sigs, begin, end, `${app.state.example}: programs start at time 0, 60 MHz clock`);
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([text], { type: "text/plain" }));
    a.download = `ferisc-${app.state.example}.vcd`;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  });

  return {
    show, result, fit,
    refresh: () => waves.draw(),
    /** Follows the clock, or not. */
    follow: (on) => waves.setFollow(on),
    /** Shows the last `cycles` cycles at least, following the clock. */
    last(cycles) {
      waves.span = Math.max(waves.span, Math.min(cycles, 1_000_000));
      waves.setFollow(true);
    },
    /** Brings cycle `c` into view, a little after the left edge. */
    at(c) {
      const span = Math.min(waves.span, 3000);
      waves.view(Math.max(0, c - Math.round(span / 5)), c - Math.round(span / 5) + span);
      waves.draw();
    },
    /** Adds a row, as when a state machine starts being used. */
    addRow: (id) => setRows([...waves.rows, id]),
    waves,
  };
}
