// The inputs of a decoder or a device, from its entry in the core's
// catalog: {type, name, params: [{key, label, kind, value}]}. Kinds: "row"
// (a one-bit trace row), "pin" (a GPIO the chip reads), "num", "text", or
// a list of choices.
import { esc } from "../lib/format.js";
import { SIGNALS } from "../lib/signals.js";

const ROWS = SIGNALS.filter((s) => s.width === 1).map((s) => [s.id, s.label]);
const PINS = [...Array(13)].map((_, g) => [g, g < 8 ? `GPIO ${g} (uio${g})` : `GPIO ${g} in (ui${g - 5})`]);

const select = (key, options, value) => `<select data-k="${key}">` +
  options.map(([v, label]) => `<option value="${esc(v)}" ${String(v) === String(value) ? "selected" : ""}>${esc(label)}</option>`).join("") + `</select>`;

/** The labelled inputs of setup `p`; each carries its parameter in data-k. */
export function fields(entry, p) {
  return entry.params.map((q) => {
    const v = p[q.key];
    const input = q.kind === "row" ? select(q.key, [...(q.optional ? [[-1, "none"]] : []), ...ROWS], v)
      : q.kind === "pin" ? select(q.key, PINS, v)
        : Array.isArray(q.kind) ? select(q.key, q.kind.map((c) => [c, c]), v)
          : q.kind === "text" ? `<input class="text" data-k="${q.key}" value="${esc(v)}" spellcheck="false">`
            : `<input type="number" min="0" data-k="${q.key}" value="${esc(v)}">`;
    return `<label>${esc(q.label)}${input}</label>`;
  }).join("");
}

/** Stores the edited input `el` into setup `p`; false when `el` is not one of its parameters. */
export function readField(entry, p, el) {
  const q = entry.params.find((q) => q.key === el.dataset.k);
  if (!q) return false;
  p[q.key] = q.kind === "text" || Array.isArray(q.kind) ? el.value : +el.value;
  return true;
}

/** The name of a setup with the row or pin it listens to: `UART GPIO 8`. */
export function title(entry, p) {
  const q = entry.params.find((q) => q.kind === "row" || q.kind === "pin");
  const where = q?.kind === "row" ? ROWS.find(([id]) => id === p[q.key])?.[1].replace(/^GPIO /, "") : q ? p[q.key] : "";
  return `${entry.name} ${where ?? ""}`.trim();
}
