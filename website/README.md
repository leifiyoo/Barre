# Website

Plain HTML and CSS, built by a small script. It needs Node 20 or newer.

```sh
npm ci
npm run build
npx serve dist
```

- `src/en.mjs` and `src/de.mjs` hold every word of the front page.
- The guides and the privacy page come from `docs/`. Change them there.
- `npm run release` writes the newest release into `release.json`, for the download links.
- `SITE_URL` sets the address for search engines. Default: `https://leifiyoo.github.io/Barre/`.

A push to `main` builds the site into the branch `gh-pages`.

## Pictures

- The windows of Barre are screenshots of `barre --demo`, 1200 by 780 at double scale, in
  English and German. Take them again when the app changes.
- The paintings are from the Open Access collection of The Metropolitan Museum of Art, all
  in the public domain. They are cut out and slightly recolored:
  - [Northeaster](https://www.metmuseum.org/art/collection/search/11130), Winslow Homer, 1895
  - [Curiosity](https://www.metmuseum.org/art/collection/search/435714), Gerard ter Borch, around 1660
  - [The Golden State Entering New York Harbor](https://www.metmuseum.org/art/collection/search/11395), Fitz Henry Lane, 1854

Fonts: Special Gothic Expanded One and Funnel Sans, both under the SIL Open Font License.
