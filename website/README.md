# Website

Plain HTML and CSS, built by a small script. The front page is one large postage stamp. Inside is
an engraved sea in WebGL that you fly through with a paper plane. It needs Node 20 or newer.

- The pointer, a finger or the arrow keys steer. After five seconds the plane flies by itself.
- The mouse wheel gives speed. A click postmarks the page and changes the inks.
- Letters with wings follow the plane when it meets them. The number on the stamp counts them.
- The four small stamps are the downloads. They tear off.

```sh
npm ci
npm run build
npx serve dist
```

- `src/en.mjs` and `src/de.mjs` hold every word of the front page.
- `src/world/route.js` says what stands where along the way, `forms.js` builds the things.
- `src/world/flight.js` flies the plane, `press.js` and `shaders.js` print the picture: hatched
  lines in one ink, one spot color, a little out of register.
- `src/world/glyphs.json` holds the shapes of the letters B, A, R, E and @. `glyphs.py` makes it.
- `src/main.js` holds the inks, the postmark and the sounds.
- Without WebGL or JavaScript, the page shows `static/img/world.webp`.
- The guides and the privacy page come from `docs/`. Change them there.
- `npm run release` writes the newest release into `release.json`, for the download links.
- `SITE_URL` sets the address for search engines. Default: `https://leifiyoo.github.io/Barre/`.

A push to `main` builds the site into the branch `gh-pages`.

## Pictures

- `share.jpg`, `world.webp` and `banner.webp` are screenshots of the front page, without the
  small stamps.
- `stamps/` holds the ink plate and the spot plate of each small stamp. CSS colors them.
- `en/light.webp` and `de/light.webp` are screenshots of `barre --demo`, 1200 by 780 at double
  scale. Take them again when the app changes.

Fonts: Special Gothic Expanded One and Funnel Sans, both under the SIL Open Font License.
