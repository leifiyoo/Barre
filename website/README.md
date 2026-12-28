# Website

Plain HTML and CSS, built by a small script. The front page shows Barre in front of slow light and
exists in 42 languages. It needs Node 20 or newer and no
packages.

```sh
npm run build
npx serve dist
```

- `src/words.tsv` holds every word of the front page, one language per line. A new line is a new
  page. The build stops when a cell is empty.
- `src/language.js` sends visitors of the English front page to the language of their device. It
  sends and stores nothing.
- `src/silk.js` draws the light in WebGL. Without it, `static/img/silk.webp` stays.
- `src/guides.mjs` and `src/privacy.mjs` are the short versions of `docs/providers/` and
  `docs/privacy.md`, and link to them. Change both together.
- `npm run release` writes the newest release into `release.json`, for the download links.
- `SITE_URL` sets the address for search engines. Default: `https://leifiyoo.github.io/Barre/`.

A push to `main` builds the site into the branch `gh-pages`.

## Pictures

- `static/img/app/` shows `barre --demo --theme dark`, 1200 by 780 at double scale, in the 18
  languages of the app. Languages without a picture get the English one. Take them again when the
  app changes. `LANG` sets the language on Linux.
- `static/img/silk.webp` and `share.jpg` are screenshots of the front page.

The icons of systems and mail providers come from Simple Icons (CC0). Font: Funnel Sans, SIL Open Font License.
