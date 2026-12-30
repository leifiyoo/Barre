# Usage statistics

A Cloudflare Worker that counts how many use Barre. What Barre sends and why is
in the [design](../docs/superpowers/specs/2026-12-29-usage-statistics-design.md).

Test it with `node --test stats/test.mjs`.

## Set it up

1. In the Cloudflare dashboard: Workers & Pages, Create, import this repository.
   Root directory `stats`, deploy command `npx wrangler deploy`.
2. In the Worker: Settings, Variables and Secrets, add the secret `PASSWORD`.
   Use a long one.
3. Set the repository variable `BARRE_STATS_URL` on GitHub to
   `https://barre-stats.<your-subdomain>.workers.dev/ping`. Builds made after
   that ask whether to share.

The numbers are at the root of the same address. Any name, the password above.

The dashboard reads 30 calendar days, 8 weeks and 12 months. Countries, systems
and languages cover the current UTC month. The version table lists up to 100
versions from the most recent reporting day. Older aggregate counts stay in storage.
