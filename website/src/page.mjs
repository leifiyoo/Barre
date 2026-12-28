// What all pages share: the head for search engines, the bar on top and the foot.
export const REPO = 'https://github.com/leifiyoo/Barre'

export const esc = (text) =>
  String(text).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])

/** Data for search engines. `<` is escaped so that no text can end the script. */
const jsonLd = (data) =>
  `<script type="application/ld+json">${JSON.stringify(data).replace(/</g, '\\u003c')}</script>`

function head(page, site) {
  const { title, description, path, locale = 'en_US', alternates = [], data = [], index = true } = page
  const url = site.url + path
  const image = `${site.url}img/share.jpg`
  return `<meta charset="utf-8">
${page.first ? `<script>${page.first}</script>\n` : ''}<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(title)}</title>
<meta name="description" content="${esc(description)}">
${index ? `<link rel="canonical" href="${url}">` : '<meta name="robots" content="noindex">'}
${alternates.map(([code, to]) => `<link rel="alternate" hreflang="${code}" href="${site.url}${to}">`).join('\n')}
<meta property="og:type" content="website">
<meta property="og:site_name" content="Barre">
<meta property="og:title" content="${esc(title)}">
<meta property="og:description" content="${esc(description)}">
<meta property="og:url" content="${url}">
<meta property="og:locale" content="${locale}">
<meta property="og:image" content="${image}">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="Barre">
<meta name="twitter:card" content="summary_large_image">
<meta name="theme-color" content="#04060f">
<link rel="icon" href="${page.root}favicon.ico" sizes="any">
<link rel="apple-touch-icon" href="${page.root}img/icon-180.png">
<link rel="preload" href="${page.root}fonts/funnel-sans.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="${page.root}style.css?${site.stamp}">
${page.home ? `<link rel="modulepreload" href="${page.root}silk.js">\n` : ''}${data.map(jsonLd).join('\n')}`
}

const bar = (page) => `<header class="bar"><a class="brand" href="${page.root}"><img src="${page.root}img/mark.svg" alt="" width="30" height="30">Barre</a>
<nav aria-label="Barre"><a href="${page.root}guides/">Guides</a><a href="${page.root}privacy/">Privacy</a><a href="${REPO}">GitHub</a></nav></header>`

const foot = (page) => `<footer class="foot"><nav aria-label="More">
<a href="${page.root}">Barre</a>
<a href="${page.root}guides/">Guides</a>
<a href="${page.root}privacy/">Privacy</a>
<a href="${REPO}">GitHub</a>
<a href="${REPO}/releases">All versions</a>
<a href="${REPO}/security">Report a security problem</a>
<a href="${REPO}/blob/main/LICENSE-MIT">License</a>
</nav></footer>`

/** A whole page. `page.root` leads from the page to the front, so the site works in any folder. */
export function layout(page, words, main, site) {
  return `<!doctype html>
<html lang="${words.code}"${words.dir === 'rtl' ? ' dir="rtl"' : ''}>
<head>
${head({ ...page, locale: words.locale }, site)}
</head>
<body${page.home ? ' class="home"' : ''}>
${page.home ? `${main}
<script type="module" src="${page.root}main.js?${site.stamp}"></script>` : `<a class="skip" href="#main">Skip to content</a>
${bar(page)}
<main id="main">
${main}
</main>
${foot(page)}`}
</body>
</html>
`
}
