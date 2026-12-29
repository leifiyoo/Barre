// The privacy page. English comes from docs/privacy.md, the other languages from privacy/.
// All say the same, block by block: the build stops if one has other blocks than English.
import { readFile } from 'node:fs/promises'
import { REPO, esc } from './page.mjs'
import { LANGUAGES } from './words.mjs'

const read = (path) => readFile(new URL(path, import.meta.url), 'utf8')
const TEXTS = Object.fromEntries(await Promise.all(LANGUAGES.map(async ({ code }) => [code, await read(code === 'en' ? '../../docs/privacy.md' : `privacy/${code}.md`)])))
/** Who runs the website. Stands only here, and small at the end of the whole text. */
const OPERATOR = { name: 'Leif Weber', mail: 'scheinbar-schalen-1g@icloud.com' }

/** Links to other files lead to GitHub. */
const address = (href) => /^https:/.test(href) ? href : `${REPO}/blob/main${new URL(href, 'file:///docs/').pathname}`
const line = (text) => esc(text.replace(/\s+/g, ' ')).replace(/\[([^\]]+)\]\(([^)]+)\)/g, (_, words, href) => `<a href="${address(href)}">${words}</a>`)

/** Turns the little Markdown of these texts into HTML: headings, paragraphs, lists and links. */
const blocks = (text) => text.trim().split(/\n{2,}/)
const html = (text) => blocks(text).map((block) => {
  const [, marks, title] = block.match(/^(#+) (.*)/) ?? []
  if (marks) return `<h${marks.length}>${line(title)}</h${marks.length}>`
  if (block.startsWith('- ')) return `<ul>${block.slice(2).split('\n- ').map((item) => `<li>${line(item)}</li>`).join('')}</ul>`
  return `<p>${line(block)}</p>`
}).join('\n')

/** The kind of each block, to see that no translation lacks a part. */
const shape = (text) => blocks(text).map((block) => block.match(/^#+ /)?.[0] ?? (block.startsWith('- ') ? block.split('\n- ').length : 'p')).join()
for (const [code, text] of Object.entries(TEXTS)) {
  if (shape(text) !== shape(TEXTS.en)) throw new Error(`privacy/${code}.md has other parts than docs/privacy.md`)
}

export const privacy = ({ code, text }) => `<article class="long">${html(TEXTS[code])}
<p class="operator">${text.operator}: ${OPERATOR.name}, <a href="mailto:${OPERATOR.mail}">${OPERATOR.mail}</a></p></article>`

export const privacyHead = ({ code, privacy, text }) => code === 'en'
  ? { title: 'Privacy: what Barre connects to, and when', description: 'Your mail never passes through a server of ours. Usage is counted only if you agree. Everything Barre connects to, in detail.' }
  : { title: `${privacy}: ${text.noServer}`, description: `${text.noServer}. ${text.mail}: ${text.mailText} ${text.passwords}: ${text.passwordsText}` }
