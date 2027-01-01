// Counts how many use Barre. It keeps sums and nothing about a request: no address,
// no time of day, no identifier.

import { DurableObject } from "cloudflare:workers";
import { handle } from "./handle.js";
import { Counters } from "./counters.js";

export class Stats extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    this.counters = new Counters(ctx.storage.sql);
  }

  add(day, pairs) {
    this.counters.add(day, pairs);
  }

  dashboard(day) {
    return this.counters.dashboard(day);
  }
}

export default {
  fetch(request, env) {
    const stats = env.STATS.get(env.STATS.idFromName("barre"));
    return handle(request, env, stats, new Date());
  },
};
