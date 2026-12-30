// The program pane: the four state machines as tabs, and for the selected
// one its language, call, clock divider, pins, source and errors.
import { esc, stepTime } from "../lib/format.js";
import { PIN_FIELDS, blankSm, sourceKey, rustPrograms, smName, switchLang } from "../lib/state.js";
import { ansiToHtml, renderedBody, codeUrl, squiggles, applyFix } from "../lib/diagnostics.js";
import { Editor } from "./editor.js";

const $ = (id) => document.getElementById(id);

export function programView(app) {
  const sm = () => app.state.sms[app.selected];
  const mine = () => app.errors.filter((e) => e.sm === app.selected);

  const editor = new Editor({ text: $("editor"), hl: $("hl"), gutter: $("gutter") }, () => {
    read();
    callList();
    app.edited();
  });

  /** Copies the form of the selected state machine into the state. */
  function read() {
    const s = sm();
    if (!s.used) return;
    s.program = editor.value;
    s.call = $("call").value.trim();
    s.clkdiv = Math.max(0, Math.min(65535, +$("clkdiv").value || 0));
    for (const f of PIN_FIELDS) s.pins[f] = (+$(f).value || 0) & 15;
    s.init = $("init").value.split("\n").map((l) => l.trim()).filter(Boolean);
  }

  /** Shows the selected state machine. */
  function selected() {
    const s = sm();
    $("sm-empty").hidden = s.used;
    $("sm-edit").hidden = !s.used;
    $("empty-name").textContent = `SM${app.selected}`;
    if (s.used) {
      $("call").value = s.call ?? "";
      $("clkdiv").value = s.clkdiv;
      for (const f of PIN_FIELDS) $(f).value = s.pins[f];
      $("init").value = s.init.join("\n");
      for (const b of document.querySelectorAll(".seg [data-lang]")) b.setAttribute("aria-checked", b.dataset.lang === s.lang);
      $("call-wrap").hidden = s.lang !== "rust";
      editor.show(s.program, s.lang);
      $("step-time").textContent = stepTime(s.clkdiv);
      summary();
      callList();
    }
    result();
  }

  function tabs() {
    const failed = new Set(app.errors.map((e) => e.sm));
    $("sm-tabs").innerHTML = app.state.sms.map((s, n) =>
      `<button style="--c:var(--sm${n})" class="${n === app.selected ? "active" : ""} ${s.used ? "" : "unused"}" data-sm="${n}">` +
      `<i></i>SM${n} <span>${esc(smName(s))}</span>` +
      (s.used ? `<em>${s.lang === "rust" ? "rs" : "asm"}</em>` : "") +
      (failed.has(n) ? ` <em class="bad">error</em>` : "") + `</button>`).join("");
  }

  /** The errors of the last build: rustc's own text, with its suggestions as buttons. */
  function result() {
    tabs();
    const others = app.errors.filter((e) => e.sm !== app.selected);
    $("errors").innerHTML = mine().map((e, i) => {
      const where = e.line ? `<span class="where">line ${e.line}${e.column ? `:${e.column}` : ""} · </span>` : "";
      if (!e.rendered) return `<div class="error" data-i="${i}">${where}${esc(e.message)}</div>`;
      const url = codeUrl(e.code);
      const code = e.code ? (url ? `<a href="${url}" target="_blank" rel="noopener">${e.code}</a>` : e.code) : "";
      const body = renderedBody(e.rendered);
      return `<div class="error rustc" data-i="${i}">${where}<b>error${code ? `[${code}]` : ""}: ${esc(e.title)}</b>` +
        (body ? `<pre>${ansiToHtml(body)}</pre>` : "") +
        (e.fixes ?? []).map((f, k) => `<button class="fix" data-fix="${k}">Apply: ${esc(f.label)}</button>`).join("") +
        `</div>`;
    }).join("") +
      (others.length ? `<div class="error other" data-sm="${others[0].sm}">SM${others[0].sm} has ${others.length} error${others.length > 1 ? "s" : ""} too: show</div>` : "");
    editor.mark(squiggles(mine()));
  }

  $("errors").addEventListener("click", (e) => {
    if (e.target.closest("a")) return;
    const d = e.target.closest("div.error");
    if (!d) return;
    if (d.dataset.sm) return app.select(+d.dataset.sm);
    const err = mine()[+d.dataset.i];
    const fix = e.target.closest("button.fix");
    if (fix && err) {
      const { source, at } = applyFix(editor.value, err.fixes[+fix.dataset.fix]);
      return editor.replace(source, at);
    }
    if (err?.line && !getSelection().toString()) editor.goto(err.line, err.column || 1);
  });

  $("sm-tabs").addEventListener("click", (e) => {
    const b = e.target.closest("[data-sm]");
    if (b) app.select(+b.dataset.sm);
  });

  /** A state machine starts or stops being used, or changes language. */
  function changed() {
    selected();
    app.views.test.show();
    app.edited();
  }

  for (const b of document.querySelectorAll(".seg [data-lang]")) {
    b.onclick = () => {
      read();
      const s = sm();
      // Going to assembly keeps the program: the listing of what was built.
      const program = app.programs[app.selected];
      switchLang(s, b.dataset.lang, program && app.loaded[app.selected] === sourceKey(s) ? program.listing : null);
      changed();
    };
  }
  $("use-sm").onclick = () => {
    Object.assign(sm(), blankSm(app.selected), { used: true });
    // Rust needs the build server: without it, start in assembly.
    if (!app.remote.ready) switchLang(sm(), "asm");
    app.views.scope.addRow(400 + app.selected); // its PC
    changed();
    $("editor").focus();
  };
  $("unuse-sm").onclick = () => {
    read();
    sm().used = false;
    changed();
  };

  /** The settings, folded: one line that says them. */
  function summary() {
    const s = sm();
    const p = s.pins;
    $("settings-sum").innerHTML = `<b>Settings</b> <span>CLKDIV ${s.clkdiv} · ${esc(stepTime(s.clkdiv).replace("step = ", "step "))} · ` +
      `OUT ${p.out_base} SET ${p.set_base} SIDE ${p.side_base} IN ${p.in_base} JMP ${p.jmp_pin}` +
      (s.init.length ? ` · ${s.init.length} before start` : "") + `</span>`;
  }

  /** The `#[program]` functions of the source, as suggestions for the call. */
  function callList() {
    if (sm().lang !== "rust") return;
    $("call-list").innerHTML = rustPrograms(editor.value).map((p) =>
      `<option value="${esc(p.name)}(${p.params.map((q) => q.name).join(", ")})">` +
      `${esc(p.params.map((q) => `${q.name}: ${q.type}`).join(", "))}</option>`).join("");
  }

  for (const id of ["call", "clkdiv", ...PIN_FIELDS, "init"]) {
    $(id).addEventListener("input", () => {
      read();
      $("step-time").textContent = stepTime(sm().clkdiv);
      summary();
      tabs();
      app.edited();
    });
  }

  return { read, show: selected, selected, result };
}
