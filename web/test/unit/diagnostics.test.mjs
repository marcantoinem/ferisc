import { test } from "node:test";
import assert from "node:assert/strict";
import { ansiToHtml, renderedBody, codeUrl, squiggles, applyFix } from "../../app/lib/diagnostics.js";

test("rustc colours become spans, text is escaped", () => {
  assert.equal(ansiToHtml("\x1b[0m\x1b[1m\x1b[38;5;9merror\x1b[0m: a <b>"), '<span class="a-bold a-red">error</span>: a &lt;b&gt;');
  assert.equal(ansiToHtml("\x1b[1m\x1b[91m^^^\x1b[0m x"), '<span class="a-bold a-red">^^^</span> x');
  assert.equal(ansiToHtml("\x1b[1;94m |\x1b[0m"), '<span class="a-bold a-blue"> |</span>');
});

test("the body drops the title line; codes link to their page", () => {
  assert.equal(renderedBody("error[E0308]: x\n --> a\n  |\n\n"), " --> a\n  |");
  assert.equal(renderedBody("error: x"), "");
  assert.equal(codeUrl("E0308"), "https://doc.rust-lang.org/error_codes/E0308.html");
  assert.equal(codeUrl(""), "");
});

test("spans to underline, per line, primary first", () => {
  const e = { title: "mismatched types", line: 6, marks: [
    { line: 6, column: 21, end_line: 6, end_column: 24, label: "expected `u8`", primary: true },
    { line: 6, column: 16, end_line: 6, end_column: 18, label: "", primary: false },
    { line: 7, column: 5, end_line: 8, end_column: 3, label: "", primary: false },
    { line: 9, column: 4, end_line: 9, end_column: 4, label: "", primary: false },
  ] };
  assert.deepEqual(squiggles([e]), [
    { line: 6, from: 21, to: 24, primary: true, message: "mismatched types: expected `u8`" },
    { line: 6, from: 16, to: 18, primary: false, message: "mismatched types" },
    { line: 7, from: 5, to: Infinity, primary: false, message: "mismatched types" },
    { line: 8, from: 1, to: 3, primary: false, message: "mismatched types" },
    { line: 9, from: 4, to: 5, primary: false, message: "mismatched types" },
  ]);
  // In-page errors: a line and column, no span.
  assert.deepEqual(squiggles([{ line: 3, column: 2, message: "m" }, { line: 0, message: "call" }]),
    [{ line: 3, from: 1, to: Infinity, primary: true, message: "m" }]);
});

test("a fix is applied at its place", () => {
  const src = "a\n    set(pins, 1)\n    x";
  const fix = { edits: [{ line: 2, column: 17, end_line: 2, end_column: 17, text: ";" }] };
  assert.deepEqual(applyFix(src, fix), { source: "a\n    set(pins, 1);\n    x", at: 19 });
  const two = { edits: [{ line: 1, column: 1, end_line: 1, end_column: 2, text: "b" }, { line: 3, column: 5, end_line: 3, end_column: 6, text: "yy" }] };
  assert.equal(applyFix(src, two).source, "b\n    set(pins, 1)\n    yy");
});
