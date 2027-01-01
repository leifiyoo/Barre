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
    const bytes = Uint8Array.from(atob(coded), (byte) => byte.charCodeAt(0));
    text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } catch {
    return false;
  }
  // Any name will do.
  const colon = text.indexOf(":");
  return colon >= 0 && same(text.slice(colon + 1), password);
}

/** One home or office: IPv6 hands each of them a whole /64 to change addresses in. */
export function network(address) {
  if (!address.includes(":")) return address;
  const [head, tail] = address.split("::");
  const groups = head ? head.split(":") : [];
  if (tail !== undefined) {
    const last = tail ? tail.split(":") : [];
    while (groups.length + last.length < 8) groups.push("0");
    groups.push(...last);
  }
  return groups.slice(0, 4).map((group) => group.toLowerCase().replace(/^0+(?=.)/, "")).join(":");
}

/** Whether this can be Barre, and not a web page that makes its visitors report. */
function fromBarre(headers) {
  return headers.get("user-agent") === "Barre" && !headers.has("origin") && !headers.has("sec-fetch-site");
}

async function within(limit, key) {
  return !limit || (await limit.limit({ key })).success;
}

export async function handle(request, env, stats, now) {
  const url = new URL(request.url);
  const day = now.toISOString().slice(0, 10);
  if (request.method !== "GET") return answer(405);
  const who = network(request.headers.get("cf-connecting-ip") ?? "");
  if (url.pathname === "/ping") {
    if (!(await within(env.LIMIT, who))) return answer(429);
    if (!fromBarre(request.headers)) return answer(403);
    const ping = read(url.searchParams);
    if (!ping) return answer(400);
    await stats.add(day, counters(ping, request.cf?.country));
    return answer(204);
  }
  if (url.pathname !== "/") return answer(404);
  // Its own limit, so that the password cannot be tried fast.
  if (!(await within(env.LOGIN, who))) return answer(429);
  // Without a password set, nobody sees the numbers.
  if (!env.PASSWORD) return answer(503, "Set the secret PASSWORD for this Worker.");
  if (!(await signedIn(request, env.PASSWORD))) {
    return answer(401, "Password needed.", { "www-authenticate": 'Basic realm="Barre", charset="UTF-8"' });
  }
  return answer(200, page(await stats.dashboard(day), day), {
    "content-type": "text/html; charset=utf-8",
    "content-security-policy": "default-src 'none'; style-src 'unsafe-inline'",
  });
}
