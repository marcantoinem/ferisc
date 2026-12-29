// The test: what the chip gets from reset (run length, the host's TX
// words, a board device) and what to expect of it, with the verdict of the
// last run above the waveforms. The core runs it (web/core/src/test.rs).
import { esc, formatTime } from "../lib/format.js";
import { setupOf, txText, setTxText, checkTitle, checkChoices, setPath, switchLang } from "../lib/state.js";
import { fields, readField } from "./fields.js";

const $ = (id) => document.getElementById(id);

export function testView(app) {
  const { devices, decoders } = app.catalog;
  const device = () => devices.find((d) => d.type === app.state.device?.type);
  const ran = () => (app.status === "ran" ? app.result : null);

  function show() {
    const { state } = app;
    $("run-length").value = state.run;
    $("run-time").textContent = `= ${formatTime(state.run)}`;
    $("tx-list").innerHTML = state.sms.filter((s) => s.used).map((s) =>
      `<label class="row" style="--c:var(--sm${s.sm})" title="Words the host pushes into this TX FIFO before the programs start">` +
      `<i></i>SM${s.sm} TX<input data-sm="${s.sm}" value="${esc(txText(state, s.sm))}" placeholder="nothing · 0x41 66 'hi'" spellcheck="false"></label>`).join("");
    showDevice();
    showChecks();
    showExperiments();
  }

  // ---------------------------------------------------------------- experiments

  let look = { state: null, text: "" }; // what to look at after the last experiment, until the state is replaced

  function showExperiments() {
    const list = app.example?.experiments ?? [];
    $("experiments").innerHTML = !list.length ? "" :
      `<h2>Try <small>one click each; ↺ Reset in the example list undoes them</small></h2>` +
      `<div class="buttons">${list.map((x, i) => `<button class="small" data-x="${i}">${esc(x.title)}</button>`).join("")}</div>` +
      (look.state === app.state && look.text ? `<p class="look"><b>Look:</b> ${esc(look.text)}</p>` : "");
  }

  $("experiments").addEventListener("click", (e) => e.target.dataset.x && tryExperiment(+e.target.dataset.x));

  /** Does experiment `n` of the example: its changes, then the test. */
  async function tryExperiment(n) {
    const x = app.example?.experiments?.[n];
    if (!x) return;
    const { state } = app;
    for (const [path, value] of Object.entries(x.set ?? {})) setPath(state, path, value);
    if (x.late != null) {
      app.select(x.late); // keeps what the editor has, before the listing replaces it
      const s = state.sms[x.late];
      const built = app.programs[x.late];
      const answer = built ? app.core.call("late", { built }) : { error: "run the test first" };
      if (answer.error) {
        look = { state, text: answer.error };
        return showExperiments();
      }
      s.lang = "rust"; // the listing replaces the source, whatever it was
      switchLang(s, "asm", answer.listing);
      s.program = s.program.replace(/^; built from .*\n/, `; ${x.title}: one more delay step at address ${answer.address}\n`);
      app.views.program.show();
    }
    look = { state, text: x.look };
    show();
    app.store.put(state);
    await app.update(true);
  }

  // ---------------------------------------------------------------- stimulus

  function showDevice() {
    const { state } = app;
    const type = state.device?.type ?? "";
    $("device").classList.toggle("none", !state.device);
    $("device").innerHTML = `<label>Board device<select data-k="type"><option value="">none</option>` +
      devices.map((d) => `<option value="${d.type}" ${d.type === type ? "selected" : ""}>${d.name}</option>`).join("") +
      `</select></label>` + (!state.device ? `<span class="muted">a device on the board that sends to the chip, or answers it</span>` : fields(device(), state.device) +
      (device()?.answers
        ? `<div class="send muted">on the board for the whole run: it answers the chip as it goes</div><div id="device-log" class="device-log"></div>`
        : `<div class="send"><label class="check"><input type="checkbox" id="device-auto" ${state.device_auto ? "checked" : ""}> sends when the run starts</label>` +
          `<button id="device-send" class="small" title="Send now, and run the clock through it">Send now</button></div>`));
    deviceLog();
  }

  $("run-length").addEventListener("input", (e) => {
    app.state.run = Math.max(1, +e.target.value || 1);
    $("run-time").textContent = `= ${formatTime(app.state.run)}`;
    app.edited();
  });
  $("tx-list").addEventListener("input", (e) => {
    setTxText(app.state, +e.target.dataset.sm, e.target.value);
    app.edited();
  });
  $("device").addEventListener("input", (e) => {
    const { state } = app;
    if (e.target.id === "device-auto") {
      state.device_auto = e.target.checked;
    } else if (e.target.dataset.k === "type") {
      state.device = e.target.value ? setupOf(devices, e.target.value) : null;
      state.device_auto = !!state.device;
      showDevice();
    } else if (!readField(device(), state.device, e.target)) {
      return;
    }
    app.edited();
  });
  $("device").addEventListener("click", (e) => {
    if (e.target.id !== "device-send") return;
    app.stop();
    const cycles = app.core.call("play", { device: app.state.device });
    app.log([{ text: `${device().name} sends for ${formatTime(cycles)} (${cycles.toLocaleString("en")} cycles)`, cls: "note" }]);
    app.chip.run(cycles + 500, app.breakpoint);
    app.views.scope.last(cycles + 600);
    app.refresh();
  });

  /** What a device that answers did in the last run. */
  function deviceLog() {
    const el = $("device-log");
    if (!el) return;
    const d = ran()?.device;
    el.innerHTML = !d ? "" : (d.log.length ? d.log.map((l) => `<div>${esc(l)}</div>`).join("") : `<div class="muted">no transfer for it in this run</div>`) +
      `<div class="muted">memory: ${esc(d.memory)}</div>`;
  }

  // ---------------------------------------------------------------- checks

  function showChecks() {
    const { state } = app;
    $("checks").innerHTML = state.checks.map((c, i) =>
      `<div class="check-row" data-i="${i}" data-kind="${c.kind}"><b class="mark"></b><span class="title">${esc(checkTitle(c, state, decoders))}</span>` +
      (c.kind === "timing"
        ? `<textarea rows="${Math.max(2, c.expect.split(/[\n;]/).filter((l) => l.trim()).length)}" spellcheck="false" aria-label="rules" ` +
          `placeholder="rules from the datasheet, one a line: high >= 4us · cs- -> sck+ >= 100ns · longest low >= 88us · period = 1.6us ± 2% (empty: run, then Accept)">${esc(c.expect)}</textarea>`
        : `<input value="${esc(c.expect)}" spellcheck="false" aria-label="expected" placeholder="${c.kind === "wave"
          ? "no reference yet: run, look at the pin, then Accept" : "what to expect · 0x41 66 'hi'"}">`) +
      `<button class="small ghost" data-act="remove" title="Remove this check">✕</button><div class="got"></div></div>`).join("") ||
      `<p class="muted">Nothing is checked yet. Add what the pins or an RX FIFO should give: the test then tells you, at each change, whether it still does.</p>`;
    $("check-add").innerHTML = `<option value="">+ Add a check…</option>` +
      checkChoices(state, decoders, devices).map((c, i) => `<option value="${i}">${esc(c.title)}</option>`).join("");
    result();
  }

  $("checks").addEventListener("input", (e) => {
    const row = e.target.closest(".check-row");
    app.state.checks[+row.dataset.i].expect = e.target.value;
    app.edited();
  });
  $("checks").addEventListener("click", (e) => {
    const row = e.target.closest(".check-row");
    const li = e.target.closest("li[data-at]");
    if (li) app.views.scope.at(+li.dataset.at);
    const act = e.target.dataset.act;
    if (!row || !act) return;
    const i = +row.dataset.i;
    if (act === "remove") app.state.checks.splice(i, 1);
    else app.state.checks[i].expect = ran().checks[i].accept;
    showChecks();
    app.update();
  });
  $("check-add").addEventListener("change", (e) => {
    if (!e.target.value) return;
    app.state.checks.push(checkChoices(app.state, decoders, devices)[+e.target.value].check);
    showChecks();
    app.update();
  });

  // ---------------------------------------------------------------- verdict

  /** The verdict bar and the mark of each check, from the last build or run. */
  function result() {
    const r = ran();
    deviceLog();
    for (const row of $("checks").querySelectorAll(".check-row")) {
      const c = r?.checks[+row.dataset.i];
      row.className = `check-row ${c ? (c.ok ? "ok" : "bad") : ""}`;
      row.querySelector(".mark").textContent = c ? (c.ok ? "✓" : "✗") : "·";
      const accept = c && !c.ok && c.accept ? ` <button class="small" data-act="accept" title="Expect what this run got">Accept</button>` : "";
      row.querySelector(".got").innerHTML = !c ? "" : c.rules?.length
        ? `<ul class="rules">${c.rules.map((r) => `<li class="${r.ok ? "ok" : "bad"}"${r.at != null ? ` data-at="${r.at}"` : ""}>` +
          `${r.ok ? "✓" : "✗"} ${esc(r.text)}</li>`).join("")}</ul>`
        : (c.got ? `got <b>${esc(c.got)}</b>` : "") + (c.note ? ` <em>${esc(c.note)}</em>` : "") + accept;
    }
    const el = $("verdict");
    el.classList.toggle("busy", app.status === "building");
    if (app.status === "building") return;
    const { errors, state } = app;
    const tag = (cls, text, attrs = "") => `<button class="tag ${cls}" ${attrs}>${esc(text)}</button>`;
    let html = "", cls = "ok";
    if (app.status === "errors") {
      const sms = [...new Set(errors.map((e) => e.sm))];
      cls = "bad";
      html = tag("bad", `✗ ${errors.length} error${errors.length > 1 ? "s" : ""} in ${sms.map((n) => `SM${n}`).join(", ")}`, `data-sm="${sms[0]}"`) +
        `<span class="muted">not run: the chip and the waveforms are those of the last run</span>`;
    } else if (app.status === "built") {
      html = tag("ok", "✓ builds") + `<span class="muted">not run: Live is off, Run test (Ctrl+Enter)</span>`;
    } else if (r) {
      const sizes = r.programs.map((p, n) => (p ? `SM${n} ${p.words.length} w` : "")).filter(Boolean).join(" · ");
      html = tag("ok", `✓ ${sizes || "nothing to run"}`, `data-tab="chip"`) +
        `<span class="muted">${r.cycles.toLocaleString("en")} cycles · ${formatTime(r.cycles)}</span>`;
      if (r.stopped) {
        cls = "warn";
        html += tag("warn", `stopped at the breakpoint: SM${app.breakpoint[0]} at ${app.breakpoint[1]}, nothing checked`, `data-tab="chip"`);
      } else if (!r.checks.length) {
        html += tag("", "nothing checked: say what to expect", `data-tab="test"`);
      } else {
        if (r.checks.some((c) => !c.ok)) cls = "bad";
        html += r.checks.map((c, i) => tag(c.ok ? "ok" : "bad",
          `${c.ok ? "✓" : "✗"} ${state.checks[i] ? checkTitle(state.checks[i], state, decoders) : c.title}${c.ok || !c.note ? "" : `: ${c.note}`}`,
          (c.path ? `data-tab="chip" data-sm="${state.checks[i]?.sm ?? 0}"` : `data-tab="test"`) +
          ` title="expected ${esc(c.expected)}\ngot ${esc(c.got)}"`)).join("");
      }
    }
    el.className = `verdict ${cls}`;
    el.innerHTML = html;
  }

  $("verdict").addEventListener("click", (e) => {
    const b = e.target.closest(".tag");
    if (b?.dataset.sm) app.select(+b.dataset.sm);
    if (b?.dataset.tab) app.tab(b.dataset.tab);
  });

  return { tryExperiment, show, result };
}
