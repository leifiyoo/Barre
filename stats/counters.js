/** The sums, in the SQLite of a Durable Object. */
export class Counters {
  constructor(sql) {
    this.sql = sql;
    sql.exec(
      `CREATE TABLE IF NOT EXISTS counter (
         day TEXT NOT NULL, kind TEXT NOT NULL, value TEXT NOT NULL, n INTEGER NOT NULL,
         PRIMARY KEY (day, kind, value))`,
    );
    sql.exec("CREATE INDEX IF NOT EXISTS counter_kind_day ON counter (kind, day)");
  }

  add(day, pairs) {
    for (const [kind, value] of pairs) {
      this.sql.exec(
        `INSERT INTO counter (day, kind, value, n) VALUES (?, ?, ?, 1)
         ON CONFLICT (day, kind, value) DO UPDATE SET n = n + 1`,
        day,
        kind,
        value,
      );
    }
  }

  // Only return the ranges the dashboard draws. Past months keep their sums
  // on disk; their individual countries, languages and versions need not cross RPC.
  dashboard(day) {
    const rows = (query, ...values) => this.sql.exec(query, ...values).toArray();
    const since = (kind, boundary) => rows(
      `SELECT day, kind, value, n FROM counter WHERE kind = ? AND day BETWEEN ${boundary} AND ?`,
      kind, day, day,
    );
    return [
      ...since("day", "date(?, '-29 days')"),
      ...since("week", "date(?, '-6 days', 'weekday 1', '-49 days')"),
      ...["month", "first"].flatMap((kind) => since(kind, "date(?, 'start of month', '-11 months')")),
      ...["country", "language", "system"].flatMap((kind) => since(kind, "date(?, 'start of month')")),
      ...rows(
        `SELECT day, kind, value, n FROM counter WHERE kind = 'version'
         AND day = (SELECT MAX(day) FROM counter WHERE kind = 'version' AND day <= ?)
         ORDER BY n DESC, value LIMIT 100`, day,
      ),
    ];
  }
}
