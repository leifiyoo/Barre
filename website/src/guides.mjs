// The guides, as short as they can be. docs/providers/ has the rare cases: keep both true.
import { MAIL } from './icons.mjs'
import { REPO } from './page.mjs'

const PASTE = 'In Barre, type your address and paste the password.'
const IMAP = (name) => `In Barre, type your address and your ${name} password. With two-factor sign-in, use an app password.`

/** `title` says what people search for. `needs` is what the list shows, `open` the pages to visit. */
export const GUIDES = {
  gmail: {
    name: 'Gmail', needs: 'App password', color: '#ea4335',
    title: 'Add Gmail to Barre with an app password',
    description: 'How to create a Google app password and add Gmail to Barre, a free email app for Windows, Mac and Linux.',
    steps: ['Turn on 2-Step Verification in your Google account.', 'Create an app password and name it Barre.', PASTE],
    open: { 'Create app password': 'https://myaccount.google.com/apppasswords' },
  },
  icloud: {
    name: 'iCloud', needs: 'App password', color: '#3693f3',
    title: 'Add iCloud Mail to Barre on Windows, Mac or Linux',
    description: 'How to use iCloud Mail on Windows and Linux: create an app-specific password at Apple and paste it into Barre.',
    steps: ['Sign in to your Apple account.', 'Under Sign-In and Security, create an app-specific password.', PASTE],
    open: { 'Open Apple account': 'https://account.apple.com' },
  },
  outlook: {
    name: 'Outlook', needs: 'Client ID', color: '#0f6cbd',
    title: 'Add Outlook or Microsoft 365 to Barre',
    description: 'Connect outlook.com, Hotmail or Microsoft 365 to Barre with your own free client ID, in six steps.',
    steps: [
      'Create a free Azure account. Microsoft usually asks for a card to check who you are.',
      'In Microsoft Entra, register an app for any organization and personal accounts.',
      'Under Authentication, add <code>http://localhost</code> for mobile and desktop applications.',
      'Under API permissions, add these from Microsoft Graph, delegated: <code>IMAP.AccessAsUser.All</code> <code>SMTP.Send</code> <code>offline_access</code> <code>openid</code> <code>email</code>',
      'On outlook.com, allow IMAP under Mail, Forwarding and IMAP.',
      'In Barre, type your address, paste the client ID of the app and sign in.',
    ],
    open: { 'Open Azure': 'https://azure.microsoft.com/free', 'Open Entra': 'https://entra.microsoft.com' },
  },
  yahoo: {
    name: 'Yahoo and AOL', needs: 'App password', color: '#6001d2',
    title: 'Add Yahoo Mail or AOL to Barre',
    description: 'How to create an app password at Yahoo or AOL and read your mail in Barre on Windows, Mac and Linux.',
    steps: ['Open the security page of your account.', 'Create an app password and name it Barre.', PASTE],
    open: { 'Open Yahoo': 'https://login.yahoo.com/account/security', 'Open AOL': 'https://login.aol.com/myaccount/security' },
  },
  gmx: {
    name: 'GMX', needs: 'IMAP switched on', color: '#1c449b',
    title: 'Add GMX to Barre: switch on IMAP',
    description: 'Where GMX hides the switch for IMAP, when you need an app password, and how to add your address to Barre.',
    steps: ['Sign in at GMX, click your initials and open E-Mail-Einstellungen.', 'Under POP3/IMAP, allow the access.', IMAP('GMX')],
    open: { 'Open GMX': 'https://www.gmx.net' },
  },
  'web-de': {
    name: 'WEB.DE', needs: 'IMAP switched on', color: '#ffd800', ink: '#111',
    title: 'Add WEB.DE to Barre: switch on IMAP',
    description: 'Where WEB.DE hides the switch for IMAP, when you need an app password, and how to add your address to Barre.',
    steps: ['Sign in at WEB.DE and open the e-mail settings.', 'Under POP3/IMAP, allow the access.', IMAP('WEB.DE')],
    open: { 'Open WEB.DE': 'https://web.de' },
  },
  'own-server': {
    name: 'Your own server', needs: 'Password', color: '#3a3a3c',
    title: 'Use your own IMAP server with Barre',
    description: 'Add an address at your own domain or mail server to Barre: server names, ports, TLS and self-signed certificates.',
    steps: ['In Barre, type your address and your password.', 'Barre finds the servers by itself.', 'If it does not, open Server settings. The usual ports are 993 for IMAP and 465 for SMTP, both with TLS.'],
    open: {},
  },
  others: {
    name: 'Other providers', needs: 'Fastmail, Proton', color: '#3a3a3c',
    title: 'Add Fastmail, Proton, Zoho or T-Online to Barre',
    description: 'What Fastmail, Proton Mail, Zoho, T-Online, mailbox.org, Posteo and other providers ask for before Barre can read your mail.',
    list: {
      Fastmail: ['App password', 'https://www.fastmail.com/help/security/security-basics/app-passwords/'],
      Proton: ['Proton Mail Bridge, paid', 'https://proton.me/mail/bridge'],
      'T-Online': ['E-mail password', 'https://www.telekom.de/hilfe/apps-dienste/e-mail/programm-passwort-verwalten'],
      Zoho: ['IMAP switched on', 'https://www.zoho.com/mail/help/imap-access.html'],
      'mailbox.org, Posteo, freenet, mail.de, Vodafone, 1&amp;1': ['Your password'],
    },
    open: {},
  },
}

const face = (id) => `<span class="face" style="--of:${GUIDES[id].color}${GUIDES[id].ink ? `;--on:${GUIDES[id].ink}` : ''}">${MAIL[id]}</span>`

export const guides = () => `<h1>Add your mail</h1>
<div class="pane"><ul>
${Object.entries(GUIDES).map(([id, { name, needs }]) => `<li><a class="row" href="${id}/">${face(id)}<b>${name}</b><span>${needs}</span></a></li>`).join('\n')}
</ul></div>`

const row = ([name, [needs, help]]) => help
  ? `<li><a class="row" href="${help}"><b>${name}</b><span>${needs}</span></a></li>`
  : `<li class="row"><b>${name}</b><span>${needs}</span></li>`

export function guide(id) {
  const { name, steps, list, open } = GUIDES[id]
  return `<h1>${face(id)}${name}</h1>
<div class="pane">${list
    ? `<ul>\n${Object.entries(list).map(row).join('\n')}\n</ul>`
    : `<ol class="steps">\n${steps.map((step) => `<li><span>${step}</span></li>`).join('\n')}\n</ol>`}
<div class="end">${Object.entries(open).map(([text, to]) => `<a href="${to}">${text}</a>`).join('')}<a href="${REPO}/blob/main/docs/providers/${id}.md">More help</a></div></div>`
}

export const trail = (steps, site) => ({
  '@context': 'https://schema.org',
  '@type': 'BreadcrumbList',
  itemListElement: steps.map(([name, path], n) => ({ '@type': 'ListItem', position: n + 1, name, item: site.url + path })),
})
