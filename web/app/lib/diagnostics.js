// Compiler errors for the page: rustc's coloured text to HTML, the spans to
// underline in the editor, and rustc's suggested fixes applied to the
// source. No DOM: tested in Node (web/test/unit/diagnostics.test.mjs).
import { esc } from "./format.js";

const COLOURS = { 31: "red", 32: "green", 33: "yellow", 34: "blue", 35: "magenta", 36: "cyan", 37: "white" };

/** Text with ANSI SGR colour codes (as rustc prints) to HTML spans. */
export function ansiToHtml(text) {
  let out = "", bold = false, colour = "", open = false;
  const parts = String(text).split(/\x1b\[([\d;]*)m/);
  for (let i = 0; i < parts.length; i++) {
    if (i % 2 === 0) {
      if (!parts[i]) continue;
      const cls = [bold ? "a-bold" : "", colour ? `a-${colour}` : ""].filter(Boolean).join(" ");
      out += cls ? `<span class="${cls}">${esc(parts[i])}</span>` : esc(parts[i]);
      continue;
    }
    const codes = (parts[i] || "0").split(";").map(Number);
    for (let k = 0; k < codes.length; k++) {
      const code = codes[k];
      if (code === 38 && codes[k + 1] === 5) { // 256 colours: the first 16 only
        const n = codes[k + 2];
        k += 2;
        colour = COLOURS[n < 8 ? 30 + n : 22 + n] ?? "";
      } else if (code === 0) { bold = false; colour = ""; }
      else if (code === 1) bold = true;
      else if (code === 22) bold = false;
      else if (code === 39) colour = "";
      else if (COLOURS[code]) colour = COLOURS[code];
      else if (COLOURS[code - 60]) colour = COLOURS[code - 60]; // bright
    }
  }
  return out;
}

/** rustc's text without its first line (the title, shown apart). */
export function renderedBody(rendered) {
  const text = String(rendered ?? "").replace(/\s+$/, "");
  const nl = text.indexOf("\n");
  return nl < 0 ? "" : text.slice(nl + 1);
}

/** Link to the explanation of a rustc error code (E0308), or "". */
export const codeUrl = (code) => (/^E\d{4}$/.test(code ?? "") ? `https://doc.rust-lang.org/error_codes/${code}.html` : "");

/**
 * The spans of these errors, one per line they cover:
 * [{line, from, to, primary, message}] with columns from 1, `to` exclusive
 * (Infinity: to the end of the line). An error without spans marks its line.
 */
export function squiggles(errors) {
  const out = [];
  for (const e of errors) {
    const marks = e.marks?.length ? e.marks : e.line ? [{ line: e.line, column: 0, end_line: e.line, end_column: 0, primary: true }] : [];
    for (const m of marks) {
      const message = m.label ? `${e.title ?? e.message}: ${m.label}` : (e.title ?? e.message);
      const last = m.end_line ?? m.line;
      for (let line = m.line; line <= last; line++) {
        const from = line === m.line && m.column ? m.column : 1;
        let to = line === last && m.end_column ? m.end_column : Infinity;
        if (!m.column) to = Infinity;
        if (to <= from) to = from + 1; // an insertion point: one cell wide
        out.push({ line, from, to, primary: m.primary !== false, message });
      }
    }
  }
  return out;
}

/** The source with one fix's edits ({line, column, end_line, end_column, text}) applied. */
export function applyFix(source, fix) {
  const lines = source.split("\n");
  const offset = (line, column) => {
    let pos = 0;
    for (let i = 0; i < line - 1; i++) pos += (lines[i]?.length ?? 0) + 1;
    return pos + [...(lines[line - 1] ?? "")].slice(0, column - 1).join("").length;
  };
  const edits = fix.edits
    .map((e) => ({ from: offset(e.line, e.column), to: offset(e.end_line, e.end_column), text: e.text }))
    .sort((a, b) => b.from - a.from);
  let out = source;
  for (const e of edits) out = out.slice(0, e.from) + e.text + out.slice(e.to);
  return { source: out, at: edits.length ? edits[edits.length - 1].from + edits[edits.length - 1].text.length : 0 };
}
