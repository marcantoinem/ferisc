// The code editor: a transparent textarea over its highlighted copy (#hl)
// with line numbers (#gutter). Highlighting itself is lib/highlight.js.
import { highlight, nextIndent } from "../lib/highlight.js";
import { esc } from "../lib/format.js";

const LINE_H = 20; // px, as .code in style.css

export class Editor {
  /** `els`: {text, hl, gutter}; `onInput()` after each edit. */
  constructor(els, onInput) {
    this.els = els;
    this.lang = "rust";
    this.bad = new Set();
    this.squiggles = [];
    const { text } = els;
    text.addEventListener("input", () => {
      this.render();
      onInput();
    });
    text.addEventListener("scroll", () => this.sync());
    text.addEventListener("keydown", (e) => this.key(e));
  }

  get value() {
    return this.els.text.value;
  }

  /** Shows `source` in `lang` ("rust" or "asm"), scrolled to the top. */
  show(source, lang) {
    this.lang = lang;
    this.els.text.value = source;
    this.els.text.scrollTop = 0;
    this.els.text.scrollLeft = 0;
    this.render();
  }

  /**
   * Marks errors: `squiggles` from lib/diagnostics.js ({line, from, to,
   * primary, message}) are underlined; lines with a primary one are tinted.
   */
  mark(squiggles) {
    this.squiggles = squiggles;
    this.bad = new Set(squiggles.filter((q) => q.primary).map((q) => q.line));
    this.render();
  }

  render() {
    const lines = this.value.split("\n");
    this.els.hl.innerHTML = highlight(this.value, this.lang, this.bad) + "<div> </div>";
    const doc = this.els.hl.ownerDocument;
    const rows = this.els.hl.children;
    const said = new Map(); // line -> messages, for the gutter's tooltip
    for (const q of this.squiggles) {
      const row = rows[q.line - 1];
      const text = lines[q.line - 1];
      if (!row || text === undefined) continue; // the line is gone since the build
      const len = [...text].length;
      const from = Math.min(q.from, len + 1);
      const to = Math.max(from + 1, Math.min(q.to, len + 1));
      const u = doc.createElement("span");
      u.className = q.primary ? "squiggle" : "squiggle second";
      u.style.left = `${from - 1}ch`;
      u.style.width = `${to - from}ch`;
      row.append(u);
      if (q.primary) said.set(q.line, [...(said.get(q.line) ?? []), q.message]);
    }
    this.els.gutter.innerHTML = lines.map((_, i) => this.bad.has(i + 1)
      ? `<div class="bad" title="${esc(said.get(i + 1)?.join("\n") ?? "")}">${i + 1}</div>`
      : `<div>${i + 1}</div>`).join("");
    this.sync();
  }

  sync() {
    const { text, hl, gutter } = this.els;
    hl.scrollTop = text.scrollTop;
    hl.scrollLeft = text.scrollLeft;
    gutter.scrollTop = text.scrollTop;
  }

  /** Puts the caret at a line and column (from 1) and scrolls there. */
  goto(line, column = 1) {
    const { text } = this.els;
    const lines = text.value.split("\n");
    let pos = 0;
    for (let i = 0; i < line - 1 && i < lines.length; i++) pos += lines[i].length + 1;
    pos += Math.max(0, Math.min(column - 1, (lines[line - 1] ?? "").length));
    text.focus();
    text.setSelectionRange(pos, pos);
    text.scrollTop = Math.max(0, (line - 5) * LINE_H);
    this.sync();
  }

  /** Replaces the whole text, as an edit (undo works), caret at `at`. */
  replace(source, at) {
    const { text } = this.els;
    text.focus();
    text.select();
    if (!document.execCommand("insertText", false, source)) {
      text.value = source;
      text.dispatchEvent(new Event("input"));
    }
    text.setSelectionRange(at, at);
  }

  key(e) {
    if (e.ctrlKey || e.metaKey) return;
    const { text } = this.els;
    if (e.key === "Tab") {
      e.preventDefault();
      document.execCommand("insertText", false, "    ");
    } else if (e.key === "Enter") {
      e.preventDefault();
      const before = text.value.slice(0, text.selectionStart);
      document.execCommand("insertText", false, "\n" + nextIndent(before.slice(before.lastIndexOf("\n") + 1), this.lang));
    }
  }
}
