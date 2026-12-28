# Website

Plain HTML and CSS, built by a small script. The front page shows Barre in front of slow light and
exists in 42 languages. It needs Node 20 or newer.

```sh
npm ci
npm run build
npx serve dist
```

- `src/words.tsv` holds every word of the front page, one language per line. A new line is a new
  page. The build stops when a cell is empty.
- `src/language.js` sends visitors of the English front page to the language of their device, or to
  the one they picked. It keeps the pick in the browser and sends nothing.
- `src/silk.js` draws the light in WebGL. Without it, `static/img/silk.webp` stays.
- `src/main.js` marks the download for the visitor's own system and shows the hint for the first start.
- The guides and the privacy page come from `docs/`. Change them there.
- `npm run release` writes the newest release into `release.json`, for the download links.
- `SITE_URL` sets the address for search engines. Default: `https://leifiyoo.github.io/Barre/`.

A push to `main` builds the site into the branch `gh-pages`.

## Pictures

- `static/img/app/` shows `barre --demo --theme dark`, 1200 by 780 at double scale, in the 18
  languages of the app. Languages without a picture get the English one. Take them again when the
  app changes. `LANG` sets the language on Linux.
- `static/img/silk.webp` and `share.jpg` are screenshots of the front page.

The icons of the systems come from Simple Icons (CC0). Font: Funnel Sans, SIL Open Font License.
