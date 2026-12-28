// The front page, in English and German.
import { REPO, esc } from './page.mjs'

const megabytes = (bytes, lang) => `${Math.round(bytes / 1e6).toLocaleString(lang)} MB`

function hero(words, release, img) {
  const { hero, setup } = words
  const [name] = setup.systems.windows
  return `<section class="hero">
<div class="wrap">
<h1>${hero.title.map((line) => `<span>${line}</span>`).join(' ')}</h1>
<div class="lead"><p>${hero.lead}</p>
<div class="actions">
<a class="button" data-download data-label="${esc(hero.button)}" data-any="${esc(hero.any)}" href="${release.files.windows.url}">${hero.button.replace('{os}', name)}</a>
<a class="button quiet" href="${REPO}">${hero.source}</a>
<small>${hero.note}, ${release.version}</small></div></div>
</div>
<div class="scene">
<img class="window" src="${img('app-1200')}" srcset="${img('app-1200')} 1200w, ${img('app')} 2400w" sizes="(max-width: 700px) 720px, min(1180px, 88vw)" alt="${esc(hero.shot)}" width="2400" height="1560" fetchpriority="high">
<img class="sea" src="${img.art('sea-1200')}" srcset="${img.art('sea-1200')} 1200w, ${img.art('sea-2400')} 2400w" sizes="max(112vw, 820px)" alt="" width="2400" height="1633" fetchpriority="high">
</div></section>`
}

const privacy = ({ privacy: p, lang }, img, root) => `<section class="privacy" id="privacy">
<figure><img src="${img.art('curiosity-900')}" srcset="${img.art('curiosity-900')} 900w, ${img.art('curiosity-1600')} 1600w" sizes="(max-width: 900px) 100vw, 60vw" alt="${esc(p.credit)}" width="1600" height="1442" loading="lazy">
</figure>
<div class="wrap"><div class="text">
<h2>${p.title}</h2>
<dl>${p.points.map(([name, text]) => `<div><dt>${name}</dt><dd>${text}</dd></div>`).join('')}</dl>
<a class="link" href="${root}privacy/">${p.more}</a>
</div></div>
<img class="notice" src="${img('images')}" alt="${esc(p.shot)}" width="1200" height="${lang === 'de' ? 250 : 230}" loading="lazy">
</section>`

const features = ({ features: f }, img) => `<section class="features" id="features"><div class="wrap">
<h2>${f.title}</h2>
<div class="stage">${f.items
  .map(
    ([shot, name, text, alt], n) => `<details name="feature"${n ? '' : ' open'}>
<summary><h3>${name}</h3></summary>
<div class="more"><p>${text}</p>
<img src="${img(shot)}" alt="${esc(alt)}" width="1500" height="975" loading="lazy"></div></details>`,
  )
  .join('\n')}</div>
<p class="also">${f.also}</p>
</div></section>`

function setup(words, release, root) {
  const { setup: s, lang } = words
  const pick = (group, entries) =>
    Object.entries(entries)
      .map(([id, [name]], n) => `<label><input type="radio" name="${group}" value="${id}"${n ? '' : ' checked'}><span>${name}</span></label>`)
      .join('\n')
  const panels = Object.entries(s.providers).map(
    ([id, [name, need, steps]]) => `<div class="panel" data-provider="${id}">
<h3>${name}</h3><p>${need}</p>
<ol>${steps.map((step) => `<li>${step}</li>`).join('')}</ol>
<a class="link" href="${root}guides/${id}/">${s.guide.replace('{name}', name.replace('…', ''))}</a></div>`,
  )
  const systems = Object.entries(s.systems).map(
    ([id, [name, full, hint]]) => `<div class="panel" data-system="${id}">
<h3>${full}</h3><p>${hint}</p>
<a class="button light" href="${release.files[id].url}">${s.get.replace('{os}', id === 'tar' ? 'Linux' : name)}</a>
<small>${release.version}, ${megabytes(release.files[id].bytes, lang)}</small></div>`,
  )
  return `<section class="setup" id="setup"><div class="wrap">
<h2>${s.title}</h2>
<fieldset class="names"><legend>${s.provider}</legend>${pick('provider', s.providers)}</fieldset>
<fieldset class="names systems"><legend>${s.system}</legend>${pick('system', s.systems)}</fieldset>
<div class="answer"><div>${panels.join('\n')}</div><div>${systems.join('\n')}</div></div>
</div></section>`
}

const faq = ({ faq: f }) => `<section class="faq" id="faq"><div class="wrap">
<h2>${f.title}</h2>
<div>${f.items.map(([question, answer]) => `<details><summary><h3>${question}</h3></summary><p>${answer}</p></details>`).join('\n')}</div>
</div></section>`

export function home(words, release, root) {
  const folder = words.lang === 'de' ? 'img/de/' : 'img/en/'
  const img = (name) => `${root}${folder}${name}.webp`
  img.art = (name) => `${root}img/${name}.webp`
  return [hero(words, release, img), privacy(words, img, root), features(words, img), faq(words), setup(words, release, root)].join('\n')
}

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
  downloadUrl: `${site.url}${words.path}#setup`,
  screenshot: `${site.url}img/${words.lang}/app.webp`,
  image: `${site.url}img/icon-512.png`,
  license: `${REPO}/blob/main/LICENSE-MIT`,
  isAccessibleForFree: true,
  offers: { '@type': 'Offer', price: 0, priceCurrency: 'EUR' },
  author: { '@type': 'Person', name: 'leifiyoo', url: 'https://github.com/leifiyoo' },
  sameAs: REPO,
})
