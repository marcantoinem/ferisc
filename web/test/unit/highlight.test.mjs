import { test } from "node:test";
import assert from "node:assert/strict";
import { rustLine, asmLine, highlight, nextIndent } from "../../app/lib/highlight.js";

const classes = (html) => [...html.matchAll(/<span class="(t-\w+)">([^<]*)<\/span>/g)].map((m) => [m[1], m[2]]);

test("rust: keywords, registers, calls, numbers, comments", () => {
  assert.deepEqual(classes(rustLine("    set(pins, 1).delay(half - 1); // high")), [
    ["t-fn", "set("], ["t-reg", "pins"], ["t-num", "1"], ["t-fn", "delay("], ["t-num", "1"], ["t-com", "// high"],
  ]);
  assert.deepEqual(classes(rustLine("fn tx(bits: u8) {")), [["t-kw", "fn"], ["t-fn", "tx("], ["t-kw", "u8"]]);
  assert.deepEqual(classes(rustLine("#[program(set_count = 1)]")), [["t-attr", "#[program(set_count = 1)]"]]);
  assert.deepEqual(classes(rustLine("/// doc")), [["t-doc", "/// doc"]]);
  assert.deepEqual(classes(rustLine(`assert!(x, "a < b");`)), [["t-fn", "assert!"], ["t-reg", "x"], ["t-str", "&quot;a &lt; b&quot;"]]);
});

test("asm: labels, directives, mnemonics, delays", () => {
  assert.deepEqual(classes(asmLine("loop:")), [["t-label", "loop:"]]);
  assert.deepEqual(classes(asmLine(".side_set 1")), [["t-dir", ".side_set"], ["t-num", "1"]]);
  assert.deepEqual(classes(asmLine("    jmp x-- loop [3] ; again")), [
    ["t-kw", "jmp"], ["t-reg", "x"], ["t-num", "[3]"], ["t-com", "; again"],
  ]);
});

test("text is escaped and never lost", () => {
  for (const line of ["a < b && c > d", "    mov x, ~osr", "let s = \"<\";"]) {
    for (const f of [rustLine, asmLine]) {
      const text = f(line).replace(/<[^>]+>/g, "").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&amp;/g, "&").replace(/&quot;/g, '"');
      assert.equal(text, line);
    }
  }
});

test("highlight marks bad lines, one div per line", () => {
  const html = highlight("a\nb\nc", "asm", new Set([2]));
  assert.equal(html.match(/<div/g).length, 3);
  assert.match(html, /<div>a<\/div><div class="bad">b<\/div>/);
});

test("auto-indent after brackets and labels", () => {
  assert.equal(nextIndent("    loop {", "rust"), "        ");
  assert.equal(nextIndent("    x = 1;", "rust"), "    ");
  assert.equal(nextIndent("start:", "asm"), "    ");
  assert.equal(nextIndent("start:", "rust"), "");
});
