// What all pages share: the head for search engines, the bar on top and the foot.
export const REPO = 'https://github.com/leifiyoo/Barre'

export const esc = (text) =>
  String(text).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])

/** Data for search engines. `<` is escaped so that no text can end the script. */
const jsonLd = (data) =>
  `<script type="application/ld+json">${JSON.stringify(data).replace(/</g, '\\u003c')}</script>`

function head(page, site) {
  const { title, description, path, lang = 'en', alternates = [], data = [], index = true } = page
  const url = site.url + path
  const image = `${site.url}img/share${lang === 'de' ? '-de' : ''}.jpg`
  return `<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(title)}</title>
<meta name="description" content="${esc(description)}">
${index ? `<link rel="canonical" href="${url}">` : '<meta name="robots" content="noindex">'}
${alternates.map(([code, to]) => `<link rel="alternate" hreflang="${code}" href="${site.url}${to}">`).join('\n')}
<meta property="og:type" content="website">
<meta property="og:site_name" content="Barre">
<meta property="og:title" content="${esc(title)}">
<meta property="og:description" content="${esc(description)}">
<meta property="og:url" content="${url}">
<meta property="og:locale" content="${lang === 'de' ? 'de_DE' : 'en_US'}">
<meta property="og:image" content="${image}">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="${lang === 'de' ? 'Deine Mails. Nur deine.' : 'Your mail. Nobody else’s.'}">
<meta name="twitter:card" content="summary_large_image">
<meta name="theme-color" content="#0070e8">
<link rel="icon" href="${page.root}favicon.ico" sizes="any">
<link rel="apple-touch-icon" href="${page.root}img/icon-180.png">
<link rel="preload" href="${page.root}fonts/special-gothic-expanded-one.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="${page.root}style.css?${site.stamp}">
${data.map(jsonLd).join('\n')}`
}

function bar(page, words) {
  const home = page.root + words.path
  const { nav } = words
  return `<header class="bar${page.sky ? '' : ' bar-solid'}"><div class="wrap">
<a class="brand" href="${home || './'}"><img src="${page.root}img/mark.svg" alt="" width="34" height="34">Barre</a>
<nav aria-label="Barre">
<a class="wide" href="${home}#features">${nav.features}</a>
<a class="wide" href="${home}#setup">${nav.setup}</a>
<a href="${page.root}guides/">${nav.guides}</a>
<a class="button small" href="${home}#setup">${nav.download}</a>
</nav></div></header>`
}

function foot(page, words) {
  const { links, art, other } = words.footer
  const home = page.home ? `<a href="${page.root}${words.lang === 'de' ? '' : 'de/'}" hreflang="${words.lang === 'de' ? 'en' : 'de'}" lang="${words.lang === 'de' ? 'en' : 'de'}">${other}</a>` : ''
  return `<footer class="foot"><div class="wrap">
<nav aria-label="${words.lang === 'de' ? 'Mehr' : 'More'}">
<a href="${page.root}guides/">${links.guides}</a>
<a href="${page.root}privacy/">${links.privacy}</a>
<a href="${REPO}">${links.source}</a>
<a href="${REPO}/releases">${links.releases}</a>
<a href="${REPO}/security">${links.security}</a>
<a href="${REPO}/blob/main/LICENSE-MIT">${links.license}</a>
${home}</nav>
<p>${art}</p></div>
<div class="harbor" aria-hidden="true">
<img class="wordmark" src="${page.root}img/wordmark.png" alt="" width="2880" height="512" loading="lazy">
<img class="ships" src="${page.root}img/ships-1200.webp" srcset="${page.root}img/ships-1200.webp 1200w, ${page.root}img/ships-2400.webp 2400w" sizes="max(108vw, 900px)" alt="" width="2400" height="1100" loading="lazy">
</div></footer>`
}

/** A whole page. `page.root` leads from the page to the front, so the site works in any folder. */
export function layout(page, words, main, site) {
  return `<!doctype html>
<html lang="${words.lang}">
<head>
${head({ ...page, lang: words.lang }, site)}
</head>
<body>
<a class="skip" href="#main">${words.skip}</a>
${bar(page, words)}
<main id="main">
${main}
</main>
${foot(page, words)}
${page.home ? `<script type="module" src="${page.root}main.js?${site.stamp}"></script>` : ''}
</body>
</html>
`
}
