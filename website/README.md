# Website

Plain HTML and CSS, built by a small script. The front page is one scene in WebGL: 384 bars
that form an @, two real windows of Barre and the name. It needs Node 20 or newer.

```sh
npm ci
npm run build
npx serve dist
```

- `src/en.mjs` and `src/de.mjs` hold every word of the front page.
- `src/bars/shapes.js` says where the bars stand, `src/main.js` moves them, `src/bars/gl.js` draws them.
- Without WebGL or JavaScript, the page shows the two windows as pictures.
- The guides and the privacy page come from `docs/`. Change them there.
- `npm run release` writes the newest release into `release.json`, for the download links.
- `SITE_URL` sets the address for search engines. Default: `https://leifiyoo.github.io/Barre/`.

A push to `main` builds the site into the branch `gh-pages`.

## Pictures

- `static/img/share.jpg` is the front page itself, 1200 by 630.
- The windows of Barre are screenshots of `barre --demo`, 1200 by 780 at double scale, in
  English and German. Take them again when the app changes.
Fonts: Special Gothic Expanded One and Funnel Sans, both under the SIL Open Font License.
