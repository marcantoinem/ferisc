// The simulator page. The logic is the core's (web/core, Rust): this file
// keeps what the page edits (lib/state.js), reruns the test when it
// changes, and runs the clock. Each part of the page is a view in ui/:
// a function that wires its elements and returns the hooks it needs among
//   show()      a new example is on screen
//   selected()  another state machine is selected
//   result()    a build or a test run ended
//   refresh()   the chip moved
// Checked in a browser by web/test/e2e.test.mjs.
import createChip from "./chip.js";
import { loadFerisc } from "./ferisc.js";
import { esc, formatTime } from "./lib/format.js";
import { fromExample, runConfig, prebuilt, sourceKey, Store } from "./lib/state.js";
import { Remote } from "./lib/remote.js";
import { encodeState, readLink } from "./lib/share.js";
import { programView } from "./ui/program.js";
import { testView } from "./ui/test.js";
import { chipView } from "./ui/chip.js";
import { hostView } from "./ui/host.js";
import { scopeView } from "./ui/scope.js";
import { tour } from "./ui/tour.js";
import { welcome } from "./ui/welcome.js";

const $ = (id) => document.getElementById(id);
const TRACE_CYCLES = 1 << 21;
const LIVE_DELAY = 500; // ms without an edit before the test runs again

const { chip, core } = await loadFerisc(createChip, async (name) =>
  new Uint8Array(await (await fetch(name)).arrayBuffer()));

/** What the views share. */
const app = {
  chip, core,
  catalog: core.call("catalog"), // decoders, devices, console help
  examples: core.call("examples"),
  remote: new Remote(),
  store: new Store(globalThis.localStorage),
  state: null, // lib/state.js: the example being edited
  selected: 0, // the state machine in the program pane
  breakpoint: null, // [sm, address]
  programs: [null, null, null, null], // what the chip runs, from the last test
  loaded: ["", "", "", ""], // sourceKey of each
  errors: [], // [{sm, line, column, message}] of the last build
  result: null, // the last test: the core's `run` answer
  status: "", // "building", "errors", "built" (not run), "ran"
  updates: 0, // builds and runs ended, for the tests to wait on
  get example() {
    return this.examples.find((e) => e.id === this.state.example);
  },
  /** The person changed the state: kept, and the test runs again when live. */
  edited() {
    this.store.put(this.state);
    // A shared link says what it was shared as, not the edits since.
    if (location.hash) history.replaceState(null, "", location.href.split("#")[0]);
    clearTimeout(timer);
    timer = setTimeout(update, LIVE_DELAY);
  },
  select(n) {
    views.program.read();
    this.selected = n;
    each("selected");
    this.refresh();
  },
  refresh() {
    // Time counts from where the test's programs start, as in the waveforms.
    const c = chip.cycle() - (this.result?.start ?? 0);
    $("time").textContent = formatTime(c);
    $("cycles").textContent = `cycle ${c.toLocaleString("en")}`;
    each("refresh");
  },
  /** Shows a tab of the dock: test, chip, host or board. */
  tab(name) {
    for (const b of $("dock-tabs").children) b.setAttribute("aria-selected", b.dataset.tab === name);
    for (const p of document.querySelectorAll("[data-panel]")) p.hidden = p.dataset.panel !== name;
    this.refresh();
  },
  log: (lines) => views.host.log(lines),
  stop,
  update,
};

const views = {
  program: programView(app),
  test: testView(app),
  chip: chipView(app),
  host: hostView(app),
  scope: scopeView(app, TRACE_CYCLES),
};
app.views = views;
const each = (hook, ...args) => Object.values(views).forEach((v) => v[hook]?.(...args));

// ---------------------------------------------------------------- build and test

const builds = new Map(); // sourceKey → what building it gave
let timer = 0;
let latest = 0; // an update still waiting for the server gives up when a newer one starts

/** The program of a state machine: assembly here, Rust with cargo on the server. */
async function build(s) {
  const key = sourceKey(s);
  if (builds.has(key)) return builds.get(key);
  let built;
  if (s.lang !== "rust") built = core.call("assemble", { sm: s });
  else built = prebuilt(s, app.example);
  if (!built) {
    if (!app.remote.ready) return { ok: false, errors: [{ line: 0, column: 0, message: app.catalog.no_server }] };
    built = await app.remote.build(s);
    if (built.offline) return built;
  }
  if (builds.size > 300) builds.clear();
  builds.set(key, built);
  return built;
}

/**
 * Builds every program and shows the errors; then, when live or `force`d,
 * runs the test: reset, load, stimulus, run, checks.
 */
async function update(force = false) {
  clearTimeout(timer);
  views.program.read();
  app.store.put(app.state);
  const gen = ++latest;
  const used = app.state.sms.filter((s) => s.used);
  app.status = "building";
  views.test.result();
  const built = await Promise.all(used.map(build));
  if (gen !== latest) return;
  app.errors = built.flatMap((b, i) => (b.ok ? [] : b.errors.map((e) => ({ sm: used[i].sm, ...e }))));
  app.status = app.errors.length ? "errors" : "built";
  if (!app.errors.length && (force === true || $("live").checked)) {
    stop();
    const t0 = performance.now();
    const config = runConfig(app.state, app.example, { built: (s) => built[used.indexOf(s)], trace: TRACE_CYCLES, breakpoint: app.breakpoint });
    const r = core.call("run", { config });
    app.errors = r.errors; // the start-up instructions are assembled by the run
    app.status = r.errors.length ? "errors" : "ran";
    if (!r.errors.length) {
      app.result = { ...r, ms: Math.round(performance.now() - t0) };
      app.programs = r.programs;
      app.loaded = app.state.sms.map((s) => (s.used ? sourceKey(s) : ""));
      if (r.stopped) stoppedAt(app.breakpoint);
    }
  }
  each("result");
  app.refresh();
  app.updates++;
}

/** Shows example `id`: as edited last here, as it ships when `fresh`, or as `given`. */
function pick(id, fresh = false, given = null) {
  const ex = app.examples.find((e) => e.id === id) ?? app.examples[0];
  app.state = given ?? (fresh ? null : app.store.get(ex.id)) ?? fromExample(ex);
  app.selected = Math.max(0, app.state.sms.findIndex((s) => s.used));
  app.breakpoint = null;
  app.result = null;
  app.errors = [];
  $("example").value = ex.id;
  $("example-title").textContent = ex.title;
  $("about-example").textContent = ex.about;
  $("about-example").classList.remove("open");
  requestAnimationFrame(() => ($("about-more").hidden = $("about-example").scrollHeight <= $("about-example").clientHeight + 2));
  each("show");
  each("selected");
  return update(true);
}

// ---------------------------------------------------------------- the clock after the test

let running = false;

function stop() {
  running = false;
  $("run").classList.remove("on");
  $("run").querySelector("span").textContent = "Run on";
}

function stoppedAt(bp) {
  stop();
  app.log([{ text: `stopped at the breakpoint: SM${bp[0]} at ${bp[1]}, cycle ${chip.cycle()}`, cls: "note" }]);
  if (bp[0] !== app.selected) app.select(bp[0]);
  app.tab("chip");
}

/** Runs `cycles` cycles, to the breakpoint at most. */
function run(cycles) {
  if (chip.run(cycles, app.breakpoint) < cycles) stoppedAt(app.breakpoint);
}

function frame() {
  if (!running) return;
  const speed = +$("speed").value;
  const t0 = performance.now();
  if (speed) run(speed);
  else while (running && performance.now() - t0 < 14) run(5000);
  app.refresh();
  if (running) requestAnimationFrame(frame);
}

$("run").onclick = () => {
  if (running) return stop();
  running = true;
  $("run").classList.add("on");
  $("run").querySelector("span").textContent = "Pause";
  views.scope.follow(true);
  requestAnimationFrame(frame);
};
$("step-cycle").onclick = () => { stop(); chip.run(1); app.refresh(); };
$("step-instr").onclick = () => {
  stop();
  if (chip.run(1_000_000, app.breakpoint, app.selected) === 1_000_000) {
    app.log([{ text: `SM${app.selected} did not move in 1,000,000 cycles`, cls: "bad" }]);
  }
  app.refresh();
};
$("run-n-go").onclick = () => { stop(); run(Math.max(1, +$("run-n").value || 1)); app.refresh(); };
$("run-test").onclick = () => update(true);
$("live").onchange = () => $("live").checked && update();
$("help").onclick = () => $("about").showModal();
$("about-more").onclick = () => {
  $("about-example").classList.add("open");
  $("about-more").hidden = true;
};
// The line between the waveforms and the panels: drag to share the room.
{
  const bench = document.querySelector(".bench");
  const setDock = (px) => bench.style.setProperty("--dock-h", `${Math.round(Math.max(160, Math.min(bench.clientHeight - 170, px)))}px`);
  try { const h = +localStorage.getItem("ferisc-dock-h"); if (h) setDock(h); } catch { /* none kept */ }
  $("split").addEventListener("pointerdown", (e) => {
    e.preventDefault();
    $("split").setPointerCapture(e.pointerId);
    const move = (m) => setDock(bench.getBoundingClientRect().bottom - m.clientY);
    const up = () => {
      $("split").removeEventListener("pointermove", move);
      try { localStorage.setItem("ferisc-dock-h", parseInt(bench.style.getPropertyValue("--dock-h"))); } catch { /* private */ }
    };
    $("split").addEventListener("pointermove", move);
    $("split").addEventListener("pointerup", up, { once: true });
  });
}
$("dock-tabs").onclick = (e) => e.target.dataset.tab && app.tab(e.target.dataset.tab);

document.addEventListener("keydown", (e) => {
  if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    return update(true);
  }
  if (/INPUT|TEXTAREA|SELECT/.test(document.activeElement.tagName) || e.ctrlKey || e.metaKey || e.altKey) return;
  const keys = { " ": "run", ArrowRight: "step-cycle", s: "step-instr", S: "step-instr" };
  if (keys[e.key]) {
    e.preventDefault();
    $(keys[e.key]).click();
  } else if (e.key === "?") {
    $("about").showModal();
  }
});

// ---------------------------------------------------------------- build server

/** The build server's state, in the top bar. */
function showBuilder() {
  const { remote } = app;
  const b = $("builder");
  b.className = "builder " + (remote.ready ? "cargo" : remote.state === "warming" ? "warming" : "off");
  b.querySelector("span").textContent = remote.ready ? "cargo"
    : remote.state === "warming" ? "cargo starting…" : "no server";
  b.title = remote.ready ? `Rust programs build with the server's cargo (${remote.rustc}, sandbox: ${remote.sandbox}), as you type.`
    : remote.state === "warming" ? "The server is getting cargo ready."
      : remote.state === "failed" ? `The server cannot build: ${remote.error}`
        : "No build server: the Rust examples load as they are; to edit Rust, open the page from web/server, or switch to assembly.";
}

async function watchServer() {
  // A server on its first start vendors and builds its dependencies:
  // check again until it is ready.
  for (let wait = 3000; app.remote.state === "warming"; wait = Math.min(wait * 1.5, 30000)) {
    await new Promise((r) => setTimeout(r, wait));
    await app.remote.probe();
    showBuilder();
  }
  if (app.remote.ready && app.errors.length) update();
}

// ---------------------------------------------------------------- start

await app.remote.probe();
showBuilder();
watchServer();

$("example").innerHTML = app.examples.map((e) => `<option value="${e.id}">${esc(e.title)}</option>`).join("") +
  `<option value="__reset">↺ Reset this example to its original code and test</option>`;
$("example").onchange = () => {
  if ($("example").value === "__reset") pick(app.state.example, true);
  else pick($("example").value);
};
// ---------------------------------------------------------------- links

/**
 * Opens what a link asks for: `#s=` an edited example, `#example=` one as
 * it ships (`&try=n`: then its experiment n).
 */
async function openLink() {
  const link = await readLink(location.hash);
  if (!link) return false;
  if (link.state) await pick(link.state.example, false, link.state);
  else await pick(link.example, true);
  if (link.try != null) await views.test.tryExperiment(link.try);
  return true;
}

$("share").onclick = async () => {
  views.program.read();
  const url = `${location.href.split("#")[0]}#s=${await encodeState(app.state)}`;
  history.replaceState(null, "", url);
  let copied = false;
  try {
    await navigator.clipboard.writeText(url);
    copied = true;
  } catch { /* no clipboard here: the address bar has the link */ }
  const b = $("share");
  b.textContent = copied ? "Link copied" : "Link in the address bar";
  setTimeout(() => (b.textContent = "Share"), 2500);
};
addEventListener("hashchange", async () => {
  if (await openLink()) return;
  if (location.hash === "#tour") app.tour.start();
  if (location.hash === "#start") app.welcome.open();
});

app.tab("test");
const linked = await openLink();
if (!linked) await pick(app.store.last() ?? app.examples[0].id);
app.tour = tour(app);
app.welcome = welcome(app);
$("home").onclick = () => app.welcome.open();
$("about").addEventListener("close", () => $("about").returnValue === "tour" && app.tour.start());
app.tour.maybe();
app.welcome.maybe(linked);

// For the console of the browser and the end-to-end test.
globalThis.ferisc = app;
document.body.dataset.ready = "true";
