# Website

Plain HTML and CSS, built by a small script. The front page shows Barre in front of slow light, the
others are plain text above it. Every page exists in 42 languages. It needs Node 20 or newer and no packages.

```sh
npm run build
npx serve dist
```

- `src/words.tsv` holds every word of the front page, one language per line. A new line and a file
  in `src/pages/` make a new language. The build stops when a word is missing.
- `src/language.js` sends visitors of the bare address to the language of their device, or to `en/`.
  The pages in the folders of the languages, `en/` too, never send anyone on. It stores nothing.
- `src/missing.js` puts the page for wrong addresses, `404.html`, into the language of the visitor.
- `src/silk.js` draws the light in WebGL. Without it, `static/img/silk.webp` stays.
- `src/pages/` holds the words of the guides, one file per language. The guides are the short
  versions of `docs/providers/`. Change both together. Most guides come from
  `crates/core/src/providers/listed.tsv`, the list that the app uses.
- The privacy text is in `docs/privacy.md` and, for each other language, in `src/privacy/`.
  Change all of them together. The build stops if one lacks a part.
- `npm run release` writes the newest release into `release.json`, for the download links.
- `SITE_URL` sets the address for search engines. Default: `https://leifiyoo.github.io/Barre/`.

A push to `main` builds the site into the branch `gh-pages`.

## Pictures

- `static/img/app/` shows `barre --demo --theme dark`, 1200 by 780 at double scale, in the 18
  languages of the app. Languages without a picture get the English one. Take them again when the
  app changes. `LANG` sets the language on Linux.
- `static/img/silk.webp` and `share.jpg` are screenshots of the front page.

The icons of the systems come from Simple Icons (CC0). Font: Funnel Sans, SIL Open Font License.
