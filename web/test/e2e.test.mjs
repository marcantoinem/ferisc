// The page in Chromium (Playwright): every example passes its test, the
// test runs again while the program is typed, checks fail and are
// accepted, languages switch, the console talks to the chip, the clock
// runs on to a breakpoint, edits are kept across reloads. Needs web/dist:
//   node --test test/e2e.test.mjs
// Playwright comes from web/node_modules (npm install) or a global install;
// without it the tests are skipped.
import { test, before, after } from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { serve } from "../serve.mjs";

let chromium = null;
try {
  ({ chromium } = createRequire(import.meta.url)("playwright"));
} catch { /* skipped below */ }
const skip = chromium ? false : "playwright is not installed (npm install in web/)";
const dist = fileURLToPath(new URL("../dist", import.meta.url));

let server, browser, page, url;
const errors = [];

before(async () => {
  if (skip) return;
  ({ server, url } = await serve({ roots: [dist], port: 0 }));
  browser = await chromium.launch();
  page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  await page.goto(url);
  await page.waitForSelector("body[data-ready=true]");
});

after(async () => {
  await browser?.close();
  server?.close();
});

const app = (fn, arg) => page.evaluate(fn, arg);
const consoleText = () => page.locator("#console").innerText();
const verdict = () => page.locator("#verdict").innerText();
const cycle = () => app(() => globalThis.ferisc.chip.cycle());

/** Does `action` and waits for the build, and the run when live, that follows. */
async function updated(action) {
  const n = await app(() => globalThis.ferisc.updates);
  await action();
  await page.waitForFunction((n) => globalThis.ferisc.updates > n, n);
}
const pick = (id) => updated(() => page.selectOption("#example", id));
const reset = () => updated(() => page.selectOption("#example", "__reset"));
/** Types in the editor: `from` becomes `to`. */
const edit = (from, to) => app(([from, to]) => {
  const ed = document.getElementById("editor");
  ed.value = ed.value.replace(from, to);
  ed.dispatchEvent(new Event("input"));
}, [from, to]);
async function cmd(text) {
  await page.fill("#cmd", text);
  await page.press("#cmd", "Enter");
}

test("loads with no error", { skip }, async () => {
  assert.ok((await page.locator("#example option").count()) >= 9);
  assert.equal(await page.locator("#sm-tabs button").count(), 4);
  assert.equal(await app(() => globalThis.ferisc.status), "ran");
  assert.deepEqual(errors, []);
});

test("every example builds, runs and passes its checks", { skip }, async () => {
  const ids = await page.locator("#example option").evaluateAll((os) => os.map((o) => o.value).filter((v) => v !== "__reset"));
  let checks = 0;
  for (const id of ids) {
    await pick(id);
    const { status, errors, result, enable } = await app(() => {
      const { status, errors, result, chip } = globalThis.ferisc;
      return { status, errors, result, enable: chip.probes().enable };
    });
    assert.equal(status, "ran", id);
    assert.deepEqual(errors, [], id);
    assert.ok(enable, `${id}: a state machine is on`);
    assert.deepEqual(result.checks.filter((c) => !c.ok), [], id);
    assert.equal(await page.locator("#verdict .tag.bad").count(), 0, id);
    assert.equal(await page.locator(".check-row.ok").count(), result.checks.length, id);
    checks += result.checks.length;
  }
  assert.ok(checks >= 12, `${checks} checks`);
  assert.deepEqual(errors, []);
});

test("live: an error shows while typing, marks its line, and fixing it runs the test again", { skip }, async () => {
  await pick("counter");
  await updated(() => edit(".wrap_target", ".wrap_target\n    frobnicate pins"));
  assert.match(await verdict(), /✗ 1 error in SM0/);
  const error = page.locator("#errors div").first();
  assert.match(await error.innerText(), /^line \d+ · unknown instruction/);
  const line = +(await error.innerText()).match(/^line (\d+)/)[1];
  assert.equal(await page.locator("#gutter .bad").innerText(), String(line));
  assert.equal(await page.locator("#hl .bad").count(), 1);
  assert.equal(await page.locator("#sm-tabs em.bad").count(), 1);
  await error.click();
  const caretLine = await app(() => {
    const ed = document.getElementById("editor");
    return ed.value.slice(0, ed.selectionStart).split("\n").length;
  });
  assert.equal(caretLine, line);
  await updated(() => edit("\n    frobnicate pins", ""));
  assert.match(await verdict(), /✓ SM0 7 w[\s\S]*✓ RX FIFO 0/);
  assert.equal(await page.locator("#errors div").count(), 0);
});

test("live: a program that changes fails its check, which says what it got; accept expects that", { skip }, async () => {
  await pick("counter");
  await updated(() => edit("mov isr, osr", "mov isr, ~osr"));
  assert.match(await verdict(), /✗ RX FIFO 0: differs at #1/);
  assert.match(await page.locator(".check-row.bad .got").innerText(), /got fffffffa fffffff3 fffffffc\s+differs at #1/);
  await updated(() => page.click(".check-row [data-act=accept]"));
  assert.equal(await page.inputValue(".check-row input"), "0xfffffffa 0xfffffff3 0xfffffffc");
  assert.match(await verdict(), /✓ RX FIFO 0/);
  // The stimulus is part of the test: other words from the host, other words back.
  await updated(() => page.fill("#tx-list input", "1"));
  assert.match(await verdict(), /✗ RX FIFO 0: differs at #1/);
  await reset();
  assert.match(await verdict(), /✓ RX FIFO 0/);
});

test("without Live an edit builds but only Run test runs", { skip }, async () => {
  await pick("counter");
  await page.uncheck("#live", { force: true });
  try {
    const before = await app(() => globalThis.ferisc.programs[0].words);
    await updated(() => edit("[7]", "[3]"));
    assert.match(await verdict(), /✓ builds\s*not run/);
    assert.deepEqual(await app(() => globalThis.ferisc.programs[0].words), before);
    await updated(() => edit("[3]", "[99]"));
    assert.match(await verdict(), /✗ 1 error in SM0/);
    await edit("[99]", "[3]");
    await updated(() => page.keyboard.press("Control+Enter"));
    assert.equal(await app(() => globalThis.ferisc.status), "ran");
    assert.notDeepEqual(await app(() => globalThis.ferisc.programs[0].words), before);
  } finally {
    await page.check("#live", { force: true });
  }
  await reset();
});

test("a check is added empty, then accepts what the run got", { skip }, async () => {
  await pick("quadrature");
  assert.match(await verdict(), /nothing checked/);
  const add = async (title) => {
    const value = await page.locator("#check-add option").evaluateAll((os, title) => os.find((o) => o.textContent === title).value, title);
    await updated(() => page.selectOption("#check-add", value));
  };
  await add("RX FIFO 0");
  assert.equal(await page.locator(".check-row.bad").count(), 1);
  await updated(() => page.click(".check-row [data-act=accept]"));
  assert.equal(await page.locator(".check-row.ok").count(), 1);
  assert.equal(await page.inputValue(".check-row input"), "0x80000000");
  await updated(() => page.click(".check-row [data-act=remove]"));
  assert.equal(await page.locator(".check-row").count(), 0);
  await reset();
});

test("a pin with no decoder is checked against a reference waveform, shown behind it", { skip }, async () => {
  await pick("blink");
  assert.match(await verdict(), /✓ GPIO 8 out waveform/);
  assert.equal(await app(() => globalThis.ferisc.views.scope.waves.refs.get(8).length), 16);
  // On the counter: no reference yet, then what the run got.
  await pick("counter");
  const wave = await page.locator("#check-add option").evaluateAll((os) => os.find((o) => o.textContent === "GPIO 8 out waveform").value);
  await updated(() => page.selectOption("#check-add", wave));
  const row = page.locator(".check-row").nth(1);
  assert.match(await row.locator(".got").innerText(), /no reference yet/);
  await updated(() => row.locator("[data-act=accept]").click());
  assert.match(await verdict(), /✓ GPIO 8 out waveform/);
  // The program changes: the check says where the pin left the reference, and the waveform points at it.
  await updated(() => edit("[7]", "[3]"));
  assert.match(await verdict(), /✗ GPIO 8 out waveform: differs \d+\.\d\d µs after the start/);
  const { marks, at } = await app(() => ({ marks: globalThis.ferisc.views.scope.waves.marks, at: globalThis.ferisc.result.checks[1].at }));
  assert.deepEqual(marks, [at]);
  await updated(() => row.locator("[data-act=accept]").click());
  assert.deepEqual(await app(() => globalThis.ferisc.views.scope.waves.marks), []);
  // A click on the waveform measures from there: between two edges of the pin, 5 cycles.
  const box = await page.locator("#wave").boundingBox();
  const xOf = (cycle) => app((c) => {
    const w = globalThis.ferisc.views.scope.waves;
    return 118 + ((c - w.start) / w.span) * (document.getElementById("wave").clientWidth - 118);
  }, cycle);
  const edge = await app(() => globalThis.ferisc.result.start + +globalThis.ferisc.state.checks[1].expect.match(/^\d (\d+)/)[1]);
  await page.mouse.click(box.x + await xOf(edge) + 1, box.y + 32);
  await page.mouse.move(box.x + await xOf(edge + 5) + 1, box.y + 32);
  assert.match(await page.innerText("#wave-cursor"), /^Δ 0\.083 µs · 5 cycles/);
  await page.mouse.click(box.x + await xOf(edge) + 1, box.y + 32);
  await page.mouse.move(box.x + await xOf(edge + 5) + 1, box.y + 32);
  assert.doesNotMatch(await page.innerText("#wave-cursor"), /Δ/);
  await reset();
});

test("timing rules from a datasheet: each rule's result, the bit out of its limits shown on the waveform", { skip }, async () => {
  await pick("ws2812");
  assert.match(await verdict(), /✓ GPIO 8 out timing/);
  const row = page.locator(".check-row").nth(1);
  assert.equal(await row.locator("li.ok").count(), 3);
  assert.match(await row.locator("li").first().innerText(), /^✓ T0H, T1H: 400\.\.933\.3 ns over 72$/);
  // Tighter than the program: the rule fails, says when, and the pulse is drawn.
  await updated(async () => {
    await row.locator("textarea").fill("T1H: longest high <= 850ns\nbit: period = 1.25us ± 600ns");
    await row.locator("textarea").dispatchEvent("input");
  });
  assert.match(await verdict(), /✗ GPIO 8 out timing: T1H: 933\.3 ns at [\d.]+ µs after the start, needs ≤ 850 ns/);
  const { spans, at } = await app(() => ({ spans: globalThis.ferisc.views.scope.waves.spans, at: globalThis.ferisc.result.checks[1].at }));
  assert.equal(spans.length, 1);
  assert.equal(spans[0][0], at);
  // A click on the rule brings that pulse into view.
  await app(() => globalThis.ferisc.views.scope.waves.view(0, 100));
  await row.locator("li.bad").click();
  const w = await app(() => ({ start: globalThis.ferisc.views.scope.waves.start, span: globalThis.ferisc.views.scope.waves.span }));
  assert.ok(w.start <= at && at < w.start + w.span, JSON.stringify({ w, at }));
  // The rows shown, as a VCD file.
  const [download] = await Promise.all([page.waitForEvent("download"), page.click("#wave-vcd")]);
  assert.equal(download.suggestedFilename(), "ferisc-ws2812.vcd");
  const vcd = await (await download.createReadStream()).toArray();
  const text = Buffer.concat(vcd).toString();
  assert.match(text, /\$var wire 1 ! gpio8_out \$end/);
  assert.ok(text.split("\n").filter((l) => l === "1!").length >= 72, "a line a rising edge");
  // Share: a link that opens the page as it is, here or in another tab.
  await page.click("#share");
  await page.waitForFunction(() => location.hash.startsWith("#s="));
  const link = await page.evaluate(() => location.href);
  assert.match(link, /#s=[A-Za-z0-9_-]+$/);
  await reset();
  const other = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
  await other.goto(link);
  await other.waitForSelector("body[data-ready=true]");
  assert.equal(await other.evaluate(() => globalThis.ferisc.state.checks[1].expect), "T1H: longest high <= 850ns\nbit: period = 1.25us ± 600ns");
  assert.match(await other.locator("#verdict").innerText(), /✗ GPIO 8 out timing/);
  await other.goto(url.replace(/\/?$/, "/") + "#example=uart");
  await other.waitForFunction(() => globalThis.ferisc?.state?.example === "uart");
  await other.close();
  await page.goto(url);
  await page.waitForSelector("body[data-ready=true]");
  await pick("ws2812");
  await reset();
});

test("a device that answers: the EEPROM on the board, what it did, its memory checked", { skip }, async () => {
  await pick("i2c-eeprom");
  assert.match(await verdict(), /✓ I2C frames.*✓ RX FIFO 0.*✓ device memory/s);
  assert.equal(await page.locator("#device-send").count(), 0, "nothing to send: it answers");
  assert.match(await page.innerText("#device-log"), /write \[0x00\] = 0x48\nread \[0x00\] → 0x48\nread \[0x01\] → 0x65, NACK: the last\nmemory: 48 65 72 69 73 63 +'Herisc'/);
  // Another address: nobody answers.
  await updated(() => page.fill("#device [data-k=address]", "0x51"));
  assert.match(await verdict(), /✗ device memory/);
  assert.match(await page.innerText("#device-log"), /no transfer for it/);
  await reset();
});

test("experiments: a sender too fast misreads, a program one step late is refused where it is late", { skip }, async () => {
  await pick("uart-rx");
  assert.match(await verdict(), /✓ RX FIFO 0/);
  await updated(() => page.click("#experiments button:has-text('fast')"));
  assert.match(await verdict(), /✗ RX FIFO 0/);
  assert.match(await page.innerText("#experiments .look"), /samples 9 cycles off/);
  assert.equal(await app(() => globalThis.ferisc.state.device.bit), 15);
  await reset();
  assert.equal(await page.locator("#experiments .look").count(), 0, "reset clears the note");

  await pick("ws2812");
  assert.match(await verdict(), /✓ SM0 timing contract/);
  await updated(() => page.click("#experiments button:has-text('late')"));
  assert.match(await verdict(), /✗ SM0 timing contract/);
  assert.match(await page.inputValue("#editor"), /^; Make SM0 one step late: one more delay step at address \d+/);
  // The verdict opens the Chip tab, where the late path is red in the listing.
  await page.click("#verdict [data-tab=chip]:has-text('contract')");
  assert.ok(await page.locator("#listing .path").count() > 0, "the path is marked");
  assert.match(await page.innerText("#mem-sub"), /red: refused/);
  // The PC under the waveforms' cursor is outlined.
  const box = await page.locator("#wave").boundingBox();
  await page.mouse.move(box.x + box.width / 2, box.y + 20);
  await page.waitForSelector("#listing .cursor");
  await reset();
});

test("Start here: demos open in one click, the numbers link to their evidence", { skip }, async () => {
  assert.equal(await app(() => document.getElementById("welcome").open), false, "not shown to a browser driven by a test");
  await page.click("#home");
  assert.equal(await page.locator("#welcome a.demo").count(), await app(() => globalThis.ferisc.welcome.demos.length));
  for (const href of await page.locator("#welcome .facts a").evaluateAll((as) => as.map((a) => a.href))) assert.match(href, /^https:\/\/github\.com\/.+\/docs\/\w[\w-]*\.md$/);
  // The late demo: opens ws2812 and makes it late; the contract refuses it.
  await updated(() => page.click("#welcome a.demo:has-text('late')"));
  await page.waitForFunction(() => /✗ SM0 timing contract/.test(document.getElementById("verdict").innerText));
  assert.equal(await app(() => document.getElementById("welcome").open), false);
  await reset();
});

test("four protocols at once: one late state machine fails only its own check; the die lights what runs", { skip }, async () => {
  await pick("four");
  await page.click("[data-tab=test]");
  assert.equal(await page.locator("#verdict .tag.ok").count(), 8, "the programs and seven checks");
  await updated(() => page.click("#experiments button:has-text('late')"));
  const bad = await page.locator(".check-row.bad .title").allInnerTexts();
  assert.deepEqual(bad, ["GPIO 9 out timing"]);
  await reset();
  await page.click("[data-tab=chip]");
  assert.deepEqual(await page.locator("#die g.sm").evaluateAll((gs) => gs.map((g) => g.dataset.state)).then((s) => s.length), 4);
  // At the start of the run every state machine is working.
  const box = await page.locator("#wave").boundingBox();
  await page.mouse.move(box.x + 160, box.y + 30);
  await page.waitForFunction(() => /at the cursor/.test(document.getElementById("die-sub").textContent));
  const states = await page.locator("#die g.sm").evaluateAll((gs) => gs.map((g) => g.dataset.state));
  assert.ok(states.every((s) => s !== "off"), states.join());
  await page.mouse.move(0, 0);
  await page.click("[data-tab=test]");
});

test("a board device can be none", { skip }, async () => {
  await pick("blink");
  assert.equal(await page.inputValue('#device select[data-k="type"]'), "");
  assert.equal(await page.locator("#device-send").count(), 0);
});

test("the guided tour walks through the page, and the help dialog starts it again", { skip }, async () => {
  assert.equal(await page.locator(".tour").count(), 0, "not shown to a browser driven by a test");
  await page.click("#help");
  await page.click("#tour-start");
  await page.waitForSelector(".tour .tour-tip");
  const steps = await app(() => globalThis.ferisc.tour.steps);
  for (let i = 1; i < steps; i++) {
    assert.match(await page.innerText(".tour-tip"), new RegExp(`${i} / ${steps}`));
    await page.click(".tour [data-t=next]");
  }
  assert.equal(await page.innerText(".tour [data-t=next]"), "Done");
  await page.click(".tour [data-t=next]");
  assert.equal(await page.locator(".tour").count(), 0);
  assert.equal(await app(() => localStorage.getItem("ferisc-tour-done")), "1");
});

test("Rust to assembly keeps the program", { skip }, async () => {
  await pick("uart");
  const words = await app(() => globalThis.ferisc.programs[0].words);
  await updated(() => page.click(".seg [data-lang=asm]"));
  assert.match(await page.locator("#editor").inputValue(), /^; built from tx\(8\)/);
  assert.equal(await page.locator("#call-wrap").isHidden(), true);
  assert.deepEqual(await app(() => globalThis.ferisc.programs[0].words), words);
  assert.match(await verdict(), /✓ UART frames/);
  await reset();
  assert.equal(await app(() => globalThis.ferisc.state.sms[0].lang), "rust");
});

test("the console talks to the chip over SPI", { skip }, async () => {
  await pick("uart");
  await page.click("[data-tab=host]");
  await cmd("read id");
  assert.match(await consoleText(), /0x26 → 0x4652000c/);
  await cmd("clear");
  await cmd("tx 0 'ok'");
  await cmd("run 20000");
  await cmd("rx 1");
  const text = await consoleText();
  assert.match(text, /RX1 → 0x6f000000/);
  assert.match(text, /RX1 → 0x6b000000/);
  await page.fill("#tx-words", "'z'");
  await page.click("#tx-push");
  assert.match(await consoleText(), /TX0 ← 0x0000007a/);
  await cmd("frobnicate");
  assert.equal(await page.locator("#console .bad").last().innerText(), "unknown command frobnicate: try help");
});

test("a free state machine gets a program", { skip }, async () => {
  await pick("blink");
  await page.click('#sm-tabs [data-sm="2"]');
  assert.equal(await page.locator("#sm-empty").isVisible(), true);
  await updated(() => page.click("#use-sm"));
  // Rust with a build server, else assembly.
  assert.match(await page.locator('#sm-tabs [data-sm="2"]').innerText(), /square|assembly/);
  assert.equal(await app(() => globalThis.ferisc.programs[2].words.length), 2);
  assert.equal(await page.locator("#tx-list input").count(), 2, "its TX words can be given");
  await updated(() => page.click("#unuse-sm"));
  assert.equal(await app(() => globalThis.ferisc.programs[2]), null);
  await reset();
});

test("the clock runs on, steps, and stops at a breakpoint", { skip }, async () => {
  await pick("blink");
  await page.click("[data-tab=chip]");
  assert.equal(await page.locator(".card .status.run, .card .status.stall").count(), 1);
  const c0 = await cycle();
  await page.click("#step-cycle");
  assert.equal(await cycle(), c0 + 1);
  await page.click("#run");
  await page.waitForFunction((c) => globalThis.ferisc.chip.cycle() > c + 100000, c0);
  await page.click("#run");
  const c1 = await cycle();
  await page.waitForTimeout(100);
  assert.equal(await cycle(), c1, "paused");
  // A breakpoint on the second instruction stops a long run there.
  await page.locator("#listing [data-a]").nth(1).click();
  await page.click("#clock-more summary");
  await page.fill("#run-n", "100000");
  await page.click("#run-n-go");
  assert.equal(await app(() => globalThis.ferisc.chip.probes().sms[0].pc), 1);
  assert.ok(await cycle() < c1 + 100000);
  // The test stops there too, and checks nothing.
  await updated(() => page.click("#run-test"));
  assert.match(await verdict(), /stopped at the breakpoint: SM0 at 1/);
  assert.equal(await app(() => globalThis.ferisc.chip.probes().sms[0].pc), 1);
  await page.locator("#listing [data-a]").nth(1).click();
  await updated(() => page.click("#run-test"));
  assert.doesNotMatch(await verdict(), /breakpoint/);
  await page.click("[data-tab=test]");
});

test("decoders show frames; one can be added and removed", { skip }, async () => {
  await pick("uart");
  const texts = await app(() => globalThis.ferisc.views.scope.waves.decoded[0].map((f) => f.text));
  assert.ok(texts.includes("66 'f'"), texts.join(","));
  await page.click("#decoders summary");
  await updated(() => page.selectOption("#decoder-type", "spi"));
  assert.equal(await page.locator("#decoder-list .decoder").count(), 2);
  assert.equal(await page.innerText("#decoder-count"), "2");
  assert.ok(await page.locator("#check-add option", { hasText: "SPI frames" }).count(), "its frames can be checked");
  await updated(() => page.locator("#decoder-list .decoder").nth(1).locator("[data-act=remove]").click());
  assert.equal(await page.locator("#decoder-list .decoder").count(), 1);
  // Print the UART frames in the console.
  await page.locator("#decoder-list .decoder").first().locator("[data-act=frames]").click();
  assert.match(await consoleText(), /UART 8 out: 8 frames in the view/);
  await page.click("[data-tab=test]");
});

test("a device on the board sends when the run starts, and on demand", { skip }, async () => {
  await pick("ps2");
  assert.equal(await page.inputValue('#device select[data-k="type"]'), "ps2");
  assert.equal(await page.isChecked("#device-auto"), true);
  assert.match(await verdict(), /✓ PS\/2 frames[\s\S]*✓ RX FIFO 0/);
  // Another scan code at the start: the check on the frames says so.
  await updated(() => page.fill('#device input[data-k="bytes"]', "0x5a"));
  assert.match(await verdict(), /✗ PS\/2 frames: differs at #1/);
  // And once more by hand, into the running program.
  await page.click("#device-send");
  await page.click("[data-tab=host]");
  await cmd("rx 0");
  assert.match((await consoleText()).split("\n").at(-1), /RX0 → 0x000006b4/);
  await page.click("[data-tab=test]");
  await reset();
});

test("edits are kept across reloads, and reset restores the example", { skip }, async () => {
  await pick("blink");
  await updated(() => page.fill("#call", "blink(9)"));
  await page.fill("#run-length", "3000");
  await page.reload();
  await page.waitForSelector("body[data-ready=true]");
  assert.equal(await page.inputValue("#call"), "blink(9)");
  assert.equal(await page.inputValue("#run-length"), "3000");
  await reset();
  assert.equal(await app(() => globalThis.ferisc.state.sms[0].call), "blink(32)");
  assert.deepEqual(errors, []);
});
