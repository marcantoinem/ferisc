// The build server (web/server), when the page comes from one: it builds
// Rust programs with the real cargo and rustc, so every Rust feature works
// and errors are rustc's. Without it (a static host, the server still
// warming up, or turned off), only unchanged Rust examples load.
// No DOM: tested in Node with a fake fetch (web/test/unit/remote.test.mjs)
// and against a server (web/test/server.test.mjs).

export class Remote {
  /** `fetch` as the page's; `base` the server's address ("" = this page's). */
  constructor(fetchFn = globalThis.fetch?.bind(globalThis), base = "") {
    this.fetch = fetchFn;
    this.base = base;
    this.state = "none"; // none | warming | ready | failed
    this.rustc = "";
    this.sandbox = "";
  }

  get ready() {
    return this.state === "ready";
  }

  /** Asks /api/info; anything but a server's answer means none. */
  async probe(timeout = 2000) {
    if (!this.fetch) return this.state;
    try {
      const ctl = new AbortController();
      const timer = setTimeout(() => ctl.abort(), timeout);
      const r = await this.fetch(`${this.base}/api/info`, { signal: ctl.signal });
      clearTimeout(timer);
      const info = r.ok ? await r.json() : null;
      if (!info || typeof info.state !== "string") {
        this.state = "none";
      } else {
        this.state = info.state;
        this.rustc = info.rustc ?? "";
        this.sandbox = info.sandbox ?? "";
        this.error = info.error ?? "";
      }
    } catch {
      this.state = "none";
    }
    return this.state;
  }

  /**
   * Builds a state machine's Rust program ({program, call, clkdiv, pins});
   * answers like the core's `assemble`: {ok, words, ...} or {ok: false,
   * errors}, with `offline` when the server did not answer.
   */
  async build(s) {
    try {
      const r = await this.fetch(`${this.base}/api/build`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ source: s.program, call: s.call ?? "", clkdiv: s.clkdiv ?? 0, pins: s.pins ?? {} }),
      });
      const answer = await r.json();
      if (typeof answer?.ok !== "boolean") throw new Error("unexpected answer");
      return answer;
    } catch (e) {
      return { ok: false, offline: true, errors: [{ line: 0, column: 0, message: `build server: ${e.message}` }] };
    }
  }
}
