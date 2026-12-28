// The privacy page. English comes from docs/privacy.md, translations of the whole text from
// privacy/. The other languages show a few lines and link to English. Keep all of them true.
import { readFile } from 'node:fs/promises'
import { REPO, esc } from './page.mjs'

const read = (path) => readFile(new URL(path, import.meta.url), 'utf8')
const LONG = { en: await read('../../docs/privacy.md'), de: await read('privacy/de.md') }
const FACTS = ['mail', 'passwords', 'images', 'logos', 'ai', 'updates', 'liability']
/** Who runs the website. Stands only here, and small at the end of the whole text. */
const OPERATOR = { name: 'Leif Weber', mail: 'scheinbar-schalen-1g@icloud.com' }
const BY = { en: 'Operator', de: 'Betreiber' }

/** Links to other files lead to GitHub. */
const address = (href) => /^https:/.test(href) ? href : `${REPO}/blob/main${new URL(href, 'file:///docs/').pathname}`
const line = (text) => esc(text.replace(/\s+/g, ' ')).replace(/\[([^\]]+)\]\(([^)]+)\)/g, (_, words, href) => `<a href="${address(href)}">${words}</a>`)

/** Turns the little Markdown of these texts into HTML: headings, paragraphs, lists and links. */
const html = (text) => text.trim().split(/\n{2,}/).map((block) => {
  const [, marks, title] = block.match(/^(#+) (.*)/) ?? []
  if (marks) return `<h${marks.length}>${line(title)}</h${marks.length}>`
  if (block.startsWith('- ')) return `<ul>${block.slice(2).split('\n- ').map((item) => `<li>${line(item)}</li>`).join('')}</ul>`
  return `<p>${line(block)}</p>`
}).join('\n')

export const privacy = ({ code, privacy: title, text }, root) => LONG[code] ? `<article class="long">${html(LONG[code])}
<p class="operator">${BY[code]}: ${OPERATOR.name}, <a href="mailto:${OPERATOR.mail}">${OPERATOR.mail}</a></p></article>` : `<h1>${title}</h1>
<p class="lead">${text.noServer}</p>
<dl>
${FACTS.map((fact) => `<dt>${text[fact]}</dt><dd>${text[`${fact}Text`]}</dd>`).join('\n')}
</dl>
<p class="links"><a href="${root}privacy/" hreflang="en">${text.more} (English)</a></p>`

export const privacyHead = ({ code, privacy, text }) => code === 'en'
  ? { title: 'Privacy: what Barre connects to, and when', description: 'Barre has no server and receives nothing: no mail, no passwords, no usage data. Everything it connects to, in detail.' }
  : { title: `${privacy}: ${text.noServer}`, description: `${text.noServer}. ${text.mail}: ${text.mailText} ${text.passwords}: ${text.passwordsText}` }
