// Guides and the privacy page, made from the Markdown in docs/, so that nothing is written twice.
import { readFile } from 'node:fs/promises'
import { Marked } from 'marked'
import { REPO } from './page.mjs'

const DOCS = new URL('../../docs/', import.meta.url)

/** Titles say what people search for. The files in docs/ only say the name of the provider. */
export const GUIDES = {
  gmail: ['Gmail', 'Add Gmail to Barre with an app password', 'How to create a Google app password and add Gmail to Barre, a free email app for Windows, Mac and Linux.'],
  icloud: ['iCloud', 'Add iCloud Mail on Windows, Mac or Linux', 'How to use iCloud Mail on Windows and Linux: create an app-specific password at Apple and paste it into Barre.'],
  outlook: ['Outlook and Microsoft 365', 'Add Outlook or Microsoft 365 to Barre', 'Connect outlook.com, Hotmail or Microsoft 365 to Barre with your own free client ID. Every step, from Azure to the first mail.'],
  yahoo: ['Yahoo and AOL', 'Add Yahoo Mail or AOL to Barre', 'How to create an app password at Yahoo or AOL and read your mail in Barre on Windows, Mac and Linux.'],
  gmx: ['GMX', 'Add GMX to Barre: switch on IMAP', 'Where GMX hides the switch for IMAP, when you need an app password, and how to add your address to Barre.'],
  'web-de': ['WEB.DE', 'Add WEB.DE to Barre: switch on IMAP', 'Where WEB.DE hides the switch for IMAP, when you need an app password, and how to add your address to Barre.'],
  'own-server': ['Your own server', 'Use your own IMAP server with Barre', 'Add an address at your own domain or mail server to Barre: server names, ports, TLS and self-signed certificates.'],
  others: ['Other providers', 'Fastmail, Proton, Zoho, T-Online and others', 'What Fastmail, Proton Mail, Zoho, T-Online, mailbox.org, Posteo and other providers ask for before Barre can read your mail.'],
}

/** Links between the files become links between the pages, all others lead to GitHub. */
function address(href, from, root) {
  if (/^[a-z]+:|^#/i.test(href)) return href
  const { pathname, hash } = new URL(href, `file:///docs/${from}`)
  const guide = pathname.match(/^\/docs\/providers\/([\w-]+)\.md$/)?.[1]
  if (guide in GUIDES) return `${root}guides/${guide}/${hash}`
  if (pathname === '/docs/providers/README.md') return `${root}guides/`
  if (pathname === '/docs/privacy.md') return `${root}privacy/${hash}`
  return `${REPO}/blob/main${pathname}${hash}`
}

/** The HTML of a file in docs/, without its title. */
export async function doc(file, root) {
  const text = (await readFile(new URL(file, DOCS), 'utf8')).replace(/^# .*\n/, '')
  const marked = new Marked({
    walkTokens(token) {
      if (token.type !== 'link') return
      // A bare address reads better without its https://.
      if (token.autolink) token.text = token.text.replace(/^https:\/\//, '')
      token.href = address(token.href, file, root)
    },
  })
  return marked.parse(text)
}

export const article = (title, lead, html, back) => `<article class="doc"><div class="wrap">
${back ? `<nav aria-label="Breadcrumb"><a href="../">Setup guides</a></nav>` : ''}
<h1>${title}</h1>
${lead ? `<p class="intro">${lead}</p>` : ''}
${html}
</div></article>`

export const guideList = () =>
  `<ul class="guides">${Object.entries(GUIDES)
    .map(([id, [name, title]]) => `<li><a href="${id}/"><strong>${name}</strong><span>${title}</span></a></li>`)
    .join('')}</ul>`

export const trail = (steps, site) => ({
  '@context': 'https://schema.org',
  '@type': 'BreadcrumbList',
  itemListElement: steps.map(([name, path], n) => ({ '@type': 'ListItem', position: n + 1, name, item: site.url + path })),
})
