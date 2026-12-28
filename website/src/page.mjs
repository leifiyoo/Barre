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
  const image = `${site.url}img/share.jpg`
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
<meta property="og:image:alt" content="Barre">
<meta name="twitter:card" content="summary_large_image">
<meta name="theme-color" content="#1b1b7a">
<link rel="icon" href="${page.root}favicon.ico" sizes="any">
<link rel="apple-touch-icon" href="${page.root}img/icon-180.png">
<link rel="preload" href="${page.root}fonts/special-gothic-expanded-one.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="${page.root}style.css?${site.stamp}">
${page.home ? `${['world/flight.js', 'world/press.js', 'world/route.js', 'world/forms.js', 'world/shaders.js'].map((file) => `<link rel="modulepreload" href="${page.root}${file}">`).join('')}
<link rel="preload" href="${page.root}world/glyphs.json" as="fetch" crossorigin>
` : ''}${data.map(jsonLd).join('\n')}`
}

const bar = (page) => `<header class="bar"><a class="brand" href="${page.root}"><img src="${page.root}img/mark.svg" alt="" width="40" height="40">Barre</a>
<nav aria-label="Barre"><a href="${page.root}guides/">Guides</a></nav></header>`

const foot = (page, { links, more }) => `<footer class="foot"><nav aria-label="${more}">
<a href="${page.root}guides/">${links.guides}</a>
<a href="${page.root}privacy/">${links.privacy}</a>
<a href="${REPO}">${links.source}</a>
<a href="${REPO}/releases">${links.releases}</a>
<a href="${REPO}/security">${links.security}</a>
<a href="${REPO}/blob/main/LICENSE-MIT">${links.license}</a>
</nav></footer>`

/** A whole page. `page.root` leads from the page to the front, so the site works in any folder. */
export function layout(page, words, main, site) {
  return `<!doctype html>
<html lang="${words.lang}">
<head>
${head({ ...page, lang: words.lang }, site)}
</head>
<body${page.home ? ' class="home"' : ''}>
${page.home ? `<main>${main}</main>
<script type="module" src="${page.root}main.js?${site.stamp}"></script>` : `<a class="skip" href="#main">Skip to content</a>
${bar(page)}
<main id="main">
${main}
</main>
${foot(page, words)}`}
</body>
</html>
`
}
