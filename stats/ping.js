// What Barre may tell. Anything else is refused, so that nothing more can be stored.

const SYSTEMS = ["windows", "macos", "linux"];
// The languages Barre speaks. A test compares them with the app's.
export const LANGUAGES = [
  "de", "en", "es", "fr", "hi", "id", "it", "ja", "ko",
  "nl", "pl", "pt", "ru", "sv", "tr", "uk", "zh-Hans", "zh-Hant",
];
const only = (values) => new RegExp(`^(${values.join("|")})$`);
const FIELDS = {
  v: /^\d{1,2}\.\d{1,2}\.\d{1,2}(-beta\.\d{1,2})?$/,
  os: only(SYSTEMS),
  lang: only(LANGUAGES),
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
  // The first report ever also begins a week and a month.
  if (ping.first === "1" && (ping.week !== "1" || ping.month !== "1")) return null;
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
