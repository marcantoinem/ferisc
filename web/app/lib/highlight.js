// Syntax highlighting of the editor: one line of source to HTML with
// `t-*` classes (style.css). No DOM: tested in Node.
import { esc } from "./format.js";

const RUST_KW = new Set(("as break const continue else enum false fn for if impl in let loop match mod mut pub " +
  "return self static struct true type use where while u8 u16 u32 u64 usize i32 bool").split(" "));
const REGS = new Set("x y isr osr pins pindirs pc null exec status".split(" "));
const ASM_OPS = new Set(("jmp wait in out push pull mov irq set nop side always iffull ifempty block noblock " +
  "gpio pin rel clear crc").split(" "));

function tokens(line, re, kind) {
  let out = "", at = 0;
  for (const m of line.matchAll(re)) {
    if (!m[0]) continue;
    out += esc(line.slice(at, m.index));
    const cls = kind(m);
    out += cls ? `<span class="${cls}">${esc(m[0])}</span>` : esc(m[0]);
    at = m.index + m[0].length;
  }
  return out + esc(line.slice(at));
}

const RUST_RE = /(\/\/[!/].*$)|(\/\/.*$)|("(?:[^"\\]|\\.)*"?)|(#!?\[[^\]]*\]?)|\b(0x[\da-fA-F_]+|0b[01_]+|\d[\d_]*)(?:u8|u16|u32|usize|i32)?\b|\b([A-Za-z_]\w*)\b(\s*[(!])?/g;

export function rustLine(line) {
  return tokens(line, RUST_RE, (m) => {
    if (m[1]) return "t-doc";
    if (m[2]) return "t-com";
    if (m[3]) return "t-str";
    if (m[4]) return "t-attr";
    if (m[5]) return "t-num";
    if (RUST_KW.has(m[6])) return "t-kw";
    if (REGS.has(m[6])) return "t-reg";
    if (m[7]) return "t-fn";
    return null;
  });
}

const ASM_RE = /((?:;|\/\/).*$)|^(\s*[A-Za-z_]\w*:)|(\.[a-z_]+)|\b(0x[\da-fA-F_]+|0b[01_]+|\d+)\b|\b([A-Za-z_]\w*)\b|(\[[^\]]*\])/g;

export function asmLine(line) {
  return tokens(line, ASM_RE, (m) => {
    if (m[1]) return "t-com";
    if (m[2]) return "t-label";
    if (m[3]) return "t-dir";
    if (m[4] || m[6]) return "t-num";
    return REGS.has(m[5]) ? "t-reg" : ASM_OPS.has(m[5]) ? "t-kw" : null;
  });
}

/** HTML of a whole source, one `<div>` per line, `bad` on the lines in `badLines`. */
export function highlight(source, lang, badLines = new Set()) {
  const line = lang === "rust" ? rustLine : asmLine;
  return source.split("\n").map((l, i) =>
    `<div${badLines.has(i + 1) ? ' class="bad"' : ""}>${line(l) || " "}</div>`).join("");
}

/** The indentation for a new line after `line`: kept, one level more after an opening bracket (or a label in assembly). */
export function nextIndent(line, lang) {
  let indent = line.match(/^\s*/)[0];
  if (/[{(\[]\s*$/.test(line) || (lang === "asm" && /^\s*[A-Za-z_]\w*:\s*$/.test(line))) indent += "    ";
  return indent;
}
