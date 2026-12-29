/** The sums, in the SQLite of a Durable Object. */
export class Counters {
  constructor(sql) {
    this.sql = sql;
    sql.exec(
      `CREATE TABLE IF NOT EXISTS counter (
         day TEXT NOT NULL, kind TEXT NOT NULL, value TEXT NOT NULL, n INTEGER NOT NULL,
         PRIMARY KEY (day, kind, value))`,
    );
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

  all() {
    return this.sql.exec("SELECT day, kind, value, n FROM counter").toArray();
  }
}
