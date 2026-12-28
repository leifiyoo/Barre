// The front page: the program in front of slow light, and one row of downloads.
import { GLOBE, SYSTEMS } from './icons.mjs'
import { REPO, esc } from './page.mjs'
import { LANGUAGES } from './words.mjs'

/** Languages that Barre itself speaks have their own screenshot. */
const SHOTS = ['en', 'de', 'es', 'fr', 'hi', 'id', 'it', 'ja', 'ko', 'nl', 'pl', 'pt', 'ru', 'sv', 'tr', 'uk', 'zh-Hans', 'zh-Hant']
export const shot = ({ code }) => `img/app/${SHOTS.includes(code) ? code.toLowerCase() : 'en'}.webp`

const languages = (words, root) => `<details class="languages"><summary aria-label="${esc(words.language)}: ${words.name}">${GLOBE}<span>${words.name}</span></summary>
<ul>${LANGUAGES.map((one) => `<li><a href="${root}${one.path}" lang="${one.code}" hreflang="${one.code}" dir="${one.dir}"${one === words ? ' aria-current="page"' : ''}>${one.name}</a></li>`).join('')}</ul></details>`

const downloads = (words, release) => `<ul class="get" aria-label="${esc(words.download)}">
${Object.entries(SYSTEMS).map(([id, [name, icon]]) => `<li><a href="${release.files[id].url}" data-system="${id}"${words[id] ? ` data-hint="${esc(words[id])}"` : ''} aria-label="${esc(words.download)}: ${name}">${icon}<span>${name}</span></a></li>`).join('\n')}
</ul>`

export const home = (words, release, root) => `<div class="stage"><canvas aria-hidden="true"></canvas>
<header class="bar"><span class="brand"><img src="${root}img/mark.svg" alt="" width="30" height="30">Barre</span>
<nav aria-label="Barre"><a href="${root}guides/" hreflang="en">${words.guides}</a><a href="${root}privacy/" hreflang="en">${words.privacy}</a><a href="${REPO}">GitHub</a></nav>
${languages(words, root)}</header>
<main><h1>${words.headline}</h1>
${downloads(words, release)}
<p class="hint" role="status"></p>
<img class="window" src="${root}${shot(words)}" alt="Barre: ${esc(words.inbox)}" width="1920" height="1248" fetchpriority="high"></main></div>`

/** What search engines may show about the program. No ratings: there are none. */
export const program = (words, release, site) => ({
  '@context': 'https://schema.org',
  '@type': 'SoftwareApplication',
  name: 'Barre',
  description: words.description,
  url: site.url + words.path,
  inLanguage: words.code,
  applicationCategory: 'CommunicationApplication',
  applicationSubCategory: 'Email client',
  operatingSystem: 'Windows 10, Windows 11, macOS, Linux',
  softwareVersion: release.version,
  dateModified: release.date,
  downloadUrl: `${site.url}${words.path}`,
  screenshot: site.url + shot(words),
  image: `${site.url}img/icon-512.png`,
  license: `${REPO}/blob/main/LICENSE-MIT`,
  isAccessibleForFree: true,
  offers: { '@type': 'Offer', price: 0, priceCurrency: 'EUR' },
  author: { '@type': 'Person', name: 'leifiyoo', url: 'https://github.com/leifiyoo' },
  sameAs: REPO,
})
