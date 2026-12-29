import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";
import { Counters } from "./counters.js";
import { handle } from "./handle.js";

/** As much of the SQL storage of a Durable Object as the counters use. */
function sql() {
  const db = new DatabaseSync(":memory:");
  return {
    exec(text, ...values) {
      const rows = db.prepare(text).all(...values);
      return { toArray: () => rows };
    },
  };
}

const env = { PASSWORD: "long secret" };
const now = new Date("2026-12-29T12:00:00Z");
const good = "v=0.1.0-beta.11&os=macos&lang=de&first=1&week=1&month=1";

function ask(stats, path, { country = "DE", headers = {}, method = "GET" } = {}) {
  const request = new Request(`https://stats.example${path}`, { headers, method });
  Object.defineProperty(request, "cf", { value: { country } });
  return handle(request, env, stats, now);
}

const basic = (password) => ({ authorization: `Basic ${btoa(`x:${password}`)}` });

test("a ping adds to sums and nothing else", async () => {
  const stats = new Counters(sql());
  assert.equal((await ask(stats, `/ping?${good}`)).status, 204);
  assert.equal((await ask(stats, `/ping?${good}`, { country: "AT" })).status, 204);
  const rows = stats.all();
  const n = (kind, value = "") => rows.find((r) => r.kind === kind && r.value === value)?.n;
  assert.equal(n("day"), 2);
  assert.equal(n("first"), 2);
  assert.equal(n("country", "AT"), 1);
  assert.equal(n("system", "macos"), 2);
  assert.ok(rows.every((row) => Object.keys(row).join() === "day,kind,value,n"));
});

test("anything that Barre does not send is refused", async () => {
  const stats = new Counters(sql());
  for (const bad of [
    "",
    `${good}&mail=a@b.example`,
    good.replace("os=macos", "os=<script>"),
    good.replace("v=0.1.0-beta.11", `v=${"1".repeat(500)}`),
    good.replace("first=1", "first=2"),
    good.replace("lang=de", "os=linux"),
  ]) {
    assert.equal((await ask(stats, `/ping?${bad}`)).status, 400, bad);
  }
  assert.equal((await ask(stats, `/ping?${good}`, { method: "POST" })).status, 405);
  assert.deepEqual(stats.all(), []);
});

test("the numbers need the password", async () => {
  const stats = new Counters(sql());
  await ask(stats, `/ping?${good}`, { country: "<b>" });
  assert.equal((await ask(stats, "/")).status, 401);
  assert.equal((await ask(stats, "/", { headers: basic("wrong") })).status, 401);
  assert.equal((await ask(stats, "/", { headers: { authorization: "Basic %%" } })).status, 401);
  const seen = await ask(stats, "/", { headers: basic("long secret") });
  assert.equal(seen.status, 200);
  const html = await seen.text();
  assert.match(html, /Unknown/);
  assert.doesNotMatch(html, /<b>/);
});

test("too many requests from one address are turned away", async () => {
  const limited = { ...env, LIMIT: { limit: async () => ({ success: false }) } };
  const request = new Request(`https://stats.example/ping?${good}`);
  assert.equal((await handle(request, limited, new Counters(sql()), now)).status, 429);
});
