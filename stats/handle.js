import { page } from "./page.js";
import { counters, read } from "./ping.js";

const answer = (status, body = null, headers = {}) =>
  new Response(body, { status, headers: { "cache-control": "no-store", ...headers } });

/** Compares without telling by its time how much of the password was right. */
async function same(a, b) {
  const hash = async (text) =>
    new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)));
  const [x, y] = await Promise.all([hash(a), hash(b)]);
  return x.reduce((differs, byte, at) => differs | (byte ^ y[at]), 0) === 0;
}

async function signedIn(request, password) {
  const [scheme, coded] = (request.headers.get("authorization") ?? "").split(" ");
  if (scheme !== "Basic" || !coded) return false;
  let text;
  try {
    text = atob(coded);
  } catch {
    return false;
  }
  // Any name will do.
  return same(text.slice(text.indexOf(":") + 1), password);
}

export async function handle(request, env, stats, now) {
  const url = new URL(request.url);
  const day = now.toISOString().slice(0, 10);
  if (request.method !== "GET") return answer(405);
  // The limit counts both, so that the password cannot be tried fast either.
  const who = request.headers.get("cf-connecting-ip") ?? "";
  if (env.LIMIT && !(await env.LIMIT.limit({ key: who })).success) return answer(429);
  if (url.pathname === "/ping") {
    const ping = read(url.searchParams);
    if (!ping) return answer(400);
    await stats.add(day, counters(ping, request.cf?.country));
    return answer(204);
  }
  if (url.pathname !== "/") return answer(404);
  // Without a password set, nobody sees the numbers.
  if (!env.PASSWORD) return answer(503, "Set the secret PASSWORD for this Worker.");
  if (!(await signedIn(request, env.PASSWORD))) {
    return answer(401, "Password needed.", { "www-authenticate": 'Basic realm="Barre"' });
  }
  return answer(200, page(await stats.all(), day), {
    "content-type": "text/html; charset=utf-8",
    "content-security-policy": "default-src 'none'; style-src 'unsafe-inline'",
  });
}
