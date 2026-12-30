// The waveform view: a canvas that draws the trace rows and, under them,
// the frames of the protocol decoders, with zoom, pan and a cursor. What a
// row holds and how to read it is lib/signals.js; decoding is the core's.
import { MHZ, formatTime } from "../lib/format.js";
import { signal, sortRows, value, driven, traceRange, tickStep, runs } from "../lib/signals.js";

const LABEL_W = 118;
const ROW_MIN = 24; // a row's height, grown up to ROW_MAX to fill its box
const ROW_MAX = 36;
const AXIS_H = 20;
const DECODE_MAX = 1_000_000; // widest view that is decoded, in cycles

// Canvas wants plain colours; the CSS variables use light-dark(), resolved
// through a hidden element.
const probe = document.createElement("i");
probe.style.display = "none";
document.body.append(probe);
function cssColor(name) {
  probe.style.color = `var(${name})`;
  return getComputedStyle(probe).color;
}

export class WaveView {
  /**
   * `els`: {canvas, cursor (text), follow (checkbox)}; `chip` gives the
   * trace; `decode(setup, begin, end)` the frames of a decoder setup and
   * `title(setup)` its label.
   */
  constructor(chip, els, { maxSpan, decode, title }) {
    this.chip = chip;
    this.els = els;
    this.maxSpan = maxSpan;
    this.decode = decode;
    this.title = title;
    this.rows = [];
    this.rowH = ROW_MIN;
    this.decoders = []; // decoder setups, drawn under the rows
    this.decoded = []; // their frames in the last view
    this.cache = new Map();
    this.refs = new Map(); // row id → [[level, cycles]]: a reference waveform from `origin`, drawn behind the row
    this.marks = []; // cycles to point at: where a check found a difference
    this.spans = []; // [from, to] cycles a timing rule found out of its limits
    this.anchor = null; // the cycle times are measured from, set by a click
    this.origin = 0; // the cycle times are counted from: where the test's programs start
    this.start = 0;
    this.span = 2000;
    this.follow = true;
    this.cursor = null;
    this.onCursor = () => {}; // told the cycle under the mouse, or null
    this.listen();
  }

  setRows(ids) {
    this.rows = sortRows(ids);
    this.resize();
  }

  setDecoders(list) {
    this.decoders = list;
    this.cache.clear();
    this.resize();
  }

  /** The canvas is as tall as its rows; its box scrolls. */
  resize() {
    const n = Math.max(1, this.rows.length + this.decoders.length);
    const room = this.els.canvas.parentElement?.clientHeight ?? 0;
    this.rowH = Math.max(ROW_MIN, Math.min(ROW_MAX, Math.floor((room - AXIS_H - 6) / n)));
    this.els.canvas.style.height = `${AXIS_H + n * this.rowH + 6}px`;
    this.draw();
  }

  /** Frames of each decoder over [begin, end), cached until the trace or the range moves. */
  decodeAll(t, begin, end) {
    return this.decoders.map((p) => {
      const key = JSON.stringify(p);
      const hit = this.cache.get(key);
      if (hit && hit.begin === begin && hit.end === end && hit.written === t.written) return hit.frames;
      const frames = this.decode(p, begin, end);
      this.cache.set(key, { begin, end, written: t.written, frames });
      return frames;
    });
  }

  setFollow(on) {
    this.follow = on;
    this.els.follow.checked = on;
  }

  /** Shows cycles [begin, end). */
  view(begin, end) {
    const [first] = traceRange(this.chip.trace());
    this.start = Math.max(first, begin);
    this.span = Math.max(20, Math.min(this.maxSpan, end - this.start));
    this.setFollow(false);
    this.draw();
  }

  /** The trace changed under the same cycle numbers: decoders run again. */
  rerun() {
    this.cache.clear();
    this.draw();
  }

  zoom(factor, around = null) {
    const c = around ?? this.start + this.span / 2;
    const span = Math.max(8, Math.min(this.maxSpan, this.span * factor));
    this.start = c - (c - this.start) * (span / this.span);
    this.span = span;
    this.draw();
  }

  cycleAt(e) {
    const r = this.els.canvas.getBoundingClientRect();
    return Math.floor(this.start + (e.clientX - r.left - LABEL_W) * (this.span / (r.width - LABEL_W)));
  }

  /** The cycle under the pointer, moved to an edge of the row it is on when one is a few pixels away. */
  snapAt(e) {
    const r = this.els.canvas.getBoundingClientRect();
    const c = this.cycleAt(e);
    const sig = signal(this.rows[Math.floor((e.clientY - r.top - AXIS_H) / this.rowH)]);
    const t = this.chip.trace();
    const [first, last] = traceRange(t);
    const reach = Math.min(4000, Math.ceil((6 * this.span) / (r.width - LABEL_W)));
    if (!sig || sig.width !== 1 || c <= first || c >= last) return c;
    const edge = (at) => at > first && at < last && value(t, at, sig) !== value(t, at - 1, sig);
    for (let d = 0; d <= reach; d++) {
      if (edge(c - d)) return c - d;
      if (edge(c + d)) return c + d;
    }
    return c;
  }

  listen() {
    const { canvas } = this.els;
    canvas.addEventListener("wheel", (e) => {
      e.preventDefault();
      if (e.shiftKey || Math.abs(e.deltaX) > Math.abs(e.deltaY)) {
        this.setFollow(false);
        this.start += ((e.deltaX || e.deltaY) * this.span) / 800;
        this.draw();
      } else {
        if (e.deltaY < 0) this.setFollow(false);
        this.zoom(e.deltaY > 0 ? 1.25 : 0.8, this.cycleAt(e));
      }
    }, { passive: false });
    let drag = null;
    canvas.addEventListener("mousedown", (e) => { drag = { x: e.clientX, start: this.start, moved: false }; });
    window.addEventListener("mouseup", () => { drag = null; canvas.style.cursor = ""; });
    canvas.addEventListener("mousemove", (e) => {
      if (drag && Math.abs(e.clientX - drag.x) > 2) {
        drag.moved = true;
        this.setFollow(false);
        canvas.style.cursor = "grabbing";
        const r = canvas.getBoundingClientRect();
        this.start = drag.start - ((e.clientX - drag.x) * this.span) / (r.width - LABEL_W);
      }
      this.cursor = this.snapAt(e);
      this.onCursor(this.cursor);
      this.draw();
    });
    // A click, not a drag: times are measured from there; again on it, no more.
    canvas.addEventListener("mouseup", (e) => {
      if (!drag || drag.moved) return;
      const c = this.snapAt(e);
      this.anchor = this.anchor === c ? null : c;
      this.draw();
    });
    canvas.addEventListener("mouseleave", () => {
      this.cursor = null;
      this.onCursor(null);
      this.els.cursor.textContent = "";
      this.draw();
    });
    this.els.follow.addEventListener("change", (e) => { this.follow = e.target.checked; this.draw(); });
    new ResizeObserver(() => this.draw()).observe(canvas);
    let boxH = 0; // the rows grow with their box
    new ResizeObserver(([e]) => {
      if (Math.abs(e.contentRect.height - boxH) < 1) return;
      boxH = e.contentRect.height;
      this.resize();
    }).observe(canvas.parentElement);
    matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => this.draw());
  }

  draw() {
    const { canvas } = this.els;
    const dpr = window.devicePixelRatio || 1;
    const w = canvas.clientWidth, h = canvas.clientHeight;
    if (!w || !h) return;
    if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
    }
    const g = canvas.getContext("2d");
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    const ink = cssColor("--ink"), muted = cssColor("--muted"), line = cssColor("--line"), trace = cssColor("--trace");
    const smColor = [0, 1, 2, 3].map((n) => cssColor(`--sm${n}`));
    g.clearRect(0, 0, w, h);
    const t = this.chip.trace();
    const [first, last] = traceRange(t);
    if (this.follow) this.start = Math.max(first, last - this.span);
    this.start = Math.max(first, Math.min(this.start, last - 1));
    const plotW = w - LABEL_W;
    const perPx = this.span / plotW;
    const x = (c) => LABEL_W + (c - this.start) / perPx;

    // Time axis and grid.
    g.font = "10.5px 'JetBrains Mono', ui-monospace, monospace";
    g.lineWidth = 1;
    const tick = tickStep(this.span, plotW);
    for (let c = this.origin + Math.ceil((this.start - this.origin) / tick) * tick; c < this.start + this.span; c += tick) {
      const px = Math.round(x(c)) + 0.5;
      g.strokeStyle = line;
      g.beginPath();
      g.moveTo(px, AXIS_H - 4);
      g.lineTo(px, h);
      g.stroke();
      g.fillStyle = muted;
      g.fillText(formatTime(c - this.origin), px + 3, 12);
    }

    const shown = this.rows.map(signal);
    const begin = Math.max(first, Math.floor(this.start));
    const end = Math.min(last, Math.ceil(this.start + this.span));
    g.font = "11.5px 'JetBrains Mono', ui-monospace, monospace";
    shown.forEach((sig, r) => {
      const top = AXIS_H + r * this.rowH, hi = top + 4, lo = top + this.rowH - 5;
      const col = sig.sm !== undefined ? smColor[sig.sm] : sig.host ? muted : trace;
      if (r % 2) {
        g.fillStyle = "rgba(127,127,127,.06)";
        g.fillRect(0, top, w, this.rowH);
      }
      g.fillStyle = sig.sm !== undefined ? col : ink;
      g.fillText(sig.label, 10, top + 16);
      if (end <= begin) return;
      if (this.refs.has(sig.id)) this.drawRef(g, this.refs.get(sig.id), x, w, hi, lo, col);
      g.strokeStyle = col;
      if (sig.width === 1) this.drawBit(g, t, sig, begin, end, perPx, plotW, hi, lo);
      else this.drawBus(g, t, sig, begin, end, perPx, x, hi, lo, ink);
    });
    // Decoders: from a margin before the view, so a frame that starts
    // off screen still shows.
    const margin = Math.min(200_000, Math.max(this.span, 50_000));
    const dBegin = Math.max(first, begin - margin);
    const wide = this.span > DECODE_MAX;
    this.decoded = wide ? this.decoders.map(() => []) : this.decodeAll(t, dBegin, end);
    this.decoders.forEach((p, k) => {
      const top = AXIS_H + (shown.length + k) * this.rowH, hi = top + 3, lo = top + this.rowH - 3;
      g.fillStyle = "rgba(127,127,127,.10)";
      g.fillRect(0, top, w, this.rowH);
      g.fillStyle = ink;
      g.save();
      g.beginPath();
      g.rect(0, top, LABEL_W - 4, this.rowH);
      g.clip();
      g.fillText(this.title(p), 10, top + 16);
      g.restore();
      if (wide) {
        g.fillStyle = muted;
        g.fillText("zoom in to decode", LABEL_W + 8, top + 16);
        return;
      }
      for (const f of this.decoded[k]) {
        const x0 = Math.max(LABEL_W, x(f.start)), x1 = Math.min(w, Math.max(x(f.end), x(f.start) + 2));
        if (x1 < LABEL_W || x0 > w) continue;
        const col = { data: smColor[0], ack: trace, ctrl: smColor[2], nack: smColor[1], err: cssColor("--err") }[f.kind] ?? ink;
        g.fillStyle = col;
        g.globalAlpha = 0.18;
        g.fillRect(x0, hi, x1 - x0, lo - hi);
        g.globalAlpha = 1;
        g.strokeStyle = col;
        g.lineWidth = 1;
        g.strokeRect(x0 + 0.5, hi + 0.5, Math.max(1, x1 - x0 - 1), lo - hi - 1);
        let tx = x0 + 4;
        if (f.color && x1 - x0 > 14) {
          g.fillStyle = f.color;
          g.fillRect(tx, hi + 5, 10, lo - hi - 10);
          tx += 14;
        }
        if (x1 - tx > 12) {
          g.save();
          g.beginPath();
          g.rect(x0, hi, x1 - x0 - 2, lo - hi);
          g.clip();
          g.fillStyle = ink;
          g.fillText(f.text, tx, lo - 5);
          g.restore();
        }
      }
    });

    g.strokeStyle = line;
    g.lineWidth = 1;
    g.beginPath();
    g.moveTo(LABEL_W - 0.5, 0);
    g.lineTo(LABEL_W - 0.5, h);
    g.stroke();

    // Where a check found a difference, and where times are measured from.
    const flag = (cycle, color, label) => {
      if (cycle < this.start || cycle > this.start + this.span) return;
      const px = Math.round(x(cycle)) + 0.5;
      g.strokeStyle = g.fillStyle = color;
      g.lineWidth = 1.5;
      g.beginPath();
      g.moveTo(px, AXIS_H - 4);
      g.lineTo(px, h);
      g.stroke();
      g.fillText(label, px + 3, AXIS_H + 9);
      g.lineWidth = 1;
    };
    g.save();
    g.fillStyle = cssColor("--err");
    g.globalAlpha = 0.16;
    for (const [a, b] of this.spans) {
      if (b < this.start || a > this.start + this.span) continue;
      g.fillRect(x(a), AXIS_H, Math.max(2, x(b) - x(a)), h - AXIS_H);
    }
    g.restore();
    for (const m of this.marks) flag(m, cssColor("--err"), "≠");
    if (this.anchor !== null) flag(this.anchor, smColor[1], "0");

    if (this.cursor !== null && this.cursor >= first && this.cursor < last) {
      const px = Math.round(x(this.cursor)) + 0.5;
      g.strokeStyle = smColor[0];
      g.setLineDash([4, 3]);
      g.beginPath();
      g.moveTo(px, AXIS_H - 4);
      g.lineTo(px, h);
      g.stroke();
      g.setLineDash([]);
      const vals = shown.map((s) => `${s.label.replace(/^GPIO /, "")}=${value(t, this.cursor, s)}`)
        .concat(this.decoded.map((frames, k) => {
          const f = frames.find((f) => f.start <= this.cursor && this.cursor < f.end);
          return f ? `${this.title(this.decoders[k]).split(" ")[0]}: ${f.text}` : null;
        }).filter(Boolean)).join("  ");
      const from = this.anchor ?? this.origin;
      this.els.cursor.textContent = `${this.anchor === null ? "" : "Δ "}${((this.cursor - from) / MHZ).toFixed(3)} µs · ` +
        `${this.cursor - from} cycle${Math.abs(this.cursor - from) === 1 ? "" : "s"}   ${vals}`;
    }
  }

  // A reference waveform: a faint band the trace runs in while it follows it.
  drawRef(g, runs, x, w, hi, lo, color) {
    g.save();
    g.strokeStyle = color;
    g.globalAlpha = 0.28;
    g.lineWidth = 7;
    g.beginPath();
    let c = this.origin;
    for (const [v, n] of runs) {
      const x0 = Math.max(LABEL_W, x(c)), x1 = Math.min(w, x(c + n)), y = v ? hi : lo;
      c += n;
      if (x1 <= LABEL_W) continue;
      if (x0 >= w) break;
      g.moveTo(x0, y);
      g.lineTo(x1, y);
    }
    g.stroke();
    g.restore();
  }

  // One column per pixel: min and max of the cycles it covers; dashed and
  // faded where the chip does not drive the pad.
  drawBit(g, t, sig, begin, end, perPx, plotW, hi, lo) {
    g.lineWidth = 1.5;
    g.beginPath();
    let prevY = null, prevUnd = false;
    for (let px = Math.max(0, Math.floor((begin - this.start) / perPx)); px < plotW; px++) {
      const c0 = Math.floor(this.start + px * perPx), c1 = Math.max(c0 + 1, Math.floor(this.start + (px + 1) * perPx));
      if (c0 >= end) break;
      let min = 1, max = 0, und = false;
      const stride = Math.max(1, Math.floor((c1 - c0) / 64));
      for (let c = Math.max(c0, begin); c < Math.min(c1, end); c += stride) {
        const v = value(t, c, sig);
        if (v < min) min = v;
        if (v > max) max = v;
        if (!driven(t, c, sig)) und = true;
      }
      const X = LABEL_W + px;
      if (und !== prevUnd) {
        g.stroke();
        g.globalAlpha = und ? 0.4 : 1;
        g.setLineDash(und ? [3, 2] : []);
        g.beginPath();
        if (prevY !== null) g.moveTo(X, prevY);
        prevUnd = und;
      }
      if (min !== max) {
        g.moveTo(X + 0.5, hi);
        g.lineTo(X + 0.5, lo);
        prevY = null;
      } else {
        const Y = (max ? hi : lo) + 0.5;
        if (prevY === null) g.moveTo(X, Y);
        else if (prevY !== Y) g.lineTo(X, Y);
        g.lineTo(X + 1, Y);
        prevY = Y;
      }
    }
    g.stroke();
    g.globalAlpha = 1;
    g.setLineDash([]);
  }

  // A box per run of equal values, labelled when wide enough.
  drawBus(g, t, sig, begin, end, perPx, x, hi, lo, ink) {
    g.lineWidth = 1.2;
    for (const [c, e, v] of runs(t, sig, begin, end, Math.ceil(perPx * 2000), Math.floor(perPx))) {
      const x0 = x(c), x1 = x(e), mid = (hi + lo) / 2, k = Math.min(3, (x1 - x0) / 2);
      g.beginPath();
      g.moveTo(x0, mid);
      g.lineTo(x0 + k, hi);
      g.lineTo(x1 - k, hi);
      g.lineTo(x1, mid);
      g.lineTo(x1 - k, lo);
      g.lineTo(x0 + k, lo);
      g.closePath();
      g.stroke();
      if (x1 - x0 > 20) {
        g.save();
        g.beginPath();
        g.rect(x0 + 3, hi, x1 - x0 - 6, lo - hi);
        g.clip();
        g.fillStyle = ink;
        g.fillText(String(v), x0 + 5, lo - 3);
        g.restore();
      }
    }
  }
}
