// The page with the numbers.

const escape = (text) =>
  String(text).replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);

const names = (code, type) => {
  try {
    return new Intl.DisplayNames(["en"], { type }).of(code) ?? code;
  } catch {
    return code;
  }
};

function table(title, rows) {
  const body = rows.length
    ? rows.map(([a, b]) => `<tr><td>${escape(a)}</td><td>${escape(b)}</td></tr>`).join("")
    : `<tr><td>Nothing yet</td><td></td></tr>`;
  return `<section><h2>${escape(title)}</h2><table>${body}</table></section>`;
}

/** The Monday of the week that `day` is in. */
const monday = (day) => {
  const date = new Date(`${day}T00:00:00Z`);
  date.setUTCDate(date.getUTCDate() - ((date.getUTCDay() + 6) % 7));
  return date.toISOString().slice(0, 10);
};

function summed(rows, key) {
  const sums = new Map();
  for (const row of rows) sums.set(key(row), (sums.get(key(row)) ?? 0) + row.n);
  return [...sums];
}

const newest = (pairs, most) => pairs.sort(([a], [b]) => b.localeCompare(a)).slice(0, most);
const largest = (pairs) => pairs.sort(([, a], [, b]) => b - a);

/** `rows` are all counters: day, kind, value, n. */
export function page(rows, today) {
  const of = (kind) => rows.filter((row) => row.kind === kind);
  const month = today.slice(0, 7);
  const thisMonth = (kind) => of(kind).filter((row) => row.day.startsWith(month));
  const lastDay = of("version").map((row) => row.day).sort().at(-1);
  const shares = (kind, label) =>
    largest(summed(thisMonth(kind), (row) => label(row.value)));
  const sections = [
    table("Per month", newest(summed(of("month"), (row) => row.day.slice(0, 7)), 12)),
    table("Per week (from Monday)", newest(summed(of("week"), (row) => monday(row.day)), 8)),
    table("Per day", newest(summed(of("day"), (row) => row.day), 30)),
    table("New per month", newest(summed(of("first"), (row) => row.day.slice(0, 7)), 12)),
    table("Countries this month", shares("country", (c) => (c === "??" ? "Unknown" : names(c, "region")))),
    table("Systems this month", shares("system", (s) => s)),
    table("Languages this month", shares("language", (l) => names(l, "language"))),
    table(
      `Versions on ${lastDay ?? today} (top 100)`,
      largest(summed(of("version").filter((row) => row.day === lastDay), (row) => row.value)),
    ),
  ];
  return `<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Barre statistics</title>
<style>
  :root { color-scheme: light dark }
  body { font: 16px system-ui, sans-serif; margin: 24px auto; max-width: 420px; padding: 0 16px }
  table { width: 100%; border-collapse: collapse }
  td { padding: 6px 0; border-top: 1px solid #8884 }
  td + td { text-align: right; font-variant-numeric: tabular-nums }
  h2 { font-size: 16px; margin-top: 32px }
</style>
<h1>Barre statistics</h1>
<p>Only people who said yes. Days are in UTC.</p>
${sections.join("")}
</html>`;
}
