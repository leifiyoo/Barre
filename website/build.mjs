// Builds the website into dist/. SITE_URL is where it will live, with a slash at the end.
import { createHash } from 'node:crypto'
import { cp, mkdir, readFile, rm, writeFile } from 'node:fs/promises'
import { GUIDES, article, doc, guideList, trail } from './src/docs.mjs'
import { home, program } from './src/home.mjs'
import { layout } from './src/page.mjs'
import { EN, LANGUAGES } from './src/words.mjs'

const here = (path) => new URL(path, import.meta.url)
const read = (path) => readFile(here(path), 'utf8')

const [css, js, silk, pick, release] = await Promise.all([read('src/style.css'), read('src/main.js'), read('src/silk.js'), read('src/language.js'), read('release.json').then(JSON.parse)])
const site = {
  url: (process.env.SITE_URL ?? 'https://leifiyoo.github.io/Barre/').replace(/\/*$/, '/'),
  stamp: createHash('sha256').update(css + js + silk).digest('hex').slice(0, 8),
}
const pages = []

async function write(path, html) {
  await mkdir(here(`dist/${path}`), { recursive: true })
  await writeFile(here(`dist/${path}index.html`), html)
  pages.push(path)
}

await rm(here('dist'), { recursive: true, force: true })
await cp(here('static'), here('dist'), { recursive: true })
await writeFile(here('dist/style.css'), css)
await writeFile(here('dist/main.js'), js)
await writeFile(here('dist/silk.js'), silk)

const alternates = [...LANGUAGES.map(({ code, path }) => [code, path]), ['x-default', '']]
const first = pick.replace(/^\/\/.*\n/gm, '').replace('PATHS', JSON.stringify(Object.fromEntries(LANGUAGES.map(({ code, path }) => [code.toLowerCase(), path]))))
for (const words of LANGUAGES) {
  const { title, description, path } = words
  const root = path ? '../' : ''
  const page = { title, description, path, root, alternates, home: true, first: path ? '' : first, data: [program(words, release, site)] }
  await write(path, layout(page, words, home(words, release, root), site))
}

const guides = 'How to add your mail account to Barre'
await write('guides/', layout(
  { title: `${guides}: Gmail, iCloud, Outlook and more`, description: 'Short guides for Gmail, iCloud, Outlook, Yahoo, GMX, WEB.DE, Proton, Fastmail and your own IMAP server.', path: 'guides/', root: '../', data: [trail([['Barre', ''], ['Setup guides', 'guides/']], site)] },
  EN, article(guides, '', guideList()), site))

for (const [id, [name, title, description]] of Object.entries(GUIDES)) {
  const path = `guides/${id}/`
  const root = '../../'
  await write(path, layout(
    { title: `${title}${title.includes('Barre') ? '' : ' | Barre'}`, description, path, root, data: [trail([['Barre', ''], ['Setup guides', 'guides/'], [name, path]], site)] },
    EN, article(title, '', await doc(`providers/${id}.md`, root), true), site))
}

await write('privacy/', layout(
  { title: 'Privacy: what Barre connects to, and when', description: 'Barre has no server and receives nothing: no mail, no passwords, no usage data. This page lists what it connects to and why.', path: 'privacy/', root: '../' },
  EN, article('Privacy', '', await doc('privacy.md', '../')), site))

const missing = { title: 'Page not found | Barre', description: 'This page does not exist.', path: '404.html', root: site.url, index: false }
await writeFile(here('dist/404.html'), layout(missing, EN, article('This page does not exist', '', `<p><a href="${site.url}">Go to the front page</a> or <a href="${site.url}guides/">find your setup guide</a>.</p>`), site))

const links = (path) => LANGUAGES.some((words) => words.path === path)
  ? alternates.map(([code, to]) => `<xhtml:link rel="alternate" hreflang="${code}" href="${site.url}${to}"/>`).join('') : ''
await writeFile(here('dist/sitemap.xml'), `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${pages.map((path) => `<url><loc>${site.url}${path}</loc>${links(path)}</url>`).join('\n')}
</urlset>
`)
await writeFile(here('dist/robots.txt'), `User-agent: *\nAllow: /\n\nSitemap: ${site.url}sitemap.xml\n`)
console.log(`${pages.length} pages for ${site.url}`)
