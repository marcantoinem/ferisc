// The host console (commands to the chip over SPI, run by the core) and
// the board pads: what a pad reads when the chip does not drive it.
const $ = (id) => document.getElementById(id);

const PAD_LABEL = { high: "pull-up (1)", low: "tied low (0)", wire: "wired to GPIO", bus: "open-drain bus", clock: "square wave" };

export function hostView(app) {
  const { core } = app;

  function log(lines) {
    const el = $("console");
    for (const { text, cls } of lines) {
      const div = document.createElement("div");
      if (cls) div.className = cls;
      div.textContent = text;
      el.append(div);
    }
    while (el.childElementCount > 500) el.firstChild.remove();
    el.scrollTop = el.scrollHeight;
  }

  /** A command typed in the console, or made by a button. */
  function command(text) {
    app.stop();
    log([{ text: `› ${text}`, cls: "in" }]);
    const r = core.call("console", { text, breakpoint: app.breakpoint });
    if (r.clear) $("console").innerHTML = "";
    log(r.lines);
    if (r.stopped) log([{ text: `stopped at the breakpoint: SM${r.stopped[0]} at ${r.stopped[1]}`, cls: "note" }]);
    app.refresh();
  }

  $("tx-push").onclick = () => command(`tx ${$("host-sm").value} ${$("tx-words").value}`);
  $("rx-drain").onclick = () => command(`rx ${$("host-sm").value}`);
  $("tx-words").addEventListener("keydown", (e) => { if (e.key === "Enter") $("tx-push").click(); });

  const history = [];
  let at = 0;
  $("cmd-form").onsubmit = (e) => {
    e.preventDefault();
    const text = $("cmd").value.trim();
    $("cmd").value = "";
    if (!text) return;
    history.push(text);
    at = history.length;
    command(text);
  };
  $("cmd").addEventListener("keydown", (e) => {
    if (e.key === "ArrowUp" && at > 0) $("cmd").value = history[--at];
    else if (e.key === "ArrowDown") $("cmd").value = history[++at] ?? ((at = history.length), "");
    else return;
    e.preventDefault();
  });

  // ---------------------------------------------------------------- pads

  function padArgs(tr) {
    const p = app.state.pads[+tr.dataset.g];
    const num = (key, label, max) =>
      `<label>${label}<input type="number" data-k="${key}" min="0" max="${max}" value="${p[key]}"></label>`;
    tr.querySelector(".arg").innerHTML = p.mode === "wire" ? num("source", "from", 14)
      : p.mode === "bus" ? num("source", "bus", 15)
        : p.mode === "clock" ? num("half", "half", 1e6) + num("phase", "delay", 1e6) : "";
  }

  function show() {
    $("console").innerHTML = "";
    log([{ text: `${app.example.title}: type help for the commands`, cls: "note" }]);
    $("pads").innerHTML = [...Array(13)].map((_, g) => {
      const p = app.state.pads[g];
      return `<tr data-g="${g}"><td>GPIO ${g} <small>${g < 8 ? `uio${g}` : `ui${g - 5}`}</small></td>` +
        `<td><select aria-label="GPIO ${g}">${Object.entries(PAD_LABEL).map(([m, l]) =>
          `<option value="${m}" ${m === p.mode ? "selected" : ""}>${l}</option>`).join("")}</select></td><td class="arg"></td></tr>`;
    }).join("");
    for (const tr of $("pads").querySelectorAll("tr")) padArgs(tr);
  }

  $("pads").addEventListener("change", (e) => {
    const tr = e.target.closest("tr");
    const g = +tr.dataset.g;
    const p = app.state.pads[g];
    if (e.target.tagName === "SELECT") {
      p.mode = e.target.value;
      padArgs(tr);
    } else {
      p[e.target.dataset.k] = +e.target.value || 0;
    }
    app.chip.setPad(g, p.mode, p.source, p.half, p.phase); // now, and at each test
    app.edited();
    app.refresh();
  });

  return { show, log, selected: () => { $("host-sm").value = app.selected; } };
}
