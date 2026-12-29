# Usage statistics

The maker wants to know how many people use Barre, from which countries, and on
which systems. Without knowing who they are.

## Choices

- Opt-in. Barre asks once. Nothing is sent without a yes. A switch under
  Privacy takes it back.
- No ID, not even a random one. Barre remembers the day it last sent and says
  whether this is its first time ever, this week and this month. Summing these
  counts people.
- At most once a day: version, system, language of Barre and those three flags.
- One GET to a Cloudflare Worker of our own, in `stats/`. It adds to counters
  and keeps no request. The country comes from Cloudflare; the address is not
  stored and logging is off.
- A build knows the address from `BARRE_STATS_URL`. Without it, as in forks and
  builds from source, Barre neither asks nor shows the switch.
- The numbers are on one page of the Worker behind a password.

## Limits

Only people who say yes are counted. The code is public and there is no ID, so
made-up numbers cannot be ruled out. The Worker makes them slow and dull:

- Only Barre's six fields, known languages and systems, flags that fit.
- Only the user agent Barre, no browser headers. A web page cannot make its
  visitors report. A script can still copy this.
- Five reports a minute and network (IPv4 address or IPv6 /64), and five tries
  a minute at the password.

Read the numbers as an estimate.
