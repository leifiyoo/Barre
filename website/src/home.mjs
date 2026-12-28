// The front page: one large stamp, with four small ones stuck to it.
import { REPO, esc } from './page.mjs'

const PICTURES = { windows: 'casement', mac: 'apple', deb: 'circle', tar: 'penguin' }

const small = (words, release, root) => Object.entries(words.systems).map(([id, [name, hint]]) => `<li>
<p class="under">${esc(hint)}</p>
<a class="small" href="${release.files[id].url}"><span class="cut"><span class="art" style="--ink-plate:url(${root}img/stamps/${PICTURES[id]}-ink.webp);--spot-plate:url(${root}img/stamps/${PICTURES[id]}-spot.webp)"></span><b>${name}</b></span></a></li>`).join('\n')

export const home = (words, release, root) => `<div class="stamp"><div class="paper">
<div class="picture">
<canvas aria-hidden="true"></canvas>
<noscript><img class="poster" src="${root}img/world.webp" alt="${esc(words.world)}" width="1600" height="1000"></noscript>
<img class="shot" src="${root}img/${words.lang}/light.webp" alt="${esc(words.shot)}" width="2400" height="1560" data-world="${root}img/world.webp">
<div class="marks" aria-hidden="true"></div>
</div>
<h1>Barre</h1>
<p class="value" title="${words.caught}"><span class="hidden">${words.caught}: </span><output>0</output></p>
<nav class="margin" aria-label="${words.more}">
<a href="${root}guides/">${words.links.guides}</a>
<a href="${root}privacy/">${words.links.privacy}</a>
<a href="${REPO}">${words.links.source}</a>
<a href="${root}${words.path ? '' : 'de/'}" hreflang="${words.other[0]}" lang="${words.other[0]}">${words.other[1]}</a>
</nav>
</div></div>
<nav class="strip" aria-label="${words.download}"><ul>
${small(words, release, root)}
</ul></nav>`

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
