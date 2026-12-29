// The guides, as short as they can be. docs/providers/ has the rare cases: keep both true.
// The words are in pages/. Titles in English say what people search for.
import { REPO, esc } from './page.mjs'
import { LISTED, code, host, listed } from './listed.mjs'
import { fill } from './words.mjs'

const SCOPES = ['IMAP.AccessAsUser.All', 'SMTP.Send', 'offline_access', 'openid', 'email'].map(code).join(' ')

/** `steps` and `open`, the pages to visit, get the words of the language. */
export const GUIDES = {
  gmail: {
    help: 'https://support.google.com/accounts/answer/185833',
    servers: [{ imap: 'imap.gmail.com:993', smtp: 'smtp.gmail.com:465' }],
    name: 'Gmail',
    title: 'Add Gmail to Barre with an app password',
    description: 'How to create a Google app password and add Gmail to Barre, a free email app for Windows, Mac and Linux.',
    steps: (t) => [t.twoStep, t.nameIt, t.paste],
    open: (t) => [[t.createApp, 'https://myaccount.google.com/apppasswords']],
  },
  icloud: {
    help: 'https://support.apple.com/102654',
    servers: [{ imap: 'imap.mail.me.com:993', smtp: 'smtp.mail.me.com:587+' }],
    name: 'iCloud',
    title: 'Add iCloud Mail to Barre on Windows, Mac or Linux',
    description: 'How to use iCloud Mail on Windows and Linux: create an app-specific password at Apple and paste it into Barre.',
    steps: (t) => [t.signIn, t.appleCreate, t.paste],
    open: (t) => [[fill(t.open, 'Apple'), 'https://account.apple.com']],
  },
  outlook: {
    servers: [{ imap: 'outlook.office365.com:993', smtp: 'smtp-mail.outlook.com:587+' }],
    name: 'Outlook, Hotmail',
    title: 'Add Outlook or Microsoft 365 to Barre',
    description: 'Connect outlook.com, Hotmail or Microsoft 365 to Barre with your own free client ID, in six steps.',
    steps: (t) => [t.azure, t.entra, fill(t.redirect, code('http://localhost')), `${t.permissions} ${SCOPES}`, t.outlookImap, t.outlookPaste],
    open: (t) => [[fill(t.open, 'Azure'), 'https://azure.microsoft.com/free'], [fill(t.open, 'Entra'), 'https://entra.microsoft.com']],
  },
  yahoo: {
    help: 'https://help.yahoo.com/kb/SLN15241.html',
    name: 'Yahoo, AOL',
    title: 'Add Yahoo Mail or AOL to Barre',
    description: 'How to create an app password at Yahoo or AOL and read your mail in Barre on Windows, Mac and Linux.',
    steps: (t) => [t.securityPage, t.nameIt, t.paste],
    open: (t) => [[fill(t.open, 'Yahoo'), 'https://login.yahoo.com/account/security'], [fill(t.open, 'AOL'), 'https://login.aol.com/myaccount/security']],
  },
  gmx: {
    help: 'https://hilfe.gmx.net/pop-imap/einschalten.html',
    servers: [{ imap: 'imap.gmx.net:993', smtp: 'mail.gmx.net:465' }],
    name: 'GMX',
    title: 'Add GMX to Barre: switch on IMAP',
    description: 'How to switch on IMAP at GMX, when you need an app password, and how to add your address to Barre.',
    steps: (t) => [fill(t.mailSettings, 'GMX'), t.allowImap, fill(t.imapPaste, 'GMX')],
    open: (t) => [[fill(t.open, 'GMX'), 'https://www.gmx.net']],
  },
  'web-de': {
    help: 'https://hilfe.web.de/pop-imap/einschalten.html',
    servers: [{ imap: 'imap.web.de:993', smtp: 'smtp.web.de:465' }],
    name: 'WEB.DE',
    title: 'Add WEB.DE to Barre: switch on IMAP',
    description: 'How to switch on IMAP at WEB.DE, when you need an app password, and how to add your address to Barre.',
    steps: (t) => [fill(t.mailSettings, 'WEB.DE'), t.allowImap, fill(t.imapPaste, 'WEB.DE')],
    open: (t) => [[fill(t.open, 'WEB.DE'), 'https://web.de']],
  },
  'own-server': {
    word: 'ownServer',
    title: 'Use your own IMAP server with Barre',
    description: 'Add an address at your own domain or mail server to Barre: server names, ports, TLS and self-signed certificates.',
    steps: (t) => [t.typePassword, t.findsServers, t.ports],
  },
  others: {
    word: 'notListed',
    title: 'Add any mail provider with IMAP to Barre',
    description: 'How to add a mail provider that is not listed: find IMAP in its help, create an app password if it wants one, and sign in.',
    steps: (t) => [t.anySearch, t.anySwitch, t.anyApp, `${t.typePassword} ${t.findsServers}`, t.ports],
  },
  ...Object.fromEntries(LISTED.map((one) => [one.id, listed(one)])),
}

const nameOf = (id, text) => GUIDES[id].name ?? text[GUIDES[id].word]

/** On top, because the list is long. */
const REST = ['own-server', 'others']
/** One entry for each name, so that people find `Wanadoo` and `Orange`. Signs in front do not count. */
const NAMES = Object.entries(GUIDES).filter(([id]) => !REST.includes(id))
  .flatMap(([id, { name }]) => name.split(', ').map((one) => ({ id, name: one, key: one.normalize('NFD').replace(/^[^\p{L}\p{N}]+/u, '') })))
  .sort((a, b) => a.key.localeCompare(b.key, 'en', { sensitivity: 'base', numeric: true }))
const letterOf = ({ key }) => (/\d/.test(key[0]) ? '#' : key[0].toUpperCase())
const LETTERS = [...new Set(NAMES.map(letterOf))]
const links = (names) => names.map(({ id, name }) => `<li><a href="${id}/"><bdi>${esc(name)}</bdi></a></li>`).join('')

export const guides = ({ text }) => `<h1>${text.addMail}</h1>
<div class="names">
<section><ul class="rest">${links(REST.map((id) => ({ id, name: nameOf(id, text) })))}</ul></section>
${LETTERS.map((letter) => `<section><b aria-hidden="true">${letter}</b><ul>${links(NAMES.filter((one) => letterOf(one) === letter))}</ul></section>`).join('\n')}
</div>`

/** `imap.example.com:587+` starts plain, then encrypts. */
const address = (server) => {
  const port = server.split(':')[1]
  return `<bdi dir="ltr">${code(host(server))} ${port.replace('+', '')} ${port.endsWith('+') ? 'STARTTLS' : 'TLS'}</bdi>`
}
const domainsOf = ({ domains = [] }) => (domains.length ? `<p class="domains" dir="ltr">${domains.map((domain) => `<span>@${domain}</span>`).join(' ')}</p>\n` : '')
const table = ({ imap, smtp }) => `<dl class="servers"><dt>IMAP</dt><dd>${address(imap)}</dd><dt>SMTP</dt><dd>${address(smtp)}</dd></dl>\n`

export function guide(id, { text }) {
  const { steps, servers = [], help, open = () => [] } = GUIDES[id]
  const more = help ?? `${REPO}/blob/main/docs/providers/${id}.md`
  const links = [...open(text), [text.more, more]].map(([words, to]) => `<a href="${esc(to)}">${words}</a>`)
  return `<h1>${esc(nameOf(id, text))}</h1>
${servers.length === 1 ? domainsOf(servers[0]) : ''}<ol>\n${steps(text).map((step) => `<li><span>${step}</span></li>`).join('\n')}\n</ol>
${servers.length ? `<h2>${text.servers}</h2>\n${servers.map((one) => (servers.length > 1 ? domainsOf(one) : '') + table(one)).join('')}` : ''}<p class="links">${links.join('\n')}</p>`
}

export function guideHead(id, { code, text, description }) {
  const { name, title, description: english, servers } = GUIDES[id]
  if (code === 'en') return { title, description: english }
  const add = name ? fill(text.add, name) : `${nameOf(id, text)} | Barre`
  const hosts = servers ? ` IMAP: ${host(servers[0].imap)}, SMTP: ${host(servers[0].smtp)}.` : ''
  return { title: add, description: `${name ? add : nameOf(id, text)}.${hosts} ${description}` }
}

/** The way from the front to the page, for search engines. */
export function trail(path, { guides, path: front, text }, site, id) {
  const steps = [['Barre', front], [guides, `${front}guides/`], ...(id ? [[nameOf(id, text), path]] : [])]
  return {
    '@context': 'https://schema.org',
    '@type': 'BreadcrumbList',
    itemListElement: steps.map(([name, to], n) => ({ '@type': 'ListItem', position: n + 1, name, item: site.url + to })),
  }
}
