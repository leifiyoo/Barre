// Builds the website into dist/. SITE_URL is where it will live, with a slash at the end.
import { createHash } from 'node:crypto'
import { cp, mkdir, readFile, rm, writeFile } from 'node:fs/promises'
import { GUIDES, guide, guideHead, guides, trail } from './src/guides.mjs'
import { home, program } from './src/home.mjs'
import { layout, moved } from './src/page.mjs'
import { privacy, privacyHead } from './src/privacy.mjs'
import { EN, LANGUAGES } from './src/words.mjs'

const here = (path) => new URL(path, import.meta.url)
const read = (path) => readFile(here(path), 'utf8')

const [css, silk, pick, wrong, release] = await Promise.all([read('src/style.css'), read('src/silk.js'), read('src/language.js'), read('src/missing.js'), read('release.json').then(JSON.parse)])
const site = {
  url: (process.env.SITE_URL ?? 'https://leifiyoo.github.io/Barre/').replace(/\/*$/, '/'),
  stamp: createHash('sha256').update(css + silk).digest('hex').slice(0, 8),
}
const pages = []

/** Writes the page `name` in the language of `words`, with links to the same page in all others. */
async function write(name, words, head, main) {
  const path = words.path + name
  const root = '../'.repeat(path.split('/').length - 1)
  const alternates = [...LANGUAGES.map((other) => [other.code, other.path + name]), ['x-default', EN.path + name]]
  await mkdir(here(`dist/${path}`), { recursive: true })
  await writeFile(here(`dist/${path}index.html`), layout({ path, root, alternates, ...head }, words, main(root), site))
  if (head.index !== false) pages.push(path)
}

await rm(here('dist'), { recursive: true, force: true })
await cp(here('static'), here('dist'), { recursive: true })
await writeFile(here('dist/style.css'), css)
await writeFile(here('dist/silk.js'), silk)

const inline = (...parts) => `(() => {\n${parts.join('').replace(/^\/\/.*\n/gm, '')}})()`
const language = pick.replace('= PATHS', '= ' + JSON.stringify(Object.fromEntries(LANGUAGES.map(({ code, path }) => [code.toLowerCase(), path]))))
const first = inline(language, 'location.replace(paths[pick()])\n')
for (const words of LANGUAGES) {
  const english = words === EN
  const { title, description, path, guides: name, text } = words
  const front = { title, description, home: true, data: [program(words, release, site)] }
  await write('', words, front, (root) => home(words, release, root))
  // The bare address sends people to their language. Its content is the English page.
  if (english) await writeFile(here('dist/index.html'), layout({ ...front, path, root: '', first }, words, home(words, release, ''), site))
  await write('guides/', words, {
    title: !english ? `${name}: ${text.addMail} | Barre` : 'Add your mail to Barre: Gmail, iCloud, Outlook and more',
    description: !english ? `${text.addMail}. ${description}` : 'Short guides for Gmail, iCloud, Outlook, Yahoo, GMX, WEB.DE, Proton, Fastmail and your own IMAP server.',
    data: [trail('', words, site)],
  }, () => guides(words))
  for (const id of Object.keys(GUIDES)) {
    await write(`guides/${id}/`, words, { ...guideHead(id, words), data: [trail(`${path}guides/${id}/`, words, site, id)] }, () => guide(id, words))
  }
  await write('privacy/', words, { ...privacyHead(words), index: false, alternates: [] }, () => privacy(words))
}

// English had no folder of its own once. Its old addresses lead on.
for (const name of ['guides/', 'privacy/', ...Object.keys(GUIDES).map((id) => `guides/${id}/`)]) {
  await mkdir(here(`dist/${name}`), { recursive: true })
  await writeFile(here(`dist/${name}index.html`), moved(site.url + EN.path + name))
}

const texts = Object.fromEntries(LANGUAGES.map(({ code, dir, text, guides, privacy }) => [code.toLowerCase(), [code, dir, text.noPage, guides, privacy]]))
const missing = inline(language, `const BASE = ${JSON.stringify(new URL(site.url).pathname)}\nconst WORDS = ${JSON.stringify(texts)}\n`, wrong)
await writeFile(here('dist/404.html'), layout({ title: `${EN.text.noPage} | Barre`, description: EN.text.noPage, path: '404.html', root: site.url, index: false }, EN, `<h1>${EN.text.noPage}</h1>
<p class="links"><a href="${site.url}${EN.path}">Barre</a> <a href="${site.url}${EN.path}guides/">${EN.guides}</a></p><script>${missing}</script>`, site))

await writeFile(here('dist/sitemap.xml'), `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${pages.map((path) => `<url><loc>${site.url}${path}</loc></url>`).join('\n')}
</urlset>
`)
await writeFile(here('dist/robots.txt'), `User-agent: *\nAllow: /\n\nSitemap: ${site.url}sitemap.xml\n`)
console.log(`${pages.length} pages for ${site.url}`)
