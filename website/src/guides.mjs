// The guides, as short as they can be. docs/providers/ has the rare cases: keep both true.
// The words are in pages/. Titles in English say what people search for.
import { REPO } from './page.mjs'
import { fill } from './words.mjs'

const code = (name) => `<code dir="ltr">${name}</code>`
const SCOPES = ['IMAP.AccessAsUser.All', 'SMTP.Send', 'offline_access', 'openid', 'email'].map(code).join(' ')

/** `steps`, `list` and `open`, the pages to visit, get the words of the language. */
export const GUIDES = {
  gmail: {
    name: 'Gmail',
    title: 'Add Gmail to Barre with an app password',
    description: 'How to create a Google app password and add Gmail to Barre, a free email app for Windows, Mac and Linux.',
    steps: (t) => [t.twoStep, t.nameIt, t.paste],
    open: (t) => [[t.createApp, 'https://myaccount.google.com/apppasswords']],
  },
  icloud: {
    name: 'iCloud',
    title: 'Add iCloud Mail to Barre on Windows, Mac or Linux',
    description: 'How to use iCloud Mail on Windows and Linux: create an app-specific password at Apple and paste it into Barre.',
    steps: (t) => [t.signIn, t.appleCreate, t.paste],
    open: (t) => [[fill(t.open, 'Apple'), 'https://account.apple.com']],
  },
  outlook: {
    name: 'Outlook',
    title: 'Add Outlook or Microsoft 365 to Barre',
    description: 'Connect outlook.com, Hotmail or Microsoft 365 to Barre with your own free client ID, in six steps.',
    steps: (t) => [t.azure, t.entra, fill(t.redirect, code('http://localhost')), `${t.permissions} ${SCOPES}`, t.outlookImap, t.outlookPaste],
    open: (t) => [[fill(t.open, 'Azure'), 'https://azure.microsoft.com/free'], [fill(t.open, 'Entra'), 'https://entra.microsoft.com']],
  },
  yahoo: {
    name: 'Yahoo, AOL',
    title: 'Add Yahoo Mail or AOL to Barre',
    description: 'How to create an app password at Yahoo or AOL and read your mail in Barre on Windows, Mac and Linux.',
    steps: (t) => [t.securityPage, t.nameIt, t.paste],
    open: (t) => [[fill(t.open, 'Yahoo'), 'https://login.yahoo.com/account/security'], [fill(t.open, 'AOL'), 'https://login.aol.com/myaccount/security']],
  },
  gmx: {
    name: 'GMX',
    title: 'Add GMX to Barre: switch on IMAP',
    description: 'How to switch on IMAP at GMX, when you need an app password, and how to add your address to Barre.',
    steps: (t) => [fill(t.mailSettings, 'GMX'), t.allowImap, fill(t.imapPaste, 'GMX')],
    open: (t) => [[fill(t.open, 'GMX'), 'https://www.gmx.net']],
  },
  'web-de': {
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
    word: 'others',
    title: 'Add Fastmail, Proton, Zoho or T-Online to Barre',
    description: 'What Fastmail, Proton Mail, Zoho, T-Online, mailbox.org, Posteo and other providers ask for before Barre can read your mail.',
    list: (t) => [
      ['Fastmail', t.appPassword, 'https://www.fastmail.com/help/security/security-basics/app-passwords/'],
      ['Proton', `Bridge (${t.paid})`, 'https://proton.me/mail/bridge'],
      ['T-Online', t.emailPassword, 'https://www.telekom.de/hilfe/apps-dienste/e-mail/programm-passwort-verwalten'],
      ['Zoho', t.imapOn, 'https://www.zoho.com/mail/help/imap-access.html'],
      ['mailbox.org, Posteo, freenet, mail.de, Vodafone, 1&amp;1', t.password],
    ],
    steps: (t) => [t.anySearch, t.anySwitch, t.anyApp, `${t.typePassword} ${t.findsServers}`, t.ports],
  },
}

const nameOf = (id, text) => GUIDES[id].name ?? text[GUIDES[id].word]

export const guides = ({ text }) => `<h1>${text.addMail}</h1>
<ul class="names">
${Object.keys(GUIDES).map((id) => `<li><a href="${id}/">${nameOf(id, text)}</a></li>`).join('\n')}
</ul>`

const entry = ([name, needs, help]) => `<dt>${name}</dt><dd>${help ? `<a href="${help}">${needs}</a>` : needs}</dd>`

export function guide(id, { text }) {
  const { steps, list, open = () => [] } = GUIDES[id]
  const links = [...open(text).map(([words, to]) => `<a href="${to}">${words}</a>`), `<a href="${REPO}/blob/main/docs/providers/${id}.md" hreflang="en">${text.more}</a>`]
  return `<h1>${nameOf(id, text)}</h1>
${list ? `<dl>\n${list(text).map(entry).join('\n')}\n</dl>\n<h2>${text.notListed}</h2>\n` : ''}<ol>\n${steps(text).map((step) => `<li><span>${step}</span></li>`).join('\n')}\n</ol>
<p class="links">${links.join('\n')}</p>`
}

export function guideHead(id, { code, text, description }) {
  const { name, title, description: english } = GUIDES[id]
  if (code === 'en') return { title, description: english }
  const add = name ? fill(text.add, name) : `${nameOf(id, text)} | Barre`
  return { title: add, description: `${name ? add : nameOf(id, text)}. ${description}` }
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
