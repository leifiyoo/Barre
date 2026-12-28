// Writes release.json: the newest published release and its files. The pages are built from
// that file, so a build needs no network.
import { writeFile } from 'node:fs/promises'

const KINDS = { windows: /-setup\.exe$/, mac: /-macos-arm64\.dmg$/, deb: /-linux-amd64\.deb$/, tar: /-linux-x86_64\.tar\.gz$/ }

const headers = process.env.GITHUB_TOKEN ? { authorization: `Bearer ${process.env.GITHUB_TOKEN}` } : {}
const answer = await fetch('https://api.github.com/repos/leifiyoo/Barre/releases?per_page=100', { headers })
if (!answer.ok) throw new Error(`GitHub answered ${answer.status}.`)

const complete = (release) => Object.values(KINDS).every((kind) => release.assets.some((file) => kind.test(file.name)))
const [newest] = (await answer.json())
  .filter((release) => !release.draft && /^v\d/.test(release.tag_name) && complete(release))
  .sort((a, b) => b.published_at.localeCompare(a.published_at))
if (!newest) throw new Error('No release has a file for every system.')

const files = Object.fromEntries(
  Object.entries(KINDS).map(([name, kind]) => {
    const file = newest.assets.find((file) => kind.test(file.name))
    return [name, { url: file.browser_download_url, bytes: file.size }]
  }),
)
const release = { version: newest.tag_name.slice(1), date: newest.published_at.slice(0, 10), files }
await writeFile(new URL('release.json', import.meta.url), JSON.stringify(release, null, 2) + '\n')
console.log(`Barre ${release.version}`)
