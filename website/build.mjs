// Builds the website into dist/. SITE_URL is where it will live, with a slash at the end.
import { createHash } from 'node:crypto'
import { cp, mkdir, readFile, rm, writeFile } from 'node:fs/promises'
import { GUIDES, guide, guides, trail } from './src/guides.mjs'
import { home, program } from './src/home.mjs'
import { layout } from './src/page.mjs'
import { privacy } from './src/privacy.mjs'
import { EN, LANGUAGES } from './src/words.mjs'

const here = (path) => new URL(path, import.meta.url)
const read = (path) => readFile(here(path), 'utf8')

const [css, silk, pick, release] = await Promise.all([read('src/style.css'), read('src/silk.js'), read('src/language.js'), read('release.json').then(JSON.parse)])
const site = {
  url: (process.env.SITE_URL ?? 'https://leifiyoo.github.io/Barre/').replace(/\/*$/, '/'),
  stamp: createHash('sha256').update(css + silk).digest('hex').slice(0, 8),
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
await writeFile(here('dist/silk.js'), silk)

const alternates = [...LANGUAGES.map(({ code, path }) => [code, path]), ['x-default', '']]
const first = pick.replace(/^\/\/.*\n/gm, '').replace('PATHS', JSON.stringify(Object.fromEntries(LANGUAGES.map(({ code, path }) => [code.toLowerCase(), path]))))
for (const words of LANGUAGES) {
  const { title, description, path } = words
  const root = path ? '../' : ''
  const page = { title, description, path, root, alternates, home: true, first: path ? '' : first, data: [program(words, release, site)] }
  await write(path, layout(page, words, home(words, release, root), site))
}

await write('guides/', layout(
  { title: 'Add your mail to Barre: Gmail, iCloud, Outlook and more', description: 'Short guides for Gmail, iCloud, Outlook, Yahoo, GMX, WEB.DE, Proton, Fastmail and your own IMAP server.', path: 'guides/', root: '../', data: [trail([['Barre', ''], ['Guides', 'guides/']], site)] },
  EN, guides(), site))

for (const [id, { name, title, description }] of Object.entries(GUIDES)) {
  const path = `guides/${id}/`
  await write(path, layout(
    { title, description, path, root: '../../', data: [trail([['Barre', ''], ['Guides', 'guides/'], [name, path]], site)] },
    EN, guide(id), site))
}

await write('privacy/', layout(
  { title: 'Privacy: what Barre connects to, and when', description: 'Barre has no server and receives nothing: no mail, no passwords, no usage data. What it connects to, in six lines.', path: 'privacy/', root: '../' },
  EN, privacy(), site))

const missing = { title: 'Page not found | Barre', description: 'This page does not exist.', path: '404.html', root: site.url, index: false }
await writeFile(here('dist/404.html'), layout(missing, EN, `<h1>This page does not exist</h1>
<ul class="get"><li><a href="${site.url}">Front page</a></li><li><a href="${site.url}guides/">Guides</a></li></ul>`, site))

const links = (path) => LANGUAGES.some((words) => words.path === path)
  ? alternates.map(([code, to]) => `<xhtml:link rel="alternate" hreflang="${code}" href="${site.url}${to}"/>`).join('') : ''
await writeFile(here('dist/sitemap.xml'), `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${pages.map((path) => `<url><loc>${site.url}${path}</loc>${links(path)}</url>`).join('\n')}
</urlset>
`)
await writeFile(here('dist/robots.txt'), `User-agent: *\nAllow: /\n\nSitemap: ${site.url}sitemap.xml\n`)
console.log(`${pages.length} pages for ${site.url}`)
