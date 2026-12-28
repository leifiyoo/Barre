// Builds the website into dist/. SITE_URL is where it will live, with a slash at the end.
import { createHash } from 'node:crypto'
import { cp, mkdir, readFile, rm, writeFile } from 'node:fs/promises'
import { GUIDES, guide, guideHead, guides, trail } from './src/guides.mjs'
import { home, program } from './src/home.mjs'
import { layout } from './src/page.mjs'
import { privacy, privacyHead } from './src/privacy.mjs'
import { EN, LANGUAGES } from './src/words.mjs'

const here = (path) => new URL(path, import.meta.url)
const read = (path) => readFile(here(path), 'utf8')

const [css, silk, pick, release] = await Promise.all([read('src/style.css'), read('src/silk.js'), read('src/language.js'), read('release.json').then(JSON.parse)])
const site = {
  url: (process.env.SITE_URL ?? 'https://leifiyoo.github.io/Barre/').replace(/\/*$/, '/'),
  stamp: createHash('sha256').update(css + silk).digest('hex').slice(0, 8),
}
const pages = []

/** Writes the page `name` in the language of `words`, with links to the same page in all others. */
async function write(name, words, head, main) {
  const path = words.path + name
  const root = '../'.repeat(path.split('/').length - 1)
  const alternates = [...LANGUAGES.map((other) => [other.code, other.path + name]), ['x-default', name]]
  await mkdir(here(`dist/${path}`), { recursive: true })
  await writeFile(here(`dist/${path}index.html`), layout({ path, root, alternates, ...head }, words, main(root), site))
  if (head.index !== false) pages.push(path)
}

await rm(here('dist'), { recursive: true, force: true })
await cp(here('static'), here('dist'), { recursive: true })
await writeFile(here('dist/style.css'), css)
await writeFile(here('dist/silk.js'), silk)

const first = pick.replace(/^\/\/.*\n/gm, '').replace('PATHS', JSON.stringify(Object.fromEntries(LANGUAGES.map(({ code, path }) => [code.toLowerCase(), path]))))
for (const words of LANGUAGES) {
  const { title, description, path, guides: name, text } = words
  await write('', words, { title, description, home: true, first: path ? '' : first, data: [program(words, release, site)] }, (root) => home(words, release, root))
  await write('guides/', words, {
    title: path ? `${name}: ${text.addMail} | Barre` : 'Add your mail to Barre: Gmail, iCloud, Outlook and more',
    description: path ? `${text.addMail}. ${description}` : 'Short guides for Gmail, iCloud, Outlook, Yahoo, GMX, WEB.DE, Proton, Fastmail and your own IMAP server.',
    data: [trail('', words, site)],
  }, () => guides(words))
  for (const id of Object.keys(GUIDES)) {
    await write(`guides/${id}/`, words, { ...guideHead(id, words), data: [trail(`${path}guides/${id}/`, words, site, id)] }, () => guide(id, words))
  }
  await write('privacy/', words, { ...privacyHead(words), index: false, alternates: [] }, (root) => privacy(words, root))
}

const missing = { title: 'Page not found | Barre', description: 'This page does not exist.', path: '404.html', root: site.url, index: false }
await writeFile(here('dist/404.html'), layout(missing, EN, `<h1>This page does not exist</h1>
<ul class="get"><li><a href="${site.url}">Front page</a></li><li><a href="${site.url}guides/">Guides</a></li></ul>`, site))

await writeFile(here('dist/sitemap.xml'), `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${pages.map((path) => `<url><loc>${site.url}${path}</loc></url>`).join('\n')}
</urlset>
`)
await writeFile(here('dist/robots.txt'), `User-agent: *\nAllow: /\n\nSitemap: ${site.url}sitemap.xml\n`)
console.log(`${pages.length} pages for ${site.url}`)
