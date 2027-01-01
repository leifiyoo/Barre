// Runs on the page for wrong addresses, which is one file for all languages. WORDS and BASE come
// from build.mjs. `/DE/` leads to `/de/`: all addresses are in small letters.
const inside = location.pathname.slice(BASE.length)
if (inside !== inside.toLowerCase()) location.replace(BASE + inside.toLowerCase())
const asked = inside.split('/')[0].toLowerCase()
const code = Object.hasOwn(paths, asked) ? asked : pick()
const [lang, dir, title, guides, privacy] = WORDS[code]
const front = BASE + paths[code]
Object.assign(document.documentElement, { lang, dir })
document.title = `${title} | Barre`
document.querySelector('h1').textContent = title
for (const [link, to, words] of [['.brand', ''], ['nav a', 'guides/', guides], ['nav a + a', 'privacy/', privacy], ['.links a', ''], ['.links a + a', 'guides/', guides]]) {
  const a = document.querySelector(link)
  a.href = front + to
  if (words) a.textContent = words
}
