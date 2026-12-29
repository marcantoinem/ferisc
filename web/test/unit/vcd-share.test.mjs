// The VCD writer and the share links (app/lib/vcd.js, app/lib/share.js).
import { test } from "node:test";
import assert from "node:assert/strict";
import { vcd } from "../../app/lib/vcd.js";
import { encodeState, readLink } from "../../app/lib/share.js";
import { signal } from "../../app/lib/signals.js";
import { TRACE_WORDS } from "../../app/ferisc.js";

test("a VCD file has a variable a row, and a line a change", () => {
  // GPIO 8 high on cycles 2..3, SM0 PC 5 from cycle 1.
  const words = new Uint32Array(8 * TRACE_WORDS);
  for (const c of [2, 3]) words[c * TRACE_WORDS] = 1 << 8;
  for (let c = 1; c < 8; c++) words[c * TRACE_WORDS + 1] = 5;
  const t = { words, capacity: 8, written: 8 };
  const text = vcd(t, [signal(8), signal(400)], 0, 6, "a test");
  assert.match(text, /\$timescale 1ps \$end/);
  assert.match(text, /\$var wire 1 ! gpio8_out \$end/);
  assert.match(text, /\$var wire 8 " sm0_pc \$end/);
  assert.match(text, /\$comment a test \$end/);
  const body = text.split("$enddefinitions $end\n")[1].trim().split("\n");
  assert.deepEqual(body, ["#0", "0!", "b0 \"", "#16667", "b101 \"", "#33333", "1!", "#66667", "0!", "#100000"]);
});

test("a shared link brings the same state back, and asks for an example", async () => {
  const state = { example: "uart", sms: [{ sm: 0, program: "x".repeat(5000) + "é ✓" }], checks: [{ kind: "timing", row: 8, expect: "high >= 4us" }] };
  const s = await encodeState(state);
  assert.match(s, /^[A-Za-z0-9_-]+$/);
  assert.ok(s.length < 400, `${s.length} characters`);
  assert.deepEqual(await readLink(`#s=${s}`), { state });
  assert.deepEqual(await readLink("#example=ws2812"), { example: "ws2812", try: null });
  assert.deepEqual(await readLink("#example=ws2812&try=0"), { example: "ws2812", try: 0 });
  assert.equal(await readLink("#s=garbage"), null);
  assert.equal(await readLink(""), null);
});
