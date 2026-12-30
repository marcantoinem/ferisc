import { test } from "node:test";
import assert from "node:assert/strict";
import { Remote } from "../../app/lib/remote.js";

const answer = (status, body) => async () => ({ ok: status === 200, status, json: async () => body });

test("probe: a server, a static host, no network", async () => {
  const r = new Remote(answer(200, { cargo: true, state: "ready", rustc: "rustc 1.97.0", sandbox: "bwrap" }));
  assert.equal(await r.probe(), "ready");
  assert.equal(r.ready, true);
  assert.equal(r.sandbox, "bwrap");
  assert.equal(await new Remote(answer(200, { state: "warming" })).probe(), "warming");
  assert.equal(await new Remote(answer(404, "not found")).probe(), "none");
  assert.equal(await new Remote(answer(200, ["a static file"])).probe(), "none");
  assert.equal(await new Remote(async () => { throw new Error("offline"); }).probe(), "none");
  assert.equal(await new Remote(undefined).probe(), "none");
});

test("build sends the state machine and passes the answer on", async () => {
  let sent;
  const r = new Remote(async (url, init) => {
    sent = [url, JSON.parse(init.body)];
    return { ok: true, json: async () => ({ ok: true, words: [1, 2], cargo: true }) };
  }, "http://x");
  const s = { program: "fn tx() {}", call: "tx(8)", clkdiv: 3, pins: { out_base: 8 } };
  assert.deepEqual(await r.build(s), { ok: true, words: [1, 2], cargo: true });
  assert.deepEqual(sent, ["http://x/api/build", { source: "fn tx() {}", call: "tx(8)", clkdiv: 3, pins: { out_base: 8 } }]);
});

test("build turns a failure into an error the editor shows", async () => {
  const r = new Remote(async () => { throw new Error("connection refused"); });
  const a = await r.build({ program: "", call: "x()" });
  assert.equal(a.ok, false);
  assert.match(a.errors[0].message, /build server: connection refused/);
  const bad = new Remote(answer(500, "<html>"));
  assert.match((await bad.build({ program: "", call: "x()" })).errors[0].message, /build server/);
});
