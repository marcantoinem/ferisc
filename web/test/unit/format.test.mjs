import { test } from "node:test";
import assert from "node:assert/strict";
import { esc, hex, formatTime, stepTime } from "../../app/lib/format.js";

test("hex pads and wraps to 32 bits", () => {
  assert.equal(hex(0x41), "0x00000041");
  assert.equal(hex(-1), "0xffffffff");
  assert.equal(hex(0x26, 2), "0x26");
});

test("esc escapes markup", () => {
  assert.equal(esc(`<a href="x">&</a>`), "&lt;a href=&quot;x&quot;&gt;&amp;&lt;/a&gt;");
});

test("times at 60 MHz", () => {
  assert.equal(formatTime(60), "1.00 µs");
  assert.equal(formatTime(60_000 * 2), "2.000 ms");
  assert.equal(formatTime(-90), "-1.50 µs");
  assert.equal(formatTime(-60_000 * 2), "-2.000 ms");
  assert.equal(stepTime(0), "step = 1 cycle = 16.7 ns");
  assert.equal(stepTime(3), "step = 4 cycles = 66.7 ns");
  assert.equal(stepTime(59999), "step = 60000 cycles = 1000.00 µs");
});
