// What Barre may tell. Anything else is refused, so that nothing more can be stored.

const SYSTEMS = ["windows", "macos", "linux"];
const FIELDS = {
  v: /^\d{1,3}\.\d{1,3}\.\d{1,3}(-beta\.\d{1,3})?$/,
  os: new RegExp(`^(${SYSTEMS.join("|")})$`),
  lang: /^[a-z]{2}(-[A-Za-z]{2,4})?$/,
  first: /^[01]$/,
  week: /^[01]$/,
  month: /^[01]$/,
};

/** The fields of a ping, or null if it is not exactly what Barre sends. */
export function read(params) {
  if ([...params.keys()].length !== Object.keys(FIELDS).length) return null;
  const ping = {};
  for (const [name, form] of Object.entries(FIELDS)) {
    const value = params.get(name);
    if (value === null || !form.test(value)) return null;
    ping[name] = value;
  }
  return ping;
}

/** The counters that a ping adds one to, as pairs of kind and value. */
export function counters(ping, country) {
  const land = /^[A-Z]{2}$/.test(country ?? "") ? country : "??";
  const add = [["day", ""], ["version", ping.v]];
  if (ping.first === "1") add.push(["first", ""]);
  if (ping.week === "1") add.push(["week", ""]);
  // Once a month for each person, so that the shares are of people, not of starts.
  if (ping.month === "1") {
    add.push(["month", ""], ["country", land], ["system", ping.os], ["language", ping.lang]);
  }
  return add;
}
