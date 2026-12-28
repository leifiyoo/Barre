// The front page: a stage for the bars and one row of links.
import { REPO, esc } from './page.mjs'

/** The two real windows. The bars carry them, and without WebGL they show as they are. */
const track = ({ shots, lang }, root) => `<div class="track">
${['light', 'dark'].map((name, n) => `<img src="${root}img/${lang}/${name}.webp" alt="${esc(shots[n])}" width="2400" height="1560"${n ? ' fetchpriority="low"' : ''}>`).join('\n')}
</div>`

const dock = (words, release, root) => `<div class="dock">
<p class="note" role="status"></p>
<nav class="get" aria-label="${words.download}"><span>${words.download}</span>
${Object.entries(words.systems).map(([id, [name, hint]]) => `<a href="${release.files[id].url}" data-note="${esc(hint)}">${name}</a>`).join('\n')}
</nav>
<nav class="more" aria-label="${words.more}">
<a href="${root}guides/">${words.links.guides}</a>
<a href="${root}privacy/">${words.links.privacy}</a>
<a href="${REPO}">${words.links.source}</a>
<a href="${root}${words.path ? '' : 'de/'}" hreflang="${words.other[0]}" lang="${words.other[0]}">${words.other[1]}</a>
</nav></div>`

export const home = (words, release, root) => `<h1><img src="${root}img/mark.svg" alt="" width="40" height="40">Barre</h1>
<canvas aria-hidden="true"></canvas>
${track(words, root)}
${dock(words, release, root)}`

/** What search engines may show about the program. No ratings: there are none. */
export const program = (words, release, site) => ({
  '@context': 'https://schema.org',
  '@type': 'SoftwareApplication',
  name: 'Barre',
  description: words.description,
  url: site.url + words.path,
  inLanguage: words.lang,
  applicationCategory: 'CommunicationApplication',
  applicationSubCategory: 'Email client',
  operatingSystem: 'Windows 10, Windows 11, macOS, Linux',
  softwareVersion: release.version,
  dateModified: release.date,
  downloadUrl: `${site.url}${words.path}`,
  screenshot: `${site.url}img/${words.lang}/light.webp`,
  image: `${site.url}img/icon-512.png`,
  license: `${REPO}/blob/main/LICENSE-MIT`,
  isAccessibleForFree: true,
  offers: { '@type': 'Offer', price: 0, priceCurrency: 'EUR' },
  author: { '@type': 'Person', name: 'leifiyoo', url: 'https://github.com/leifiyoo' },
  sameAs: REPO,
})
